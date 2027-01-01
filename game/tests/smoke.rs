//! Headless-Smoke-Test: treibt `Threadwalker` ohne Fenster durch Update und
//! Draw. Ersetzt keinen Playtest, fängt aber Panics, falsche Zustands-
//! übergänge und Brüche durch Engine-Upgrades in den Kernpfaden ab.

use amigo_engine::amigo_core::RenderVec2;
use amigo_engine::amigo_input::action_map::ActionSnapshot;
use amigo_engine::amigo_render::texture::TextureId;
use amigo_engine::amigo_ui::UiDrawCommand;
use amigo_engine::prelude::*;
use winit::event::ElementState;
use winit::keyboard::PhysicalKey;

use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
use threadwalker::input::{self, act};
use threadwalker::settings::{self, Row, Settings};
use threadwalker::sound::{self, Cue};
use threadwalker::states::{GameState, Threadwalker};
use threadwalker::{SCREEN_H, SCREEN_W, VIEW_BOTTOM, VIEW_LEFT, VIEW_RIGHT, VIEW_TOP};

struct Harness {
    game: Threadwalker,
    ctx: GameContext,
}

impl Harness {
    fn new() -> Self {
        Self::with_game(Threadwalker::new())
    }

    fn with_game(mut game: Threadwalker) -> Self {
        let mut ctx = GameContext::new(SCREEN_W, SCREEN_H, "assets");
        // Wie die Engine ohne Fenster: das stumme Backend. Jeder Ton-Aufruf
        // wirkt, nichts ist zu hören, und `playing_count` zählt mit.
        ctx.audio = AudioManager::new_silent("assets");
        game.init(&mut ctx);
        Self { game, ctx }
    }

    /// Ein Tick, in dem nur Aktionen ausgelöst sind, keine Taste: so kommt
    /// ein Gamepad-Knopf beim Spiel an.
    fn act(&mut self, actions: &[&str]) -> SceneAction {
        let pressed = actions.iter().map(|a| a.to_string()).collect();
        self.ctx.actions.restore(&ActionSnapshot {
            pressed,
            ..ActionSnapshot::default()
        });
        self.ctx.ui.begin();
        let action = self.game.update(&mut self.ctx);
        self.draw();
        self.ctx.actions.restore(&ActionSnapshot::default());
        action
    }

    /// Wie oft der Effekt bisher gespielt wurde. Das stumme Backend rechnet
    /// keinen Ton zu Ende, also zählt jeder Start weiter mit.
    fn heard(&self, cue: Cue) -> usize {
        self.ctx.audio.playing_count(cue.name())
    }

    /// Die Texte, die das Spiel in diesem Tick über `ctx.ui` gezeichnet hat.
    fn ui_texts(&self) -> Vec<String> {
        self.ctx
            .ui
            .draw_commands()
            .iter()
            .filter_map(|c| match c {
                UiDrawCommand::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Ein Tick wie im Engine-Loop: Tasten rein, `update`, `draw`, danach die
    /// Ein-Tick-Ereignisse löschen (entspricht `end_tick_input`).
    fn tick(&mut self, pressed: &[KeyCode], held: &[KeyCode]) -> SceneAction {
        for &k in pressed.iter().chain(held) {
            self.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Pressed);
        }
        self.ctx.update_actions();
        // Wie die Engine: die Oberfläche des letzten Ticks verwerfen.
        self.ctx.ui.begin();
        let action = self.game.update(&mut self.ctx);
        self.draw();
        for &k in pressed {
            self.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Released);
        }
        self.ctx.input.begin_frame();
        action
    }

    fn draw(&self) {
        self.drawn();
    }

    /// Zeichnet einen Frame wie die Engine (Kamera aus dem Spielkontext) und
    /// gibt die Draw-Liste zurück.
    fn drawn(&self) -> Vec<SpriteInstance> {
        let mut sprites = Vec::new();
        {
            let mut draw = DrawContext::new(
                &mut sprites,
                &self.ctx,
                self.ctx.camera.effective_position(),
                SCREEN_W,
                SCREEN_H,
                1.0,
                TextureId(0),
            );
            self.game.draw(&mut draw);
        }
        sprites
    }

    fn press(&mut self, key: KeyCode) {
        self.tick(&[key], &[]);
    }

    fn idle(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.tick(&[], &[]);
        }
    }

    fn hold(&mut self, keys: &[KeyCode], ticks: usize) {
        for _ in 0..ticks {
            self.tick(&[], keys);
        }
        for &k in keys {
            self.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Released);
        }
        self.ctx.input.begin_frame();
    }

    /// Wählt im Loom den Knoten `id` per TAB an und betritt die Welt.
    fn enter_world(&mut self, id: &str) {
        assert_eq!(self.game.state, GameState::Loom);
        for _ in 0..self.game.loom.nodes.len() {
            if self.game.loom.nodes[self.game.loom.selected_node].id == id {
                break;
            }
            self.press(KeyCode::Tab);
        }
        assert_eq!(self.game.loom.nodes[self.game.loom.selected_node].id, id);
        self.press(KeyCode::Enter);
        assert_eq!(self.game.state, GameState::WorldTransition(id.to_string()));
        // Übergang dauert 0,5 s.
        self.idle(40);
        assert_eq!(self.game.state, GameState::InWorld(id.to_string()));
    }
}

#[test]
fn title_loom_and_worlds_run_headless() {
    let mut h = Harness::new();
    assert_eq!(h.game.state, GameState::TitleScreen);
    h.idle(5);

    // Titel → Loom
    h.press(KeyCode::Enter);
    assert_eq!(h.game.state, GameState::Loom);
    h.idle(30);

    // Meridian betreten, etwas laufen, zurück zum Loom.
    h.enter_world("meridian");
    h.hold(&[KeyCode::KeyD], 60);
    h.hold(&[KeyCode::KeyW], 30);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);

    // Kippfels: laufen, flippen, Rewind halten, zurück.
    h.enter_world("kippfels");
    h.hold(&[KeyCode::KeyD], 240);
    h.press(KeyCode::Space);
    h.idle(30);
    // Während Q gehalten wird, spult die Welt zurück …
    h.tick(&[], &[KeyCode::KeyQ]);
    assert!(
        h.game.rewind.is_rewinding(),
        "Q halten muss in Kippfels zurückspulen"
    );
    h.hold(&[KeyCode::KeyQ], 59);
    // … die Kosten werden im ersten Tick nach dem Loslassen verbucht.
    h.idle(1);
    assert!(!h.game.rewind.is_rewinding());
    assert_eq!(h.game.rewind.total_rewinds, 1);
    h.idle(10);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);

    // Overlays im Loom öffnen und schließen.
    h.press(KeyCode::KeyJ);
    h.idle(3);
    h.press(KeyCode::Escape);
    h.press(KeyCode::KeyI);
    h.idle(3);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);

    // Pause und zurück.
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Pause);
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Loom);

    // Zurück zum Titel, Sprache wechseln, alles noch einmal in EN zeichnen.
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::TitleScreen);
    h.press(KeyCode::F10);
    assert_eq!(h.game.locale.current_locale(), "en");
    h.press(KeyCode::Enter);
    h.enter_world("meridian");
    h.idle(30);
    h.press(KeyCode::Escape);
    h.enter_world("kippfels");
    h.idle(30);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
}

#[test]
fn locked_world_cannot_be_entered_headless() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.game.state, GameState::Loom);
    // Rostgarten braucht den Gravitit-Kristall.
    for _ in 0..h.game.loom.nodes.len() {
        if h.game.loom.nodes[h.game.loom.selected_node].id == "rostgarten" {
            break;
        }
        h.press(KeyCode::Tab);
    }
    h.press(KeyCode::Enter);
    assert_eq!(
        h.game.state,
        GameState::Loom,
        "gesperrte Welt darf nicht starten"
    );

    // Mit Item: Welt öffnet sich und läuft samt Bessi-Intro.
    h.game.player.inventory.add("gravitit_crystal", 1);
    h.idle(1);
    h.enter_world("rostgarten");
    h.idle(200);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
}

