use amigo_engine::prelude::*;

use crate::bessi::bessi_behavior::{draw_bessi, update_bessi_form, update_bessi_idle};
use crate::bessi::BessiState;
use crate::cross_world::items::ItemCatalog;
use crate::input::{self, act};
use crate::loom::transition::WorldTransition;
use crate::loom::LoomState;
use crate::player::arm::ArmProgression;
use crate::player::PlayerData;
use crate::settings::{Settings, SettingsMenu};
use crate::sound::{self, Cue};
use crate::story::acts::Act;
use crate::systems::achievements::GameAchievements;
use crate::systems::difficulty::PerformanceTracker;
use crate::systems::localization::GameLocale;
use crate::systems::persistence::GamePersistence;
use crate::systems::rewind::{GameRewind, GameSnapshot};
use crate::ui::{inventory_ui, journal_ui};
use crate::worlds::{ActiveWorld, WorldAction, WorldRegistry};

/// Alle Top-Level Zustände des Spiels.
#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    Loading,
    TitleScreen,
    Loom,
    WorldTransition(String),
    InWorld(String),
    Pause,
}

/// Anzeigedauer eines Toast-Hinweises in Sekunden.
const TOAST_DURATION: f32 = 4.0;
/// Gleichzeitig sichtbare Toasts; weitere warten in der Queue.
const TOAST_VISIBLE: usize = 3;
/// Heilung eines Heiltranks.
const POTION_HEAL: u32 = 25;

/// Root Game struct – implementiert das Engine Game trait.
pub struct Threadwalker {
    pub state: GameState,
    pub player: PlayerData,
    pub bessi: BessiState,
    pub loom: LoomState,
    pub active_world: Option<ActiveWorld>,
    pub transition: Option<WorldTransition>,
    pub persistence: GamePersistence,
    pub rewind: GameRewind,
    pub performance: PerformanceTracker,
    pub achievements: GameAchievements,
    pub locale: GameLocale,
    pub arm_progression: ArmProgression,
    pub item_catalog: ItemCatalog,
    /// Sprache, Lautstärken, umbelegte Tasten (Spec `eingabe-einstellungen`).
    pub settings: Settings,
    pub settings_menu: SettingsMenu,
    /// Wohin die Einstellungen geschrieben werden; `None` schreibt nichts
    /// (Tests berühren so nie das Heimverzeichnis).
    settings_file: Option<std::path::PathBuf>,
    /// Ton (Spec `ton`): Zähler, aus denen `sound_after_tick` Effekte
    /// ableitet, und ob die Melodie läuft. Kein Spielzustand.
    toasts_pushed: u64,
    completions: u64,
    settings_changed: bool,
    music_on: Option<bool>,

    // UI-Overlays (Journal/Inventar) + Toast-Hinweise.
    show_journal: bool,
    /// Gewählter Eintrag im Journal-Overlay (UI-Zustand, nicht gespeichert).
    journal_selected: usize,
    show_inventory: bool,
    inventory_selected: usize,
    toasts: Vec<(String, f32)>,
    /// Tick-Zähler für Rewind-Snapshots.
    tick: u64,
    /// `player.playtime` beim Betreten der aktiven Welt – für die
    /// Abschlusszeit pro Welt (PerformanceTracker).
    world_entered_at: f64,
    /// Welten, deren Abschluss Bessis Endform auslöst (alle außer dem Hub).
    finale_worlds: Vec<String>,
}

impl Default for Threadwalker {
    fn default() -> Self {
        Self::new()
    }
}

impl Threadwalker {
    pub fn new() -> Self {
        Self {
            state: GameState::Loading,
            player: PlayerData::default(),
            bessi: BessiState::default(),
            loom: LoomState::new(),
            active_world: None,
            transition: None,
            persistence: GamePersistence::new(),
            rewind: GameRewind::default(),
            performance: PerformanceTracker::default(),
            achievements: GameAchievements::load_embedded(),
            locale: GameLocale::load_embedded(),
            arm_progression: ArmProgression::load_embedded(),
            item_catalog: ItemCatalog::load_embedded(),
            settings: Settings::default(),
            settings_menu: SettingsMenu::new(),
            settings_file: None,
            toasts_pushed: 0,
            completions: 0,
            settings_changed: false,
            music_on: None,
            show_journal: false,
            journal_selected: 0,
            show_inventory: false,
            inventory_selected: 0,
            toasts: Vec::new(),
            tick: 0,
            world_entered_at: 0.0,
            finale_worlds: WorldRegistry::load_embedded().non_hub_ids(),
        }
    }

