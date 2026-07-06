use amigo_engine::prelude::*;

use crate::bessi::BessiState;
use crate::bessi::bessi_behavior::{draw_bessi, update_bessi_idle};
use crate::loom::LoomState;
use crate::loom::transition::WorldTransition;
use crate::player::PlayerData;
use crate::systems::difficulty::PerformanceTracker;
use crate::systems::persistence::GamePersistence;
use crate::systems::rewind::GameRewind;
use crate::worlds::{ActiveWorld, WorldAction};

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
        }
    }

    /// Welt betreten.
    fn enter_world(&mut self, world_id: &str, ctx: &mut GameContext) {
        self.active_world = ActiveWorld::create(world_id, ctx);
        self.state = GameState::InWorld(world_id.to_string());
    }

    /// Zurück zum Loom.
    fn return_to_loom(&mut self) {
        self.active_world = None;
        self.state = GameState::Loom;
    }
}

impl Game for Threadwalker {
    fn init(&mut self, _ctx: &mut GameContext) {
        self.loom = LoomState::from_registry();
        self.state = GameState::TitleScreen;
    }

    fn update(&mut self, ctx: &mut GameContext) -> SceneAction {
        let dt = ctx.time.dt;

        // Bessi idle-Animation immer updaten
        update_bessi_idle(&mut self.bessi, dt);

        // Spielzeit tracken (nur im eigentlichen Spiel, nicht in Menüs/Pause)
        if matches!(
            self.state,
            GameState::Loom | GameState::WorldTransition(_) | GameState::InWorld(_)
        ) {
            self.player.playtime += dt as f64;
        }

        // Merker für den Pause-Toggle unten: Entpausen und erneutes Pausieren
        // dürfen nicht denselben Tastendruck im selben Frame konsumieren.
        let was_paused = matches!(self.state, GameState::Pause);

        match &self.state {
            GameState::Loading => {
                self.state = GameState::TitleScreen;
            }

            GameState::TitleScreen => {
                if ctx.input.pressed(KeyCode::Enter) || ctx.input.pressed(KeyCode::Space) {
                    self.state = GameState::Loom;
                }
                if ctx.input.pressed(KeyCode::Escape) {
                    return SceneAction::Quit;
                }
            }

            GameState::Loom => {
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

                if ctx.input.pressed(KeyCode::Escape) {
                    self.state = GameState::TitleScreen;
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
                if let Some(ref mut world) = self.active_world {
                    match world.update(ctx, &mut self.player) {
                        WorldAction::Continue => {}
                        WorldAction::ExitToLoom => {
                            self.return_to_loom();
                        }
                        WorldAction::Complete { stars } => {
                            let wid = world.world_id.clone();
                            // Sterne und Story-Flag nur beim Erstabschluss –
                            // sonst wären sie durch Wiederholen farmbar.
                            if self.player.worlds_completed.insert(wid.clone()) {
                                self.player.total_stars += stars as u32;
                                self.player
                                    .story_flags
                                    .insert(format!("{}_complete", wid));
                            }
                            self.return_to_loom();
                        }
                    }
                }
            }

            GameState::Pause => {
                if ctx.input.pressed(KeyCode::Escape) || ctx.input.pressed(KeyCode::KeyP) {
                    // Zurück zum vorherigen State – vereinfacht: zurück zur Welt oder Loom
                    if self.active_world.is_some() {
                        let wid = self.active_world.as_ref().unwrap().world_id.clone();
                        self.state = GameState::InWorld(wid);
                    } else {
                        self.state = GameState::Loom;
                    }
                }
            }
        }

        // Pause-Toggle (nur in Loom oder InWorld). `!was_paused` verhindert,
        // dass der P-Druck, der gerade entpaust hat, sofort wieder pausiert.
        if !was_paused
            && matches!(self.state, GameState::Loom | GameState::InWorld(_))
            && ctx.input.pressed(KeyCode::KeyP)
        {
            self.state = GameState::Pause;
        }

        // Quicksave (F5) / Quickload (F9) – funktioniert in Loom und InWorld.
        if matches!(self.state, GameState::Loom | GameState::InWorld(_)) {
            if ctx.input.pressed(KeyCode::F5) {
                let save = GamePersistence::build_save(
                    &self.player,
                    &self.bessi,
                    &self.rewind,
                    &self.performance,
                );
                let _ = self.persistence.save(0, "Quicksave", &save);
            }
            if ctx.input.pressed(KeyCode::F9) {
                if let Ok(save) = self.persistence.load(0) {
                    self.player = save.player;
                    self.bessi = save.bessi;
                    self.performance = save.performance;
                    self.rewind.apply_save_data(&save.rewind);
                    self.active_world = None;
                    self.state = GameState::Loom;
                }
            }
        }

        SceneAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext) {
        match &self.state {
            GameState::Loading => {
                ctx.draw_rect(Rect::new(0.0, 0.0, 480.0, 270.0), Color::BLACK);
                ctx.draw_text("Laden...", 210.0, 130.0, Color::WHITE);
            }

            GameState::TitleScreen => {
                ctx.draw_rect(Rect::new(0.0, 0.0, 480.0, 270.0), Color::new(0.02, 0.02, 0.06, 1.0));

                ctx.draw_text("THREADWALKER", 160.0, 90.0, Color::WHITE);
                ctx.draw_text(
                    "Die Fäden aller Welten",
                    155.0,
                    110.0,
                    Color::new(0.6, 0.6, 0.7, 1.0),
                );

                ctx.draw_text(
                    "[ENTER] Starten",
                    185.0,
                    160.0,
                    Color::new(0.7, 0.7, 0.7, 1.0),
                );
                ctx.draw_text(
                    "[ESC] Beenden",
                    190.0,
                    175.0,
                    Color::new(0.5, 0.5, 0.5, 1.0),
                );

                // Bessi auf dem Titelbildschirm
                draw_bessi(ctx, &self.bessi, 240.0, 140.0);
            }

            GameState::Loom => {
                self.loom.draw(ctx, &self.player);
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
                let alpha = self
                    .transition
                    .as_ref()
                    .map(|t| t.progress)
                    .unwrap_or(1.0);
                ctx.draw_rect(
                    Rect::new(0.0, 0.0, 480.0, 270.0),
                    Color::new(0.0, 0.0, 0.0, alpha),
                );
                let label = self
                    .transition
                    .as_ref()
                    .map(|t| t.display_name.as_str())
                    .unwrap_or(world_id.as_str());
                ctx.draw_text(
                    label,
                    200.0,
                    130.0,
                    Color::new(1.0, 1.0, 1.0, 1.0 - alpha),
                );
            }

            GameState::InWorld(_) => {
                if let Some(ref world) = self.active_world {
                    world.draw(ctx, &self.player);
                    // Bessi schwebt ab dem Rostgarten (Welt 3) neben Amigo.
                    if self.player.story_flags.contains("met_bessi") {
                        if let Some((bx, by)) = world.companion_pos(&self.player) {
                            draw_bessi(ctx, &self.bessi, bx, by);
                        }
                    }
                }
            }

            GameState::Pause => {
                // Darunterliegende Szene zeichnen (vereinfacht: schwarzer Hintergrund)
                ctx.draw_rect(
                    Rect::new(0.0, 0.0, 480.0, 270.0),
                    Color::new(0.0, 0.0, 0.0, 0.7),
                );

                ctx.draw_text("PAUSE", 210.0, 100.0, Color::WHITE);
                ctx.draw_text(
                    "[P] Fortsetzen",
                    190.0,
                    140.0,
                    Color::new(0.7, 0.7, 0.7, 1.0),
                );
                ctx.draw_text(
                    "[ESC] Fortsetzen",
                    185.0,
                    155.0,
                    Color::new(0.7, 0.7, 0.7, 1.0),
                );
            }
        }
    }
}