/// Spec meer: AC-01 (echte Welt statt Platzhalter, Bessi dabei), AC-15
/// (Escape ohne Abschluss), AC-17 (Update/Draw mit Blick- und
/// Bewegungstasten ohne Panic).
#[test]
fn meer_runs_headless_with_look_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    // Das Meer ist durch den Schattenschlüssel aus dem Kabinett verriegelt.
    h.game.player.inventory.add("shadow_key", 1);
    // Bessi wurde im Rostgarten gefunden – nur dann zeichnet das Spiel sie.
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("meer");

    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(
        world.companion_pos(&h.game.player).is_some(),
        "echte Meer-Welt mit Bessi statt Coming-soon-Platzhalter"
    );

    // Laufen, ins Wasser schauen (Space und E), laufen und schauen zugleich.
    h.hold(&[KeyCode::KeyD], 60);
    h.hold(&[KeyCode::Space], 90);
    h.hold(&[KeyCode::KeyE, KeyCode::KeyW], 90);
    h.hold(&[KeyCode::KeyW, KeyCode::KeyA], 120);
    // Am Wasser lange schauen: die Erinnerung kann dabei leerlaufen
    // (sanfter Reset); geprüft wird hier nur, dass nichts panickt.
    h.hold(&[KeyCode::KeyA], 30);
    h.hold(&[KeyCode::Space], 300);
    assert_eq!(h.game.state, GameState::InWorld("meer".into()));

    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.worlds_completed.contains("meer"));
    assert!(!h.game.player.has_flag("meer_complete"));
    assert!(!h.game.player.inventory.has("deep_coral"));

    // Noch einmal in EN zeichnen.
    h.game.locale.toggle_language();
    h.enter_world("meer");
    h.idle(30);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
}

/// Spec amboss: AC-01 (echte Welt mit Einführung statt Platzhalter, Bessi
/// dabei), AC-13 (Escape mitten im Schmieden ohne Abschluss), AC-15
/// (mindestens 900 Ticks Update/Draw mit Schlägen ohne Panic).
#[test]
fn amboss_runs_headless_with_strikes_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    // Der Amboss ist durch die Tiefenkoralle aus dem Meer verriegelt.
    h.game.player.inventory.add("deep_coral", 1);
    // Bessi wurde im Rostgarten gefunden – nur dann zeichnet das Spiel sie.
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("amboss");

    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(
        world.companion_pos(&h.game.player).is_some(),
        "echte Ambosswelt mit Bessi statt Coming-soon-Platzhalter"
    );

    // Einführung: drei Zeilen weiterschalten (Space, K, Space).
    h.press(KeyCode::Space);
    h.press(KeyCode::KeyK);
    h.press(KeyCode::Space);
    // Schmieden: ungefähr im Takt schlagen, abwechselnd Space und K.
    for i in 0..60 {
        h.idle(14);
        h.press(if i % 2 == 0 {
            KeyCode::Space
        } else {
            KeyCode::KeyK
        });
    }
    assert_eq!(h.game.state, GameState::InWorld("amboss".into()));

    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.worlds_completed.contains("amboss"));
    assert!(!h.game.player.has_flag("amboss_complete"));
    assert!(!h.game.player.inventory.has("iron_bloom"));
}

/// Spec sporenwolke: AC-01 (echte Welt statt Platzhalter, Bessi dabei),
/// AC-15 (Escape ohne Abschluss), AC-17 (mindestens 600 Ticks Update/Draw mit
/// Köderwahl, Köderlegen und Bewegung ohne Panic).
#[test]
fn sporenwolke_runs_headless_with_bait_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    // Die Sporenwolke ist durch die Eisenblüte vom Amboss verriegelt.
    h.game.player.inventory.add("iron_bloom", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("sporenwolke");

    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(
        world.companion_pos(&h.game.player).is_some(),
        "echte Sporenwolke mit Bessi statt Coming-soon-Platzhalter"
    );

    // Zum Leuchter-Nest hoch, Köder legen, zurückweichen, warten, zurück.
    h.hold(&[KeyCode::KeyD], 30);
    h.hold(&[KeyCode::KeyW], 130);
    h.press(KeyCode::Digit2);
    h.press(KeyCode::Digit1);
    h.press(KeyCode::Space);
    h.hold(&[KeyCode::KeyS], 120);
    h.idle(200);
    h.hold(&[KeyCode::KeyW], 100);
    h.press(KeyCode::KeyE);
    h.press(KeyCode::Digit3);
    h.press(KeyCode::Space);
    h.idle(60);
    assert_eq!(h.game.state, GameState::InWorld("sporenwolke".into()));

    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.worlds_completed.contains("sporenwolke"));
    assert!(!h.game.player.has_flag("sporenwolke_complete"));
    assert!(!h.game.player.inventory.has("spore_echo"));
}

/// Spec frequenz: AC-01 (echte Welt statt Platzhalter, Bessi dabei), AC-15
/// (Escape ohne Abschluss), AC-17 (mindestens 900 Ticks Update/Draw mit
/// Bewegung und Schüssen ohne Panic).
#[test]
fn frequenz_runs_headless_with_shots_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    // Die Frequenz ist durch das Sporenecho aus der Sporenwolke verriegelt.
    h.game.player.inventory.add("spore_echo", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("frequenz");

    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(
        world.companion_pos(&h.game.player).is_some(),
        "echte Frequenz mit Bessi statt Coming-soon-Platzhalter"
    );

    // Fliegen und schießen, mal im Takt, mal daneben, über einen Neustart
    // hinweg (Dauerfeuer daneben leert die Resonanz).
    for i in 0..40 {
        let dir = if i % 4 < 2 {
            KeyCode::KeyA
        } else {
            KeyCode::KeyD
        };
        h.hold(&[dir, KeyCode::KeyW], 17);
        h.press(if i % 2 == 0 {
            KeyCode::Space
        } else {
            KeyCode::KeyK
        });
    }
    h.hold(&[KeyCode::KeyS], 200);
    assert_eq!(h.game.state, GameState::InWorld("frequenz".into()));

    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.worlds_completed.contains("frequenz"));
    assert!(!h.game.player.has_flag("frequenz_complete"));
    assert!(!h.game.player.inventory.has("rhythm_shard"));
}

/// Spec knochenhain: AC-15 (Escape ohne Abschluss), AC-18 (mindestens 3000
/// Ticks Update/Draw mit Bewegung und Tasten ohne Panic, Bessi dabei).
#[test]
fn knochenhain_runs_headless_with_chopping_building_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.game.player.inventory.add("rhythm_shard", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("knochenhain");
    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(
        world.companion_pos(&h.game.player).is_some(),
        "echter Knochenhain mit Bessi statt Coming-soon-Platzhalter"
    );
    let mut ticks = 0;
    for i in 0..60 {
        let dir = [KeyCode::KeyA, KeyCode::KeyW, KeyCode::KeyD, KeyCode::KeyS][i % 4];
        h.hold(&[dir], 20);
        h.press(KeyCode::Space);
        h.press(if i % 3 == 0 {
            KeyCode::KeyB
        } else {
            KeyCode::KeyE
        });
        if i == 20 {
            h.press(KeyCode::KeyN);
        }
        ticks += 23;
    }
    h.idle(3200 - ticks);
    assert_eq!(h.game.state, GameState::InWorld("knochenhain".into()));
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.worlds_completed.contains("knochenhain"));
    assert!(!h.game.player.inventory.has("bone_marrow"));
}