    /// Das Spiel mit Einstellungen aus `path`; Änderungen gehen dorthin
    /// zurück. Fehlt die Datei, gelten die Standardwerte.
    pub fn with_settings_file(path: impl Into<std::path::PathBuf>) -> Self {
        let path = path.into();
        let mut game = Self::new();
        game.settings = Settings::load(&path);
        game.settings_file = Some(path);
        game
    }

    /// Schreibt die Einstellungen in ihre Datei, falls es eine gibt. Ein
    /// Fehler wird gemeldet; die Einstellung gilt dann nur für die Sitzung.
    fn store_settings(&self) {
        if let Some(path) = &self.settings_file {
            if let Err(e) = self.settings.save(path) {
                eprintln!("Einstellungen nicht gespeichert: {e}");
            }
        }
    }

    /// F10 im Titel und in der Pause: Sprache wechseln und merken.
    fn toggle_language(&mut self) {
        self.locale.toggle_language();
        self.settings.language = self.locale.current_locale();
        self.store_settings();
    }

    /// Welt betreten.
    fn enter_world(&mut self, world_id: &str, ctx: &mut GameContext) {
        self.active_world = ActiveWorld::create(world_id, ctx);
        self.state = GameState::InWorld(world_id.to_string());
        self.world_entered_at = self.player.playtime;
        // Rewind-Puffer gehört immer zur aktiven Welt.
        self.rewind.clear_buffer();
    }

    /// Spielzeit in der aktiven Welt seit dem Betreten (Sekunden).
    fn world_elapsed(&self) -> f64 {
        (self.player.playtime - self.world_entered_at).max(0.0)
    }

    /// Zurück zum Loom.
    fn return_to_loom(&mut self) {
        self.active_world = None;
        self.state = GameState::Loom;
        self.rewind.clear_buffer();
    }

    fn push_toast(&mut self, text: String) {
        self.toasts.push((text, TOAST_DURATION));
        self.toasts_pushed += 1;
    }

    /// Lässt nur die sichtbaren Toasts ablaufen. Vorher tickten alle
    /// gleichzeitig, sodass Toast 4+ (z. B. mehrere Achievements nach einem
    /// Quickload) verfiel, bevor er je gezeichnet wurde.
    fn tick_toasts(&mut self, dt: f32) {
        for toast in self.toasts.iter_mut().take(TOAST_VISIBLE) {
            toast.1 -= dt;
        }
        self.toasts.retain(|(_, t)| *t > 0.0);
    }

    /// Fortschritts-Systeme synchron halten: Arm-Stufe, Akt, Bessi-Form,
    /// Journal-Einträge, Achievement-Flags/-Stats. Idempotent, läuft jeden
    /// Frame – dadurch auch nach Quickload konsistent.
    fn sync_progression(&mut self) {
        // Arm wächst mit dem Weltfortschritt (arm_progression.ron).
        let target_arm = self
            .arm_progression
            .stage_for_completed(self.player.worlds_completed.len());
        if target_arm.order() > self.player.arm_state.order() {
            self.player.arm_state = target_arm;
            let toast = self.locale.get("arm_grew");
            self.push_toast(toast);
        }

        // Akt aus der Arm-Stufe ableiten, Übergangs-Flags setzen.
        let act = Act::for_arm(self.player.arm_state);
        if act != self.player.current_act {
            self.player.current_act = act;
            match act {
                Act::Two => self.player.set_flag("act2_start"),
                Act::Three => self.player.set_flag("act3_start"),
                Act::One => {}
            }
        }

        // Bessi entwickelt sich entlang der Akte.
        update_bessi_form(&mut self.bessi, &mut self.player, &self.finale_worlds);

        // Journal-Einträge folgen den Story-Flags.
        self.player.sync_orin_journal();
        self.player.sync_marrow_salve();
        self.player
            .journal
            .sync_with_flags(&self.player.story_flags);

        // Achievements: Story-Flags spiegeln, Rewind-Statistik aktualisieren.
        for flag in &self.player.story_flags {
            if !self.achievements.tracker.is_flag_set(flag) {
                self.achievements.tracker.set_flag(flag);
            }
        }
        self.achievements
            .tracker
            .set_stat("total_rewinds", self.rewind.total_rewinds as f32);
        self.performance.rewind_count = self.rewind.total_rewinds;

        // Frisch freigeschaltete Achievements als Toast anzeigen.
        for id in self.achievements.drain_recent() {
            let text = format!(
                "{} {}",
                self.locale.get("achievement_unlocked"),
                self.achievements.name_of(&id)
            );
            self.push_toast(text);
        }
    }

    /// Die Texte der wartenden Hinweise (Toasts), älteste zuerst.
    pub fn toast_texts(&self) -> Vec<String> {
        self.toasts.iter().map(|(t, _)| t.clone()).collect()
    }

