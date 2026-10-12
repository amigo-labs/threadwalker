//! Headless-Smoke-Test: treibt `Threadwalker` ohne Fenster durch Update und
//! Draw. Ersetzt keinen Playtest, fängt aber Panics, falsche Zustands-
//! übergänge und Brüche durch Engine-Upgrades in den Kernpfaden ab.

use amigo_engine::amigo_core::RenderVec2;
use amigo_engine::amigo_render::texture::TextureId;
use amigo_engine::prelude::*;
use winit::event::ElementState;
use winit::keyboard::PhysicalKey;

use threadwalker::states::{GameState, Threadwalker};

struct Harness {
    game: Threadwalker,
    ctx: GameContext,
}

impl Harness {
    fn new() -> Self {
        let mut ctx = GameContext::new(480.0, 270.0, "assets");
        let mut game = Threadwalker::new();
        game.init(&mut ctx);
        Self { game, ctx }
    }

    /// Ein Tick wie im Engine-Loop: Tasten rein, `update`, `draw`, danach die
    /// Ein-Tick-Ereignisse löschen (entspricht `end_tick_input`).
    fn tick(&mut self, pressed: &[KeyCode], held: &[KeyCode]) -> SceneAction {
        for &k in pressed.iter().chain(held) {
            self.ctx
                .input
                .handle_key_event(PhysicalKey::Code(k), ElementState::Pressed);
        }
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
        let mut sprites = Vec::new();
        let mut draw = DrawContext::new(
            &mut sprites,
            &self.ctx,
            RenderVec2::ZERO,
            480.0,
            270.0,
            1.0,
            TextureId(0),
        );
        self.game.draw(&mut draw);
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
    // Overlays in EN zeichnen (Journal hat durch Kippfels nichts Neues, das
    // Inventar enthält nichts – beide Leer-Zustände und Rahmen).
    h.press(KeyCode::KeyJ);
    h.idle(2);
    h.press(KeyCode::Escape);
    h.press(KeyCode::KeyI);
    h.idle(2);
    h.press(KeyCode::Escape);
    h.enter_world("meridian");
    h.idle(30);
    // Sprachwechsel in der Pause bei aktiver Welt: Welt wird neu lokalisiert.
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::Pause);
    h.press(KeyCode::F10);
    assert_eq!(h.game.locale.current_locale(), "de");
    h.press(KeyCode::F10);
    assert_eq!(h.game.locale.current_locale(), "en");
    h.press(KeyCode::KeyP);
    assert_eq!(h.game.state, GameState::InWorld("meridian".to_string()));
    h.idle(10);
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