/// Spec parlament: AC-12 (Escape ohne Abschluss), AC-15 (mindestens 3000
/// Ticks Update/Draw mit Tasten ohne Panic, Bessi dabei).
#[test]
fn parlament_runs_headless_with_choice_moves_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.game.player.inventory.add("bone_marrow", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("parlament");
    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(world.companion_pos(&h.game.player).is_some());
    h.idle(2);
    h.press(KeyCode::KeyS);
    h.press(KeyCode::Space);
    let keys = [
        KeyCode::KeyD,
        KeyCode::Space,
        KeyCode::KeyD,
        KeyCode::Space,
        KeyCode::Space,
        KeyCode::KeyS,
        KeyCode::KeyX,
        KeyCode::Enter,
    ];
    for i in 0..300 {
        h.press(keys[i % keys.len()]);
        h.idle(9);
    }
    assert_eq!(h.game.state, GameState::InWorld("parlament".into()));
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.inventory.has("voting_seal"));
}

/// Spec glaszeit: AC-10 (Escape ohne Abschluss), AC-13 (mindestens 2000
/// Ticks Update/Draw mit Tasten ohne Panic, Bessi dabei).
#[test]
fn glaszeit_runs_headless_with_time_shifts_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.game.player.inventory.add("voting_seal", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("glaszeit");
    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(world.companion_pos(&h.game.player).is_some());
    let keys = [KeyCode::KeyD, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyW];
    let eras = [
        KeyCode::Digit1,
        KeyCode::Digit3,
        KeyCode::Tab,
        KeyCode::Digit2,
    ];
    for i in 0..100 {
        h.hold(&[keys[i % 4]], 20);
        h.press(eras[i % 4]);
        h.press(KeyCode::Space);
    }
    assert_eq!(h.game.state, GameState::InWorld("glaszeit".into()));
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.inventory.has("glass_memory"));
}

/// Spec inverser-meridian: AC-12 (Escape ohne Abschluss), AC-15 (mindestens
/// 2000 Ticks Update/Draw ohne Panic, Bessi dabei).
#[test]
fn inverse_meridian_runs_headless_with_talk_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.game.player.inventory.add("glass_memory", 1);
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    h.enter_world("inverse_meridian");
    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(world.companion_pos(&h.game.player).is_some());
    let keys = [KeyCode::KeyA, KeyCode::KeyW, KeyCode::KeyD, KeyCode::KeyS];
    for i in 0..80 {
        h.hold(&[keys[i % 4]], 24);
        h.press(KeyCode::Space);
    }
    assert_eq!(h.game.state, GameState::InWorld("inverse_meridian".into()));
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.inventory.has("inverse_thread"));
}

/// Spec archiv: AC-16 (Escape ohne Abschluss, Splitter bleiben), AC-19
/// (mindestens 3000 Ticks Update/Draw ohne Panic, Bessi dabei).
#[test]
fn archiv_runs_headless_with_keys_and_escape() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.game.player.inventory.add("inverse_thread", 1);
    h.game.player.set_flag("bessi_found");
    h.game.player.set_flag("archiv_splitter_flucht");
    h.idle(1);
    h.enter_world("archiv");
    h.idle(1);
    let world = h.game.active_world.as_ref().expect("aktive Welt");
    assert!(world.companion_pos(&h.game.player).is_some());
    let keys = [KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS];
    for i in 0..120 {
        h.hold(&[keys[i % 4]], 24);
        h.press(KeyCode::Space);
    }
    assert_eq!(h.game.state, GameState::InWorld("archiv".into()));
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(!h.game.player.has_flag("archiv_complete"));
    assert!(h.game.player.has_flag("archiv_splitter_flucht"));
}

// ---------------------------------------------------------------------------
// Spec aufloesung-640x360
// ---------------------------------------------------------------------------

/// Deckt eine einzelne Fläche den ganzen Sichtbereich?
fn covers_view(sprites: &[SpriteInstance]) -> bool {
    sprites.iter().any(|s| {
        s.x <= VIEW_LEFT
            && s.y <= VIEW_TOP
            && s.x + s.width >= VIEW_RIGHT
            && s.y + s.height >= VIEW_BOTTOM
    })
}

/// Harness im Loom mit allen Schlüssel-Items, damit jede Welt betretbar ist.
fn loom_with_all_keys() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    for item in [
        "gravitit_crystal",
        "living_seed",
        "shadow_key",
        "deep_coral",
        "iron_bloom",
        "spore_echo",
        "rhythm_shard",
        "bone_marrow",
        "voting_seal",
        "glass_memory",
        "inverse_thread",
    ] {
        h.game.player.inventory.add(item, 1);
    }
    h.game.player.set_flag("bessi_found");
    h.idle(1);
    assert_eq!(h.game.state, GameState::Loom);
    h
}

/// AC-02: Die Kamera zeigt den Sichtbereich, der Entwurfsbereich sitzt mittig.
#[test]
fn camera_shows_the_view_with_the_design_area_centred() {
    let h = Harness::new();
    assert_eq!((SCREEN_W, SCREEN_H), (640.0, 360.0));
    let view = h.ctx.camera.view_rect();
    assert_eq!(
        (view.x, view.y, view.w, view.h),
        (-80.0, -45.0, 640.0, 360.0)
    );
    assert_eq!(
        (VIEW_LEFT, VIEW_TOP, VIEW_RIGHT, VIEW_BOTTOM),
        (-80.0, -45.0, 560.0, 315.0)
    );
    let mid = h.ctx.camera.world_to_screen(RenderVec2::new(240.0, 135.0));
    assert_eq!(
        (mid.x, mid.y),
        (320.0, 180.0),
        "(240,135) liegt in der Bildmitte"
    );
}

/// AC-03 und AC-08: Jeder Zustand füllt den ganzen Sichtbereich, und der
/// Durchlauf durch alle Welten läuft ohne Panic.
#[test]
fn every_screen_fills_the_whole_view() {
    // Laden: der Zustand vor `init`.
    let mut h = Harness::new();
    h.game = Threadwalker::new();
    assert_eq!(h.game.state, GameState::Loading);
    assert!(covers_view(&h.drawn()), "Laden");

    let mut h = Harness::new();
    h.idle(5);
    assert_eq!(h.game.state, GameState::TitleScreen);
    assert!(covers_view(&h.drawn()), "Titel");

    let mut h = loom_with_all_keys();
    assert!(covers_view(&h.drawn()), "Loom");
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Pause);
    assert!(covers_view(&h.drawn()), "Pause");
    h.press(KeyCode::KeyP);

    // Welt-Übergang: Meridian anwählen, mitten im Übergang prüfen.
    h.press(KeyCode::Enter);
    assert!(matches!(h.game.state, GameState::WorldTransition(_)));
    h.idle(5);
    assert!(covers_view(&h.drawn()), "Welt-Übergang");
    h.idle(40);
    h.press(KeyCode::Escape);

    for world in [
        "meridian",
        "kippfels",
        "rostgarten",
        "kabinett",
        "meer",
        "amboss",
        "sporenwolke",
        "frequenz",
        "knochenhain",
        "parlament",
        "glaszeit",
        "inverse_meridian",
        "archiv",
    ] {
        assert_eq!(h.game.state, GameState::Loom, "vor {world}");
        h.enter_world(world);
        h.idle(30);
        assert!(covers_view(&h.drawn()), "{world}");
        h.press(KeyCode::Escape);
    }
}

/// AC-04: Wo Karte unter dem Rand liegt, zeichnet eine Kamera-Welt sie auch.
#[test]
fn camera_world_draws_map_tiles_in_the_margin() {
    let mut h = loom_with_all_keys();
    // Kippfels: Die Karte ist 1920 Pixel breit (Felder zu 32 Pixeln) und
    // reicht beim Betreten rechts über den Entwurfsbereich hinaus.
    h.enter_world("kippfels");
    h.idle(5);
    let sprites = h.drawn();
    let tiles_right = sprites
        .iter()
        .filter(|s| s.width == 32.0 && s.height == 32.0 && s.x >= 480.0)
        .count();
    assert!(tiles_right > 0, "Karten-Felder im rechten Rand");
}