    /// Der gewählte Eintrag im Journal-Overlay.
    pub fn journal_selected(&self) -> usize {
        self.journal_selected
    }

    /// Ob das Journal-Overlay offen ist.
    pub fn journal_open(&self) -> bool {
        self.show_journal
    }

    /// Verarbeitet Input, solange ein Overlay (Journal/Inventar) offen ist.
    /// Gibt true zurück, wenn ein Overlay den Input konsumiert hat.
    fn handle_overlay_input(&mut self, ctx: &mut GameContext) -> bool {
        if self.show_journal {
            if input::pressed(ctx, act::CANCEL) {
                self.show_journal = false;
            }
            let count = self
                .player
                .journal
                .entries
                .iter()
                .filter(|e| e.discovered)
                .count();
            if input::pressed(ctx, act::UP) {
                self.journal_selected = self.journal_selected.saturating_sub(1);
            }
            if input::pressed(ctx, act::DOWN) && self.journal_selected + 1 < count {
                self.journal_selected += 1;
            }
            return true;
        }
        if self.show_inventory {
            if input::pressed(ctx, act::CANCEL) {
                self.show_inventory = false;
                return true;
            }
            let items = inventory_ui::sorted_items(&self.player.inventory, &self.item_catalog);
            if !items.is_empty() {
                self.inventory_selected = self.inventory_selected.min(items.len() - 1);
                if input::pressed(ctx, act::UP) && self.inventory_selected > 0 {
                    self.inventory_selected -= 1;
                }
                if input::pressed(ctx, act::DOWN) && self.inventory_selected + 1 < items.len() {
                    self.inventory_selected += 1;
                }
                // Heiltrank trinken.
                if input::pressed(ctx, act::CONFIRM) {
                    let (item_id, _) = &items[self.inventory_selected];
                    if item_id == "health_potion"
                        && self.player.hp < self.player.max_hp
                        && self.player.inventory.remove("health_potion", 1)
                    {
                        self.player.hp = (self.player.hp + POTION_HEAL).min(self.player.max_hp);
                    }
                    if item_id == "marrow_salve" {
                        let healed = crate::worlds::apply_marrow_salve(
                            &mut self.player,
                            self.active_world.as_mut(),
                        );
                        let text = if healed {
                            self.locale.get("salve_used")
                        } else {
                            self.locale.get("salve_not_needed")
                        };
                        self.push_toast(text);
                    }
                }
            }
            return true;
        }
        false
    }

    /// Zeichnet Toasts (Achievements, Arm-Wachstum) oben mittig.
    fn draw_toasts(&self, ctx: &mut DrawContext) {
        for (i, (text, _)) in self.toasts.iter().enumerate().take(TOAST_VISIBLE) {
            let y = 30.0 + i as f32 * 16.0;
            let w = (text.chars().count() as f32 * 6.0 + 12.0).min(460.0);
            let x = 240.0 - w / 2.0;
            ctx.draw_rect(
                Rect::new(x, y - 2.0, w, 13.0),
                Color::new(0.05, 0.05, 0.12, 0.85),
            );
            ctx.draw_text(text, x + 6.0, y, Color::new(1.0, 0.9, 0.4, 1.0));
        }
    }

    /// Rewind-Anzeige: Destabilisierungs-Balken + Rückspul-Indikator.
    fn draw_rewind_overlay(&self, ctx: &mut DrawContext) {
        if self.rewind.destabilization > 0.0 {
            let w = 60.0 * self.rewind.destabilization.min(1.0);
            ctx.draw_rect(
                Rect::new(210.0, 6.0, 60.0, 4.0),
                Color::new(0.2, 0.1, 0.3, 0.7),
            );
            ctx.draw_rect(
                Rect::new(210.0, 6.0, w, 4.0),
                Color::new(0.7, 0.4, 0.9, 0.9),
            );
        }
        if self.rewind.is_rewinding() {
            ctx.draw_text("<< <<", 220.0, 14.0, Color::new(0.8, 0.6, 1.0, 0.9));
            ctx.draw_rect(crate::view_rect(), Color::new(0.4, 0.2, 0.6, 0.08));
        }
    }

    /// Ein Tick des Spiels ohne Ton; `update` legt den Ton darüber.
    fn tick(&mut self, ctx: &mut GameContext) -> SceneAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;

        // Das offene Einstellungsmenü hält alles andere an und bekommt die
        // ganze Eingabe.
        if self.settings_menu.is_open() {
            if self
                .settings_menu
                .update(ctx, &mut self.settings, &mut self.locale)
            {
                self.settings_changed = true;
                self.store_settings();
            }
            return SceneAction::Continue;
        }

        // Bessi idle-Animation immer updaten
        update_bessi_idle(&mut self.bessi, dt);