/// AC-05: Der Lebensbalken sitzt in der linken oberen Bildecke.
#[test]
fn hud_health_bar_sits_in_the_top_left_corner_of_the_view() {
    let mut h = loom_with_all_keys();
    h.enter_world("kabinett");
    h.idle(5);
    let sprites = h.drawn();
    let bar = sprites
        .iter()
        .find(|s| s.width == 80.0 && s.height == 8.0)
        .expect("Lebensbalken-Hintergrund");
    assert!((bar.x - VIEW_LEFT).abs() <= 16.0, "x = {}", bar.x);
    assert!((bar.y - VIEW_TOP).abs() <= 16.0, "y = {}", bar.y);
}

/// Regression aus der Fenster-Prüfung: Steuerungshinweise lagen auf der Karte
/// (unlesbar in Sporenwolke, Kippfels, Frequenz). Sie gehören in den unteren
/// Rand unter dem Entwurfsbereich.
#[test]
fn control_hints_sit_in_the_bottom_margin() {
    let mut h = loom_with_all_keys();
    for world in [
        "meridian",
        "kippfels",
        "rostgarten",
        "kabinett",
        "meer",
        "amboss",
        "sporenwolke",
        "frequenz",
        "knochenhain",
        "parlament",
        "glaszeit",
        "inverse_meridian",
        "archiv",
    ] {
        h.enter_world(world);
        h.idle(20);
        if world == "rostgarten" {
            // Bessis Einführung abwarten und weiterschalten.
            h.idle(200);
            h.press(KeyCode::Space);
            h.idle(5);
        }
        let sprites = h.drawn();
        // Schrift-Glyphen sind kleine Quads; Hintergründe und Karten sind größer.
        let glyphs_below = sprites
            .iter()
            .filter(|s| s.height <= 8.0 && s.width <= 8.0 && s.y >= threadwalker::DESIGN_H)
            .count();
        assert!(glyphs_below >= 10, "{world}: Hinweis nicht im unteren Rand");
        h.press(KeyCode::Escape);
    }
}

/// Fenster-Befund: Texte von Loom und Welt schienen durch Journal und
/// Inventar, weil die Engine Schrift auf Ebene 100 zeichnet und die Panels auf
/// Ebene 0 lagen. Das Panel muss nach dem Sortieren über allem Früheren und
/// unter seiner eigenen Schrift liegen.
#[test]
fn overlays_cover_the_text_beneath_them() {
    let mut h = loom_with_all_keys();
    h.game.player.set_flag("bessi_found");
    for (key, w, hgt) in [(KeyCode::KeyJ, 360.0, 210.0), (KeyCode::KeyI, 320.0, 190.0)] {
        h.press(key);
        let sprites = h.drawn();
        let at = sprites
            .iter()
            .position(|s| s.width == w && s.height == hgt)
            .expect("Overlay-Panel");
        let panel = sprites[at].z_order;
        let beneath = sprites[..at].iter().map(|s| s.z_order).max().unwrap_or(0);
        assert!(
            panel >= beneath,
            "{key:?}: Panel {panel} unter Ebene {beneath}"
        );
        assert!(
            sprites[at + 1..].iter().all(|s| s.z_order >= panel),
            "{key:?}: Overlay-Inhalt unter dem Panel"
        );
        h.press(key);
    }
}

/// Spec orins-tagebuch AC-04: Im offenen Journal wählt ↑/↓ einen Eintrag,
/// die Auswahl bleibt an den Grenzen stehen und tut bei leerem Journal nichts.
#[test]
fn the_journal_selection_follows_the_arrow_keys() {
    let mut h = loom_with_all_keys();
    for e in &mut h.game.player.journal.entries {
        e.discovered = false;
    }
    h.press(KeyCode::KeyJ);
    assert!(h.game.journal_open());
    h.press(KeyCode::ArrowDown);
    assert_eq!(h.game.journal_selected(), 0, "leeres Journal: nichts");
    h.press(KeyCode::KeyJ);

    for k in 1..=7 {
        h.game.player.set_flag(&format!("orin_journal_{k}"));
    }
    h.idle(1);
    let count = h
        .game
        .player
        .journal
        .entries
        .iter()
        .filter(|e| e.discovered)
        .count();
    assert!(count >= 7, "die sieben Tagebuch-Einträge sind entdeckt");
    h.press(KeyCode::KeyJ);
    assert!(h.game.journal_open());
    h.press(KeyCode::ArrowUp);
    assert_eq!(h.game.journal_selected(), 0, "oben bleibt sie stehen");
    for _ in 0..3 {
        h.press(KeyCode::ArrowDown);
    }
    assert_eq!(h.game.journal_selected(), 3);
    h.press(KeyCode::ArrowUp);
    assert_eq!(h.game.journal_selected(), 2);
    for _ in 0..count + 5 {
        h.press(KeyCode::ArrowDown);
    }
    assert_eq!(
        h.game.journal_selected(),
        count - 1,
        "unten bleibt sie stehen"
    );
    assert!(!h.drawn().is_empty());
    h.press(KeyCode::KeyJ);
    assert!(!h.game.journal_open());
    h.press(KeyCode::KeyJ);
    assert_eq!(h.game.journal_selected(), 0, "neu geöffnet steht sie oben");
}

/// Spec mark-salbe AC-03, AC-04: Im Inventar heilt Enter auf der Mark-Salbe
/// Amigo ganz und verbraucht eine; ohne Verletzung bleibt sie.
#[test]
fn the_marrow_salve_heals_from_the_inventory() {
    let mut h = loom_with_all_keys();
    h.game.player.record_world_completion("knochenhain", 3);
    h.idle(1);
    assert_eq!(h.game.player.inventory.count("marrow_salve"), 3);
    h.game.player.hp = 40;
    h.press(KeyCode::KeyI);
    let items = threadwalker::ui::inventory_ui::sorted_items(
        &h.game.player.inventory,
        &h.game.item_catalog,
    );
    let at = items
        .iter()
        .position(|(id, _)| id == "marrow_salve")
        .expect("Salbe in der Liste");
    for _ in 0..at {
        h.press(KeyCode::ArrowDown);
    }
    h.press(KeyCode::Enter);
    assert_eq!(h.game.player.hp, h.game.player.max_hp, "ganz geheilt");
    assert_eq!(h.game.player.inventory.count("marrow_salve"), 2);
    let used = h.game.locale.get("salve_used");
    assert!(h.game.toast_texts().contains(&used), "Hinweis bestätigt");
    h.press(KeyCode::Enter);
    assert_eq!(h.game.player.inventory.count("marrow_salve"), 2, "bleibt");
    let not_needed = h.game.locale.get("salve_not_needed");
    assert!(h.game.toast_texts().contains(&not_needed));
    assert!(!h.drawn().is_empty());
}

/// AC-08 (kabinett-sprites): Das Kabinett läuft headless mit Bewegung und
/// Schnitt, zeichnet etwas und führt mit Escape zurück zum Loom.
#[test]
fn kabinett_runs_headless_with_movement_cut_and_escape() {
    let mut h = loom_with_all_keys();
    h.enter_world("kabinett");
    assert_eq!(h.game.state, GameState::InWorld("kabinett".into()));
    h.hold(&[KeyCode::KeyW], 40);
    h.hold(&[KeyCode::KeyD], 120);
    for _ in 0..6 {
        h.press(KeyCode::KeyK);
        h.idle(30);
    }
    h.hold(&[KeyCode::KeyA, KeyCode::KeyS], 60);
    assert!(h.drawn().len() > 50, "das Kabinett zeichnet Felder");
    assert_eq!(h.game.state, GameState::InWorld("kabinett".into()));
    h.press(KeyCode::Escape);
    h.idle(2);
    assert_eq!(h.game.state, GameState::Loom);
}

/// Spec replays AC-07: Zwei Sitzungen mit denselben Tasten haben nach jedem
/// Tick denselben Zustands-Hash, und der Hash bewegt sich mit dem Spiel.
#[test]
fn replay_ac07_two_identical_sessions_hash_the_same_every_tick() {
    fn session() -> Vec<u64> {
        let mut h = loom_with_all_keys();
        let mut hashes = Vec::new();
        let mut run = |h: &mut Harness, pressed: &[KeyCode], held: &[KeyCode], ticks: usize| {
            for i in 0..ticks {
                h.tick(if i == 0 { pressed } else { &[] }, held);
                hashes.push(h.game.state_hash(&h.ctx).expect("das Spiel hasht"));
            }
            for &k in held {
                h.ctx
                    .input
                    .handle_key_event(PhysicalKey::Code(k), ElementState::Released);
            }
            h.ctx.input.begin_frame();
        };
        for world in ["kippfels", "rostgarten", "knochenhain", "archiv"] {
            h.enter_world(world);
            run(&mut h, &[], &[KeyCode::KeyD], 120);
            run(&mut h, &[KeyCode::Space], &[], 40);
            run(&mut h, &[KeyCode::KeyE], &[KeyCode::KeyW], 60);
            run(&mut h, &[], &[KeyCode::KeyQ], 30);
            run(&mut h, &[KeyCode::Escape], &[], 2);
        }
        hashes
    }
    let (a, b) = (session(), session());
    assert_eq!(a.len(), b.len());
    if let Some(tick) = a.iter().zip(&b).position(|(x, y)| x != y) {
        panic!("Sitzungen laufen ab Tick {tick} auseinander");
    }
    let distinct: std::collections::BTreeSet<u64> = a.iter().copied().collect();
    assert!(distinct.len() > a.len() / 4, "der Hash folgt dem Spiel");
}

// ---------------------------------------------------------------------------
// Spec tick-budget
// ---------------------------------------------------------------------------

/// Grenze für den Median eines Update-Ticks (ein Tick hat 16,7 ms).
const TICK_BUDGET: std::time::Duration = std::time::Duration::from_millis(2);
const BUDGET_TICKS: usize = 600;
const BUDGET_RUNS: usize = 3;

/// Median der Dauer von `Game::update` über `BUDGET_TICKS` Ticks in `world`,
/// mit Bewegungs- und Aktionstasten. Gezeichnet wird nicht.
fn median_update_tick(world: &str) -> std::time::Duration {
    let mut h = loom_with_all_keys();
    h.enter_world(world);
    let dirs = [KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS];
    let mut times = Vec::with_capacity(BUDGET_TICKS);
    for i in 0..BUDGET_TICKS {
        let held = dirs[(i / 40) % 4];
        let pressed = match i % 30 {
            0 => Some(KeyCode::Space),
            15 => Some(KeyCode::KeyE),
            _ => None,
        };
        for k in pressed.into_iter().chain([held]) {
            h.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Pressed);
        }
        h.ctx.update_actions();
        let start = std::time::Instant::now();
        h.game.update(&mut h.ctx);
        times.push(start.elapsed());
        for k in pressed.into_iter().chain([held]) {
            h.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Released);
        }
        h.ctx.input.begin_frame();
    }
    assert_eq!(
        h.game.state,
        GameState::InWorld(world.to_string()),
        "gemessen wird die Welt, nicht der Loom"
    );
    times.sort();
    times[times.len() / 2]
}

/// Bester Median aus höchstens `runs` Durchläufen; hört auf, sobald einer
/// unter `budget` liegt.
fn best_median(
    runs: usize,
    budget: std::time::Duration,
    mut measure: impl FnMut() -> std::time::Duration,
) -> std::time::Duration {
    let mut best = measure();
    for _ in 1..runs {
        if best < budget {
            break;
        }
        best = best.min(measure());
    }
    best
}

/// Urteil über eine Messung; die Meldung nennt Welt, Median und Grenze.
fn budget_verdict(
    world: &str,
    median: std::time::Duration,
    budget: std::time::Duration,
) -> Result<(), String> {
    if median < budget {
        Ok(())
    } else {
        Err(format!(
            "{world}: Update-Tick im Median {median:?}, Grenze {budget:?}"
        ))
    }
}

/// Spec tick-budget AC-01: Jede Welt bleibt im Median unter 2 ms je Tick.
#[test]
fn tick_budget_ac01_every_world_updates_within_two_milliseconds() {
    let mut over = Vec::new();
    for world in [
        "meridian",
        "kippfels",
        "rostgarten",
        "kabinett",
        "meer",
        "amboss",
        "sporenwolke",
        "frequenz",
        "knochenhain",
        "parlament",
        "glaszeit",
        "inverse_meridian",
        "archiv",
    ] {
        let median = best_median(BUDGET_RUNS, TICK_BUDGET, || median_update_tick(world));
        println!("tick-budget {world}: {median:?}");
        if let Err(message) = budget_verdict(world, median, TICK_BUDGET) {
            over.push(message);
        }
    }
    assert!(over.is_empty(), "{}", over.join("; "));
}

/// Spec tick-budget AC-02: Ein gestörter Durchlauf kippt die Messung nicht;
/// gewertet wird der beste aus höchstens drei.
#[test]
fn tick_budget_ac02_one_disturbed_run_does_not_fail_the_measurement() {
    use std::time::Duration;
    let ms = Duration::from_millis;
    let mut calls = 0;
    let mut noisy = [ms(9), ms(1), ms(9)].into_iter();
    let best = best_median(3, ms(2), || {
        calls += 1;
        noisy.next().expect("höchstens drei Durchläufe")
    });
    assert_eq!((best, calls), (ms(1), 2), "hört beim ersten guten auf");
    let mut quiet = [ms(1)].into_iter();
    assert_eq!(
        best_median(3, ms(2), || quiet.next().expect("einer")),
        ms(1)
    );
    let mut slow = [ms(9), ms(7), ms(8)].into_iter();
    assert_eq!(best_median(3, ms(2), || slow.next().expect("drei")), ms(7));
}

/// Spec tick-budget AC-03: Die Meldung nennt Welt, Median und Grenze.
#[test]
fn tick_budget_ac03_the_failure_names_world_median_and_budget() {
    use std::time::Duration;
    let message = budget_verdict("rostgarten", Duration::from_millis(7), TICK_BUDGET)
        .expect_err("über der Grenze");
    assert!(message.contains("rostgarten") && message.contains("7ms") && message.contains("2ms"));
    assert!(budget_verdict("rostgarten", Duration::from_micros(40), TICK_BUDGET).is_ok());
}

// --- Spec eingabe-einstellungen ------------------------------------------

/// Öffnet im Titel das Einstellungsmenü und wählt die Zeile `row` an.
fn settings_at(h: &mut Harness, row: &Row) {
    assert_eq!(h.game.state, GameState::TitleScreen);
    h.press(KeyCode::KeyO);
    assert!(h.game.settings_menu.is_open());
    for _ in 0..h.game.settings_menu.rows().len() {
        if h.game.settings_menu.selected_row() == row {
            return;
        }
        h.press(KeyCode::ArrowDown);
    }
    panic!("Zeile {row:?} fehlt im Einstellungsmenü");
}

/// Eine Datei im Temp-Ordner, die es noch nicht gibt.
fn fresh_settings_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "threadwalker-settings-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("ordner").join(settings::SETTINGS_FILE)
}

/// AC-03: Eine Aktion ohne Tastendruck (Gamepad-Knopf) steuert das Spiel.
#[test]
fn eingabe_ac03_an_action_without_a_key_drives_the_game() {
    let mut h = Harness::new();
    h.idle(1);
    h.act(&[act::CONFIRM]);
    assert_eq!(h.game.state, GameState::Loom);
    h.act(&[act::PAUSE]);
    assert_eq!(h.game.state, GameState::Pause);
    h.act(&[act::PAUSE]);
    assert_eq!(h.game.state, GameState::Loom);
}