        // Spielzeit tracken (nur im eigentlichen Spiel, nicht in Menüs/Pause)
        if matches!(
            self.state,
            GameState::Loom | GameState::WorldTransition(_) | GameState::InWorld(_)
        ) {
            self.player.playtime += dt as f64;
        }

        self.tick_toasts(dt);

        // Fortschritts-Systeme (Arm/Akt/Bessi/Journal/Achievements) synchron halten.
        self.sync_progression();

        // Merker für den Pause-Toggle unten: Entpausen und erneutes Pausieren
        // dürfen nicht denselben Tastendruck im selben Frame konsumieren.
        let was_paused = matches!(self.state, GameState::Pause);

        match &self.state {
            GameState::Loading => {
                self.state = GameState::TitleScreen;
            }

            GameState::TitleScreen => {
                if input::pressed(ctx, act::CONFIRM) {
                    self.state = GameState::Loom;
                }
                if input::pressed(ctx, act::CANCEL) {
                    return SceneAction::Quit;
                }
                if input::pressed(ctx, act::LANGUAGE) {
                    self.toggle_language();
                }
                if input::pressed(ctx, act::SETTINGS) {
                    self.settings_menu.open();
                }
            }

            GameState::Loom => {
                if !self.handle_overlay_input(ctx) {
                    // Loom-Navigation
                    if let Some(world_id) = self.loom.update(ctx, &mut self.player) {
                        let display_name = self
                            .loom
                            .nodes
                            .iter()
                            .find(|n| n.id == world_id)
                            .map(|n| n.name.clone())
                            .unwrap_or_else(|| world_id.clone());
                        self.state = GameState::WorldTransition(world_id.clone());
                        self.transition = Some(WorldTransition::new(world_id, display_name));
                    }

                    if input::pressed(ctx, act::CANCEL) {
                        self.state = GameState::TitleScreen;
                    }
                }
            }

            GameState::WorldTransition(world_id) => {
                let world_id = world_id.clone();
                if let Some(ref mut trans) = self.transition {
                    if trans.update(dt) {
                        self.transition = None;
                        self.enter_world(&world_id, ctx);
                    }
                } else {
                    self.enter_world(&world_id, ctx);
                }
            }

            GameState::InWorld(_world_id) => {
                if !self.handle_overlay_input(ctx) {
                    if let Some(ref mut world) = self.active_world {
                        // --- Rewind (Thread-Sense): Q halten spult zurück ---
                        // buffer_len() > 1: mit nur dem Present-Frame startet
                        // start_rewind nicht – dann normal weiterlaufen statt
                        // die Welt bei gehaltenem Q einzufrieren.
                        let rewind_held = input::held(ctx, act::REWIND);
                        if rewind_held
                            && (self.rewind.is_rewinding() || self.rewind.buffer_len() > 1)
                        {
                            if !self.rewind.is_rewinding() {
                                self.rewind.start_rewind();
                            }
                            if let Some(snapshot) = self.rewind.rewind_step() {
                                self.player = snapshot.player;
                                self.bessi = snapshot.bessi;
                                world.restore(&snapshot.world_state);
                            }
                        } else {
                            if self.rewind.is_rewinding() {
                                self.rewind.stop_rewind();
                            }

                            match world.update(ctx, &mut self.player) {
                                WorldAction::Continue => {
                                    // Snapshot für Rewind (nur Welten mit Support).
                                    if let Some(world_state) = world.snapshot() {
                                        self.tick += 1;
                                        self.rewind.push_snapshot(GameSnapshot {
                                            player: self.player.clone(),
                                            bessi: self.bessi.clone(),
                                            world_state,
                                            tick: self.tick,
                                        });
                                    }
                                }
                                WorldAction::ExitToLoom => {
                                    self.return_to_loom();
                                }
                                WorldAction::Complete { stars } => {
                                    self.completions += 1;
                                    let wid = world.world_id.clone();
                                    // Story-Flag und Abschlusszeit nur beim Erstabschluss;
                                    // Sterne als Bestwert pro Welt (PlayerData).
                                    if self.player.record_world_completion(&wid, stars) {
                                        let elapsed = self.world_elapsed();
                                        self.performance.record_world_completion(&wid, elapsed);
                                    }
                                    self.return_to_loom();
                                }
                            }
                        }
                    }
                }
            }

            GameState::Pause => {
                if input::pressed(ctx, act::CANCEL) || input::pressed(ctx, act::PAUSE) {
                    // Zurück zum vorherigen State – vereinfacht: zurück zur Welt oder Loom
                    if let Some(world) = &self.active_world {
                        self.state = GameState::InWorld(world.world_id.clone());
                    } else {
                        self.state = GameState::Loom;
                    }
                }
                if input::pressed(ctx, act::LANGUAGE) {
                    self.toggle_language();
                }
                if input::pressed(ctx, act::SETTINGS) {
                    self.settings_menu.open();
                }
            }
        }