/// AC-04: `settings` öffnet das Menü in Titel und Pause, `cancel` schließt
/// es und führt zurück, ohne das Spiel zu beenden.
#[test]
fn eingabe_ac04_settings_open_from_title_and_pause_and_cancel_returns() {
    let mut h = Harness::new();
    h.idle(1);
    h.press(KeyCode::KeyO);
    assert!(h.game.settings_menu.is_open());
    h.idle(1);
    assert!(h.ui_texts().contains(&"EINSTELLUNGEN".to_string()));
    let action = h.tick(&[KeyCode::Escape], &[]);
    assert!(
        matches!(action, SceneAction::Continue),
        "Escape schließt nur"
    );
    assert!(!h.game.settings_menu.is_open());
    assert_eq!(h.game.state, GameState::TitleScreen);
    h.idle(1);
    assert!(
        h.ui_texts().is_empty(),
        "das geschlossene Menü zeichnet nichts"
    );

    h.press(KeyCode::Enter);
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Pause);
    h.act(&[act::SETTINGS]);
    assert!(h.game.settings_menu.is_open());
    h.act(&[act::CANCEL]);
    assert!(!h.game.settings_menu.is_open());
    assert_eq!(h.game.state, GameState::Pause, "nicht entpaust");

    // Im Loom und in der Welt öffnet die Aktion nichts.
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Loom);
    h.act(&[act::SETTINGS]);
    assert!(!h.game.settings_menu.is_open());
}

/// AC-05: Die Sprachzeile wechselt die Sprache, das Menü folgt sofort.
#[test]
fn eingabe_ac05_language_row_switches_the_language_at_once() {
    let mut h = Harness::new();
    h.idle(1);
    settings_at(&mut h, &Row::Language);
    h.press(KeyCode::ArrowRight);
    assert_eq!(h.game.locale.current_locale(), "en");
    assert_eq!(h.game.settings.language, "en");
    assert!(h.ui_texts().contains(&"SETTINGS".to_string()));
    assert!(h.ui_texts().contains(&"Language".to_string()));
    h.press(KeyCode::Enter);
    assert_eq!(h.game.locale.current_locale(), "de");
    h.press(KeyCode::ArrowLeft);
    assert_eq!(h.game.locale.current_locale(), "en");
}

/// AC-06: Die Regler ändern die Lautstärke in Schritten von 10, begrenzt
/// auf 0 bis 100, und stellen sie am Ton der Engine ein.
#[test]
fn eingabe_ac06_volume_rows_step_by_ten_and_reach_the_engine() {
    let mut h = Harness::new();
    h.idle(1);
    settings_at(&mut h, &Row::Master);
    assert_eq!(h.game.settings.master, 100);
    h.press(KeyCode::ArrowRight);
    assert_eq!(h.game.settings.master, 100, "oben begrenzt");
    h.press(KeyCode::ArrowLeft);
    h.press(KeyCode::ArrowLeft);
    assert_eq!(h.game.settings.master, 80);
    assert!((h.ctx.audio.master_volume() - 0.8).abs() < 1e-6);
    for _ in 0..12 {
        h.press(KeyCode::ArrowLeft);
    }
    assert_eq!(h.game.settings.master, 0, "unten begrenzt");
    assert!(h.ctx.audio.master_volume().abs() < 1e-6);

    h.press(KeyCode::ArrowDown);
    assert_eq!(h.game.settings_menu.selected_row(), &Row::Music);
    let music = h.game.settings.music;
    h.press(KeyCode::ArrowLeft);
    assert_eq!(h.game.settings.music, music - settings::VOLUME_STEP);
    assert!((h.ctx.audio.bus_volume(Bus::Music) - 0.6).abs() < 1e-6);

    h.press(KeyCode::ArrowDown);
    assert_eq!(h.game.settings_menu.selected_row(), &Row::Sfx);
    h.press(KeyCode::ArrowLeft);
    assert_eq!(h.game.settings.sfx, 90);
    assert!((h.ctx.audio.bus_volume(Bus::Sfx) - 0.9).abs() < 1e-6);
}

/// AC-07: Umbelegen hängt die Aktion an genau die neue Taste; die alte
/// löst nicht mehr aus, die Gamepad-Knöpfe bleiben, Escape bricht ab.
#[test]
fn eingabe_ac07_rebinding_moves_the_action_to_the_new_key() {
    let mut h = Harness::new();
    h.idle(1);
    let pause = Row::Key(act::PAUSE.to_string());
    settings_at(&mut h, &pause);

    // Abbruch ändert nichts und lässt das Menü offen.
    h.press(KeyCode::Enter);
    assert!(h.game.settings_menu.is_capturing());
    h.idle(1);
    assert!(h.ui_texts().iter().any(|t| t.contains("[ESC]")));
    h.press(KeyCode::Escape);
    assert!(!h.game.settings_menu.is_capturing());
    assert!(h.game.settings_menu.is_open());
    assert_eq!(input::keys_of(&h.ctx.bindings, act::PAUSE), vec!["P"]);

    h.press(KeyCode::Enter);
    h.press(KeyCode::KeyU);
    assert!(!h.game.settings_menu.is_capturing());
    assert_eq!(input::keys_of(&h.ctx.bindings, act::PAUSE), vec!["U"]);
    assert_eq!(
        h.ctx.bindings.get_bindings(act::PAUSE).len(),
        2,
        "der Gamepad-Knopf bleibt"
    );
    h.idle(1);
    assert!(h.ui_texts().contains(&"U".to_string()));

    h.press(KeyCode::Escape);
    h.press(KeyCode::Enter);
    assert_eq!(h.game.state, GameState::Loom);
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Loom, "die alte Taste ist frei");
    h.press(KeyCode::KeyU);
    assert_eq!(h.game.state, GameState::Pause, "die neue Taste pausiert");
}

/// AC-08: „Standard wiederherstellen“ bringt die Belegung aus `input.ron`.
#[test]
fn eingabe_ac08_reset_restores_the_bindings_of_input_ron() {
    let mut h = Harness::new();
    h.idle(1);
    settings_at(&mut h, &Row::Key(act::GRIP.to_string()));
    h.press(KeyCode::Enter);
    h.press(KeyCode::KeyG);
    assert_eq!(input::keys_of(&h.ctx.bindings, act::GRIP), vec!["G"]);
    h.press(KeyCode::Escape);
    settings_at(&mut h, &Row::Reset);
    h.press(KeyCode::Enter);
    assert!(h.game.settings.keys.is_empty());
    for action in act::ALL {
        assert_eq!(
            input::keys_of(&h.ctx.bindings, action),
            input::keys_of(&input::default_bindings(), action),
            "{action}"
        );
    }
}

/// „Standard wiederherstellen“ bleibt erreichbar, egal worauf jemand die
/// Menütasten legt: auf die Taste, die das Menü schließt (O), oder auf eine
/// Pfeiltaste.
#[test]
fn eingabe_ac08_reset_stays_reachable_after_an_unlucky_rebinding() {
    for (actions, key) in [
        (vec![act::CONFIRM], KeyCode::KeyO),
        (vec![act::CONFIRM], KeyCode::ArrowUp),
        (vec![act::CONFIRM], KeyCode::ArrowDown),
        (vec![act::UP, act::DOWN], KeyCode::KeyO),
        (vec![act::CONFIRM, act::UP, act::DOWN], KeyCode::KeyO),
    ] {
        let mut h = Harness::new();
        h.idle(1);
        let name = input::keys_of(&input::default_bindings(), act::SETTINGS)[0].clone();
        let name = match key {
            KeyCode::ArrowUp => "Up".to_string(),
            KeyCode::ArrowDown => "Down".to_string(),
            _ => name,
        };
        for action in &actions {
            h.game
                .settings
                .keys
                .insert(action.to_string(), vec![name.clone()]);
        }
        h.game.settings.apply(&mut h.ctx, &mut h.game.locale);

        h.press(KeyCode::KeyO);
        assert!(h.game.settings_menu.is_open());
        // Zur letzten Zeile: mit der Taste, die `up` jetzt trägt.
        let up = if actions.contains(&act::UP) {
            key
        } else {
            KeyCode::ArrowUp
        };
        h.press(up);
        assert_eq!(h.game.settings_menu.selected_row(), &Row::Reset, "{name}");
        let confirm = if actions.contains(&act::CONFIRM) {
            key
        } else {
            KeyCode::Enter
        };
        h.press(confirm);
        assert!(
            h.game.settings.keys.is_empty(),
            "{actions:?} auf {name}: nicht zurückgesetzt"
        );
        h.press(KeyCode::Escape);
        assert!(!h.game.settings_menu.is_open());
    }
}

/// AC-07: Wer die Tastenabfrage mit dem Gamepad geöffnet hat, bricht sie mit
/// der Aktion `cancel` auch ohne Tastatur wieder ab.
#[test]
fn eingabe_ac07_cancel_without_a_key_leaves_the_key_prompt() {
    let mut h = Harness::new();
    h.idle(1);
    settings_at(&mut h, &Row::Key(act::PAUSE.to_string()));
    h.act(&[act::CONFIRM]);
    assert!(h.game.settings_menu.is_capturing());
    h.act(&[act::CANCEL]);
    assert!(!h.game.settings_menu.is_capturing());
    assert!(h.game.settings_menu.is_open());
    assert_eq!(input::keys_of(&h.ctx.bindings, act::PAUSE), vec!["P"]);
}

/// AC-09: Jede Änderung steht sofort in `settings.ron`; ein neu
/// gestartetes Spiel mit derselben Datei hat Sprache, Lautstärken und
/// Belegung wieder. Der Spielstand weiß davon nichts.
#[test]
fn eingabe_ac09_settings_persist_in_their_own_file() {
    let file = fresh_settings_file("ac09");
    {
        let mut h = Harness::with_game(Threadwalker::with_settings_file(&file));
        h.idle(1);
        assert!(!file.exists(), "ohne Änderung wird nichts geschrieben");
        settings_at(&mut h, &Row::Language);
        h.press(KeyCode::ArrowRight);
        assert!(file.exists(), "die erste Änderung legt Ordner und Datei an");
        h.press(KeyCode::ArrowDown);
        h.press(KeyCode::ArrowLeft);
        h.press(KeyCode::Escape);
        settings_at(&mut h, &Row::Key(act::REWIND.to_string()));
        h.press(KeyCode::Enter);
        h.press(KeyCode::KeyZ);
    }
    let stored = Settings::load(&file);
    assert_eq!(stored.language, "en");
    assert_eq!(stored.master, 90);
    assert_eq!(stored.keys.get(act::REWIND), Some(&vec!["Z".to_string()]));

    let h = Harness::with_game(Threadwalker::with_settings_file(&file));
    assert_eq!(h.game.locale.current_locale(), "en");
    assert!((h.ctx.audio.master_volume() - 0.9).abs() < 1e-6);
    assert_eq!(input::keys_of(&h.ctx.bindings, act::REWIND), vec!["Z"]);

    // F10 außerhalb des Menüs merkt sich die Sprache ebenfalls.
    let mut h = h;
    h.idle(1);
    h.press(KeyCode::F10);
    assert_eq!(Settings::load(&file).language, "de");

    let save = serde_json::to_string(
        &threadwalker::systems::persistence::GamePersistence::build_save(
            &h.game.player,
            &h.game.bessi,
            &h.game.rewind,
            &h.game.performance,
            &h.game.achievements,
        ),
    )
    .expect("Spielstand serialisierbar");
    for field in ["language", "master", "sfx", "settings"] {
        assert!(!save.contains(field), "Spielstand kennt {field}");
    }
    let _ = std::fs::remove_dir_all(file.parent().and_then(|p| p.parent()).expect("Temp-Ordner"));
}

/// AC-10: Fehlende, unlesbare oder halb falsche Dateien ergeben die
/// Standardwerte für das Unlesbare, und das Spiel startet.
#[test]
fn eingabe_ac10_missing_or_broken_settings_fall_back_to_defaults() {
    let file = fresh_settings_file("ac10");
    assert_eq!(Settings::load(&file), Settings::default(), "fehlt");

    std::fs::create_dir_all(file.parent().expect("Ordner")).expect("Ordner anlegbar");
    std::fs::write(&file, "das ist kein RON (").expect("schreibbar");
    assert_eq!(Settings::load(&file), Settings::default(), "unlesbar");

    std::fs::write(
        &file,
        r#"(language: "tlh", master: 250, music: 40,
            keys: {"grip": ["G", "Quatsch"], "fliegen": ["F"], "jump": ["Quatsch"], "cancel": ["C"]})"#,
    )
    .expect("schreibbar");
    let loaded = Settings::load(&file);
    assert_eq!(loaded.language, "de", "unbekannte Sprache");
    assert_eq!(loaded.master, 100, "begrenzt");
    assert_eq!(loaded.music, 40, "Lesbares bleibt");
    assert_eq!(loaded.sfx, Settings::default().sfx, "fehlendes Feld");
    assert_eq!(loaded.keys.len(), 1, "nur grip bleibt: {:?}", loaded.keys);
    assert_eq!(loaded.keys.get(act::GRIP), Some(&vec!["G".to_string()]));

    let mut h = Harness::with_game(Threadwalker::with_settings_file(&file));
    h.idle(1);
    h.press(KeyCode::Enter);
    assert_eq!(h.game.state, GameState::Loom);
    assert_eq!(input::keys_of(&h.ctx.bindings, act::GRIP), vec!["G"]);
    assert_eq!(input::keys_of(&h.ctx.bindings, act::CANCEL), vec!["Escape"]);
    let _ = std::fs::remove_dir_all(file.parent().and_then(|p| p.parent()).expect("Temp-Ordner"));
}

// --- Spec ton --------------------------------------------------------------

/// AC-01: Nach dem Start ist jeder Effekt und die Melodie geladen.
#[test]
fn ton_ac01_after_init_every_sound_is_loaded() {
    let h = Harness::new();
    for cue in Cue::ALL {
        assert!(h.ctx.audio.is_loaded(cue.name()), "{}", cue.name());
    }
    assert!(h.ctx.audio.is_loaded(sound::MUSIC));
}

/// AC-03: Wählen, bestätigen, zurück und Pause spielen je genau einen Effekt.
#[test]
fn ton_ac03_the_interface_plays_one_cue_per_step() {
    let mut h = Harness::new();
    h.idle(3);
    let all = |h: &Harness| -> usize { Cue::ALL.iter().map(|c| h.heard(*c)).sum() };
    assert_eq!(all(&h), 0, "ohne Eingabe bleibt es still");

    h.press(KeyCode::Enter);
    assert_eq!((h.heard(Cue::Confirm), all(&h)), (1, 1), "Titel bestätigt");
    h.press(KeyCode::Tab);
    assert_eq!((h.heard(Cue::Move), all(&h)), (1, 2), "Loom: nächste Welt");
    h.press(KeyCode::KeyP);
    assert_eq!((h.heard(Cue::Pause), all(&h)), (1, 3));
    h.press(KeyCode::KeyP);
    assert_eq!((h.heard(Cue::Back), all(&h)), (1, 4), "entpaust");
    h.press(KeyCode::KeyJ);
    assert_eq!((h.heard(Cue::Confirm), all(&h)), (2, 5), "Journal auf");
    h.press(KeyCode::KeyI);
    assert_eq!(
        (h.heard(Cue::Confirm), all(&h)),
        (3, 6),
        "Inventar statt Journal"
    );
    h.press(KeyCode::KeyI);
    assert_eq!((h.heard(Cue::Back), all(&h)), (2, 7), "Inventar zu");
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::TitleScreen);
    assert_eq!((h.heard(Cue::Back), all(&h)), (3, 8), "zurück zum Titel");

    h.press(KeyCode::KeyO);
    assert_eq!(
        (h.heard(Cue::Confirm), all(&h)),
        (4, 9),
        "Einstellungen auf"
    );
    h.press(KeyCode::ArrowDown);
    assert_eq!((h.heard(Cue::Move), all(&h)), (2, 10), "Zeile gewählt");
    h.press(KeyCode::ArrowLeft);
    assert_eq!((h.heard(Cue::Move), all(&h)), (3, 11), "Regler bewegt");
    h.press(KeyCode::ArrowRight);
    h.press(KeyCode::ArrowRight);
    assert_eq!(
        (h.heard(Cue::Move), all(&h)),
        (4, 12),
        "der Regler am Anschlag bleibt stumm"
    );
    h.press(KeyCode::Escape);
    assert_eq!((h.heard(Cue::Back), all(&h)), (4, 13), "Einstellungen zu");
    h.idle(30);
    assert_eq!(all(&h), 13, "nichts klingt nach");
}