        // Overlay-Toggles (J = Journal, I = Inventar) in Loom und Welt.
        // Nur hier wird geöffnet/gewechselt, damit derselbe Tastendruck nicht
        // im selben Frame öffnet und wieder schließt.
        if matches!(self.state, GameState::Loom | GameState::InWorld(_)) {
            if input::pressed(ctx, act::JOURNAL) {
                self.show_journal = !self.show_journal;
                self.show_inventory = false;
                self.journal_selected = 0;
            }
            if input::pressed(ctx, act::INVENTORY) {
                let open = !self.show_inventory;
                self.show_inventory = open;
                self.show_journal = false;
                if open {
                    self.inventory_selected = 0;
                }
            }
        }

        // Pause-Toggle (nur in Loom oder InWorld). `!was_paused` verhindert,
        // dass der P-Druck, der gerade entpaust hat, sofort wieder pausiert.
        if !was_paused
            && matches!(self.state, GameState::Loom | GameState::InWorld(_))
            && input::pressed(ctx, act::PAUSE)
        {
            self.state = GameState::Pause;
        }

        // Quicksave (F5) / Quickload (F9, mit Editor F8) – funktioniert in Loom und InWorld.
        if matches!(self.state, GameState::Loom | GameState::InWorld(_)) {
            if input::pressed(ctx, act::QUICKSAVE) {
                let save = GamePersistence::build_save(
                    &self.player,
                    &self.bessi,
                    &self.rewind,
                    &self.performance,
                    &self.achievements,
                );
                // Erfolg und Fehler sichtbar machen – vorher verschwand ein
                // gescheiterter Save (Pfad/Rechte) stumm.
                let toast = match self.persistence.save(0, "Quicksave", &save) {
                    Ok(()) => self.locale.get("save_success"),
                    Err(e) => {
                        eprintln!("Quicksave fehlgeschlagen: {}", e);
                        self.locale.get("save_failed")
                    }
                };
                self.push_toast(toast);
            }
            if input::pressed(ctx, act::QUICKLOAD) {
                let loaded = match self.persistence.load(0) {
                    Ok(save) => Some(save),
                    Err(e) => {
                        eprintln!("Quickload fehlgeschlagen: {}", e);
                        let toast = self.locale.get("load_failed");
                        self.push_toast(toast);
                        None
                    }
                };
                if let Some(save) = loaded {
                    self.player = save.player;
                    self.bessi = save.bessi;
                    self.performance = save.performance;
                    self.rewind.apply_save_data(&save.rewind);
                    self.achievements
                        .apply_save_data(save.achievements.as_ref());
                    self.active_world = None;
                    self.show_journal = false;
                    self.show_inventory = false;
                    self.state = GameState::Loom;
                }
            }
        }

        SceneAction::Continue
    }

    /// Was an diesem Zustand hörbar werden kann (Spec `ton`).
    fn audible(&self) -> Audible {
        Audible {
            state: match self.state {
                GameState::Loading => 0,
                GameState::TitleScreen => 1,
                GameState::Loom => 2,
                GameState::WorldTransition(_) => 3,
                GameState::InWorld(_) => 4,
                GameState::Pause => 5,
            },
            loom_node: self.loom.selected_node,
            journal: self.show_journal,
            inventory: self.show_inventory,
            overlay_row: self.journal_selected + self.inventory_selected,
            settings: self.settings_menu.is_open(),
            settings_row: self.settings_menu.selected_index(),
            settings_capturing: self.settings_menu.is_capturing(),
            toasts: self.toasts_pushed,
            completions: self.completions,
            rewinding: self.rewind.is_rewinding(),
        }
    }

    /// Spielt die Effekte, die sich aus dem Unterschied zum Zustand vor dem
    /// Tick ergeben, und schaltet die Melodie. So bleibt die Logik in `tick`
    /// frei von Ton-Aufrufen.
    fn sound_after_tick(&mut self, ctx: &mut GameContext, before: &Audible) {
        const TITLE: u8 = 1;
        const LOOM: u8 = 2;
        const TRANSITION: u8 = 3;
        const IN_WORLD: u8 = 4;
        const PAUSE: u8 = 5;
        let now = self.audible();

        let completed = now.completions != before.completions;
        if completed {
            sound::cue(ctx, Cue::Complete);
        } else if now.toasts != before.toasts {
            sound::cue(ctx, Cue::Notice);
        }
        if now.rewinding && !before.rewinding {
            sound::cue(ctx, Cue::Rewind);
        }

        let opened = (now.journal && !before.journal)
            || (now.inventory && !before.inventory)
            || (now.settings && !before.settings)
            || (now.settings_capturing && !before.settings_capturing);
        let closed = (before.journal && !now.journal && !now.inventory)
            || (before.inventory && !now.inventory && !now.journal)
            || (before.settings && !now.settings);
        let state_cue = match (before.state, now.state) {
            (a, b) if a == b => None,
            (_, PAUSE) => Some(Cue::Pause),
            (PAUSE, _) => Some(Cue::Back),
            (TITLE, LOOM) | (LOOM, TRANSITION) => Some(Cue::Confirm),
            (LOOM, TITLE) => Some(Cue::Back),
            (IN_WORLD, LOOM) if !completed => Some(Cue::Back),
            _ => None,
        };
        if let Some(cue) = state_cue {
            sound::cue(ctx, cue);
        } else if opened {
            sound::cue(ctx, Cue::Confirm);
        } else if closed {
            sound::cue(ctx, Cue::Back);
        } else if now.loom_node != before.loom_node
            || now.overlay_row != before.overlay_row
            || now.settings_row != before.settings_row
            || self.settings_changed
            || (before.settings_capturing && !now.settings_capturing)
        {
            sound::cue(ctx, Cue::Move);
        }
        self.settings_changed = false;

        // Die Melodie läuft im Titel, im Loom und in Meridian. Übergang und
        // Pause lassen sie, wie sie ist.
        let wanted = match &self.state {
            GameState::InWorld(id) => Some(id == "meridian"),
            GameState::TitleScreen | GameState::Loom => Some(true),
            GameState::Loading | GameState::WorldTransition(_) | GameState::Pause => None,
        };
        if let Some(on) = wanted {
            if self.music_on != Some(on) {
                sound::set_music(ctx, on);
                self.music_on = Some(on);
            }
        }
    }
}

/// Der hörbare Teil des Zustands, vor und nach einem Tick verglichen.
#[derive(Debug, Clone, PartialEq)]
struct Audible {
    state: u8,
    loom_node: usize,
    journal: bool,
    inventory: bool,
    overlay_row: usize,
    settings: bool,
    settings_row: usize,
    settings_capturing: bool,
    toasts: u64,
    completions: u64,
    rewinding: bool,
}

/// Die Spielschrift: AmigoPixel der Engine, erweitert um Umlaute, ß und
/// Gedankenstriche (`assets/fonts/erweitern.py`).
/// Zeichenebene der Overlays: die der Engine-Schrift (`draw_text`).
const OVERLAY_Z: i32 = 100;

const GAME_FONT: &[u8] = include_bytes!("../../assets/fonts/threadwalker_pixel.ttf");
/// Native Größe der 5×7-Schrift, wie die eingebaute Schrift der Engine.
const GAME_FONT_PX: f32 = 7.0;

impl Game for Threadwalker {
    fn init(&mut self, ctx: &mut GameContext) {
        // Die Engine-Kamera ist mittig verankert und startet bei (0, 0).
        // Alle Layouts zeichnen in den Entwurfsbereich (0,0)–(480,270):
        // Die Kamera schaut auf dessen Mitte, er sitzt damit mittig im Bild.
        let centre = RenderVec2::new(crate::DESIGN_CX, crate::DESIGN_CY);
        ctx.camera.position = centre;
        ctx.camera.target = centre;

        // Eigene Pixelschrift: die Engine-Schrift kennt nur ASCII, deutsche
        // Texte brauchen Umlaute. Schlägt das Laden fehl, bleibt die
        // eingebaute Schrift der Engine aktiv.
        if let Ok(id) = ctx.fonts.load_font(GAME_FONT, GAME_FONT_PX) {
            let _ = ctx.fonts.set_default_font(id);
        }
        // Aktionen statt Tasten: Standardbelegung aus `assets/input.ron`,
        // darüber die Einstellungen (Sprache, Lautstärken, umbelegte Tasten).
        self.settings.apply(ctx, &mut self.locale);
        // Ton: Effekte und Melodie erzeugen und der Engine übergeben.
        sound::load(ctx);
        self.loom = LoomState::from_registry();
        self.player.set_flag("act1_start");
        self.state = GameState::TitleScreen;
    }

    fn update(&mut self, ctx: &mut GameContext) -> SceneAction {
        let before = self.audible();
        let action = self.tick(ctx);
        self.sound_after_tick(ctx, &before);
        action
    }