/// AC-04: Ein Hinweis und der Beginn des Zurückspulens haben ihren Effekt.
#[test]
fn ton_ac04_notice_and_rewind_have_their_cue() {
    let mut h = loom_with_all_keys();
    h.game.player.record_world_completion("knochenhain", 3);
    h.idle(5);
    h.game.player.hp = 40;
    h.press(KeyCode::KeyI);
    let items = threadwalker::ui::inventory_ui::sorted_items(
        &h.game.player.inventory,
        &h.game.item_catalog,
    );
    let at = items
        .iter()
        .position(|(id, _)| id == "marrow_salve")
        .expect("Salbe in der Liste");
    for _ in 0..at {
        h.press(KeyCode::ArrowDown);
    }
    let notices = h.heard(Cue::Notice);
    h.press(KeyCode::Enter);
    let used = h.game.locale.get("salve_used");
    assert!(h.game.toast_texts().contains(&used));
    assert_eq!(h.heard(Cue::Notice), notices + 1, "der Hinweis klingt");
    h.press(KeyCode::KeyI);

    h.enter_world("kippfels");
    h.hold(&[KeyCode::KeyD], 60);
    assert_eq!(h.heard(Cue::Rewind), 0);
    h.hold(&[KeyCode::KeyQ], 30);
    assert_eq!(h.heard(Cue::Rewind), 1, "einmal beim Beginn, nicht je Tick");
    h.idle(10);
    h.hold(&[KeyCode::KeyQ], 5);
    assert_eq!(h.heard(Cue::Rewind), 2);
}

/// AC-05: Die Aktionen der Welten haben ihren Effekt; eine Taste ohne
/// Wirkung bleibt stumm.
#[test]
fn ton_ac05_world_actions_play_their_cue_and_idle_keys_stay_silent() {
    let mut h = loom_with_all_keys();

    h.enter_world("kippfels");
    h.idle(30);
    assert_eq!(h.heard(Cue::Flip), 0);
    h.press(KeyCode::Space);
    assert_eq!(h.heard(Cue::Flip), 1, "Schwerkraft umgekehrt");
    h.idle(20);
    assert_eq!(h.heard(Cue::Flip), 1, "einmal je Umkehr, nicht je Tick");
    h.press(KeyCode::KeyR);
    assert_eq!(h.heard(Cue::Fall), 1, "zurück zum Wegpunkt");
    h.press(KeyCode::Escape);
    h.idle(2);

    h.enter_world("kabinett");
    h.idle(10);
    h.press(KeyCode::KeyK);
    assert_eq!(h.heard(Cue::Cut), 1, "Schnitt");
    h.press(KeyCode::KeyK);
    assert_eq!(h.heard(Cue::Cut), 1, "in der Abklingzeit stumm");
    h.idle(40);
    h.press(KeyCode::KeyK);
    assert_eq!(h.heard(Cue::Cut), 2);
    h.press(KeyCode::Escape);
    h.idle(2);

    // Amboss: Jeder Druck auf K über viele Takte; es klingt genau so oft,
    // wie Amigo den Hammer hebt, und nicht bei jedem Druck.
    h.enter_world("amboss");
    let mut presses = 0;
    for i in 0..1500 {
        if i % 7 == 0 {
            h.press(KeyCode::KeyK);
            presses += 1;
        } else {
            h.idle(1);
        }
        if h.game.state != GameState::InWorld("amboss".into()) {
            break;
        }
    }
    let strikes = h.heard(Cue::Strike);
    assert!(strikes > 0, "ein Schlag im Fenster klingt");
    assert!(strikes < presses, "{strikes} Schläge bei {presses} Drücken");
}

/// AC-06: Die Melodie läuft im Titel, im Loom und in Meridian als Schleife
/// auf dem Musik-Kanal; in anderen Welten ist sie aus.
#[test]
fn ton_ac06_the_melody_plays_in_title_loom_and_meridian_only() {
    let mut h = Harness::new();
    h.idle(2);
    assert_eq!(h.game.state, GameState::TitleScreen);
    assert!(h.ctx.audio.current_music().is_some(), "Titel");
    assert_eq!(h.ctx.audio.playing_count(sound::MUSIC), 1);
    h.press(KeyCode::KeyO);
    h.press(KeyCode::Escape);
    h.press(KeyCode::Enter);
    h.press(KeyCode::KeyP);
    assert!(h.ctx.audio.current_music().is_some(), "Pause im Loom");
    h.press(KeyCode::KeyP);
    assert_eq!(
        h.ctx.audio.playing_count(sound::MUSIC),
        1,
        "dieselbe Wiedergabe, nicht neu gestartet"
    );

    h.enter_world("meridian");
    h.idle(5);
    assert!(h.ctx.audio.current_music().is_some(), "Meridian");
    h.press(KeyCode::Escape);
    h.idle(2);
    assert_eq!(h.game.state, GameState::Loom);

    for item in ["gravitit_crystal", "living_seed", "shadow_key"] {
        h.game.player.inventory.add(item, 1);
    }
    h.enter_world("kippfels");
    assert!(h.ctx.audio.current_music().is_none(), "Kippfels: aus");
    h.press(KeyCode::KeyP);
    assert!(h.ctx.audio.current_music().is_none(), "Pause in der Welt");
    h.press(KeyCode::KeyP);
    h.press(KeyCode::Escape);
    h.idle(2);
    assert_eq!(h.game.state, GameState::Loom);
    assert!(h.ctx.audio.current_music().is_some(), "zurück im Loom");
}

/// AC-07: Mit und ohne geladene Töne hat das Spiel nach jedem Tick
/// denselben Zustands-Hash.
#[test]
fn ton_ac07_sound_does_not_change_the_state_hash() {
    fn session(with_sound: bool) -> Vec<u64> {
        let mut h = loom_with_all_keys();
        if !with_sound {
            // Ein frischer Ton-Verwalter kennt keinen Ton: Jeder Effekt
            // verpufft.
            h.ctx.audio = AudioManager::new_silent("assets");
        }
        let mut hashes = Vec::new();
        for world in ["kippfels", "kabinett", "amboss"] {
            h.enter_world(world);
            for i in 0..240 {
                let pressed: &[KeyCode] = match i % 20 {
                    0 => &[KeyCode::Space],
                    7 => &[KeyCode::KeyK],
                    13 => &[KeyCode::KeyF],
                    _ => &[],
                };
                h.tick(pressed, &[KeyCode::KeyD]);
                hashes.push(h.game.state_hash(&h.ctx).expect("das Spiel hasht"));
            }
            h.hold(&[], 1);
            h.press(KeyCode::Escape);
            h.idle(2);
            if h.game.state != GameState::Loom {
                h.press(KeyCode::Escape);
                h.idle(2);
            }
            assert_eq!(h.game.state, GameState::Loom);
        }
        if with_sound {
            let heard: usize = Cue::ALL.iter().map(|c| h.heard(*c)).sum();
            assert!(heard > 5, "in dieser Sitzung klingt etwas");
        }
        hashes
    }
    assert_eq!(session(true), session(false));
}