    /// Zustands-Hash für die Replays der Engine (`amigo run --record` /
    /// `--replay`) und die Tests der Spec `replays`: Spielzustand, Amigo,
    /// Bessi, Loom-Auswahl und die aktive Welt.
    fn state_hash(&self, _ctx: &GameContext) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        h.dbg(&self.state)
            .u(self.tick)
            .u(self.loom.selected_node as u64)
            .dbg(&self.bessi)
            .u(u64::from(self.rewind.total_rewinds))
            .dbg(&self.active_world.as_ref().and_then(|w| w.state_hash()));
        crate::replay::hash_player(&mut h, &self.player);
        Some(h.finish())
    }

    fn draw(&self, ctx: &mut DrawContext) {
        match &self.state {
            GameState::Loading => {
                ctx.draw_rect(crate::view_rect(), Color::BLACK);
                ctx.draw_text(&self.locale.get("loading"), 210.0, 130.0, Color::WHITE);
            }

            GameState::TitleScreen => {
                ctx.draw_rect(crate::view_rect(), Color::new(0.02, 0.02, 0.06, 1.0));

                ctx.draw_text(&self.locale.get("title_game"), 160.0, 90.0, Color::WHITE);
                ctx.draw_text(
                    &self.locale.get("title_subtitle"),
                    155.0,
                    110.0,
                    Color::new(0.6, 0.6, 0.7, 1.0),
                );

                ctx.draw_text(
                    &self.locale.get("title_start"),
                    185.0,
                    160.0,
                    Color::new(0.7, 0.7, 0.7, 1.0),
                );
                ctx.draw_text(
                    &self.locale.get("title_quit"),
                    190.0,
                    175.0,
                    Color::new(0.5, 0.5, 0.5, 1.0),
                );
                let lang = self.locale.current_locale().to_uppercase();
                ctx.draw_text(
                    &self.locale.get_fmt("title_language", &[("lang", &lang)]),
                    182.0,
                    190.0,
                    Color::new(0.4, 0.4, 0.5, 1.0),
                );
                ctx.draw_text(
                    &self.locale.get("title_settings"),
                    182.0,
                    205.0,
                    Color::new(0.4, 0.4, 0.5, 1.0),
                );

                // Bessi auf dem Titelbildschirm
                draw_bessi(ctx, &self.bessi, 240.0, 140.0);
            }

            GameState::Loom => {
                self.loom.draw(ctx, &self.player, &self.locale);
                // Bessi neben ausgewähltem Knoten – mit demselben Kamera-Offset,
                // mit dem das Loom seine Knoten zeichnet.
                if let Some(node) = self.loom.selected_world_node() {
                    let nx = node.x - (self.loom.camera_x - 240.0);
                    let ny = node.y - (self.loom.camera_y - 135.0);
                    draw_bessi(ctx, &self.bessi, nx + 14.0, ny - 4.0);
                }
            }

            GameState::WorldTransition(world_id) => {
                // Fade-Effekt
                let alpha = self.transition.as_ref().map(|t| t.progress).unwrap_or(1.0);
                ctx.draw_rect(crate::view_rect(), Color::new(0.0, 0.0, 0.0, alpha));
                let label = self
                    .transition
                    .as_ref()
                    .map(|t| t.display_name.as_str())
                    .unwrap_or(world_id.as_str());
                ctx.draw_text(label, 200.0, 130.0, Color::new(1.0, 1.0, 1.0, 1.0 - alpha));
            }

            GameState::InWorld(_) => {
                if let Some(ref world) = self.active_world {
                    world.draw(ctx, &self.player, &self.locale);
                    // Bessi schwebt ab dem Rostgarten (Welt 3) neben Amigo.
                    if self.player.story_flags.contains("bessi_found") {
                        if let Some((bx, by)) = world.companion_pos(&self.player) {
                            draw_bessi(ctx, &self.bessi, bx, by);
                        }
                    }
                    self.draw_rewind_overlay(ctx);
                }
            }

            GameState::Pause => {
                // Darunterliegende Szene zeichnen (vereinfacht: schwarzer Hintergrund)
                ctx.draw_rect(crate::view_rect(), Color::new(0.0, 0.0, 0.0, 0.7));

                ctx.draw_text(&self.locale.get("pause_title"), 210.0, 100.0, Color::WHITE);
                ctx.draw_text(
                    &self.locale.get("pause_resume"),
                    190.0,
                    140.0,
                    Color::new(0.7, 0.7, 0.7, 1.0),
                );
                let lang = self.locale.current_locale().to_uppercase();
                ctx.draw_text(
                    &self.locale.get_fmt("title_language", &[("lang", &lang)]),
                    188.0,
                    155.0,
                    Color::new(0.5, 0.5, 0.5, 1.0),
                );
                ctx.draw_text(
                    &self.locale.get("title_settings"),
                    188.0,
                    170.0,
                    Color::new(0.5, 0.5, 0.5, 1.0),
                );
            }
        }

        // Overlays über Loom/Welt. Die Engine zeichnet Schrift auf Ebene 100
        // (`draw_text`); auf derselben Ebene deckt das später gezeichnete
        // Panel die Schrift darunter ab, seine eigene Schrift liegt darüber.
        if matches!(self.state, GameState::Loom | GameState::InWorld(_))
            && (self.show_journal || self.show_inventory)
        {
            ctx.set_z(OVERLAY_Z);
            if self.show_journal {
                journal_ui::draw_journal(
                    ctx,
                    &self.player.journal,
                    self.journal_selected,
                    &self.locale,
                );
            }
            if self.show_inventory {
                inventory_ui::draw_inventory(
                    ctx,
                    &self.player.inventory,
                    &self.item_catalog,
                    self.inventory_selected,
                    &self.locale,
                );
            }
        }

        // Toasts liegen über allem, auch über offenen Overlays.
        ctx.set_z(OVERLAY_Z);
        self.draw_toasts(ctx);
        ctx.set_z(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eine Welt, die im ersten Tick fertig ist.
    struct DoneWorld;

    impl crate::worlds::World for DoneWorld {
        fn init(&mut self, _ctx: &mut GameContext) {}
        fn update(&mut self, _ctx: &mut GameContext, _player: &mut PlayerData) -> WorldAction {
            WorldAction::Complete { stars: 2 }
        }
        fn draw(&self, _ctx: &mut DrawContext, _player: &PlayerData, _locale: &GameLocale) {}
    }

    /// Spec ton AC-04: „Welt geschafft“ hat seinen Effekt und ersetzt den
    /// Hinweis-Ton und den Zurück-Ton desselben Ticks.
    #[test]
    fn ton_ac04_a_completed_world_plays_its_cue_instead_of_notice_and_back() {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.audio = AudioManager::new_silent("assets");
        let mut game = Threadwalker::new();
        game.init(&mut ctx);
        let genre = WorldRegistry::load_embedded()
            .get("kippfels")
            .map(|def| def.genre.clone())
            .expect("Kippfels in der Registry");
        game.active_world = Some(ActiveWorld::from_world(
            "kippfels",
            genre,
            Box::new(DoneWorld),
        ));
        game.state = GameState::InWorld("kippfels".into());
        // Ein Hinweis im selben Tick wie der Abschluss.
        let before = game.audible();
        game.push_toast("Hinweis".into());
        let _ = game.tick(&mut ctx);
        game.sound_after_tick(&mut ctx, &before);

        assert_eq!(game.state, GameState::Loom);
        assert!(game.player.worlds_completed.contains("kippfels"));
        let heard = |ctx: &GameContext, cue: Cue| ctx.audio.playing_count(cue.name());
        assert_eq!(heard(&ctx, Cue::Complete), 1);
        assert_eq!(heard(&ctx, Cue::Notice), 0, "der Hinweis-Ton entfällt");
        assert_eq!(heard(&ctx, Cue::Back), 0, "kein Zurück-Ton");

        // Ein Hinweis allein klingt als Hinweis.
        let before = game.audible();
        game.push_toast("Hinweis".into());
        game.sound_after_tick(&mut ctx, &before);
        assert_eq!(heard(&ctx, Cue::Notice), 1);
    }

    #[test]
    fn toast_queue_only_expires_visible_toasts() {
        let mut game = Threadwalker::new();
        for i in 0..5 {
            game.push_toast(format!("toast {i}"));
        }
        // Sichtbare Toasts laufen ab, die wartenden behalten ihre volle Dauer.
        game.tick_toasts(TOAST_DURATION + 0.01);
        assert_eq!(game.toasts.len(), 5 - TOAST_VISIBLE);
        assert!(game
            .toasts
            .iter()
            .all(|(_, t)| (*t - TOAST_DURATION).abs() < f32::EPSILON));
        assert_eq!(game.toasts[0].0, "toast 3");
    }

    #[test]
    fn world_elapsed_is_relative_to_entry() {
        // Bug: record_world_completion bekam die kumulierte Gesamtspielzeit.
        let mut game = Threadwalker::new();
        game.player.playtime = 600.0;
        game.world_entered_at = 570.0;
        assert!((game.world_elapsed() - 30.0).abs() < f64::EPSILON);
        // Nach Quickload auf einen älteren Stand nie negativ.
        game.player.playtime = 100.0;
        assert_eq!(game.world_elapsed(), 0.0);
    }

    #[test]
    fn tick_dt_matches_engine_tick() {
        assert!((crate::TICK_DT - 1.0 / 60.0).abs() < 1e-6);
    }
}
