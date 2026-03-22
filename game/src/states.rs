use amigo_engine::prelude::*;

use crate::loom::LoomState;
use crate::player::PlayerData;

/// Alle Top-Level Zustände des Spiels.
#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    Loading,
    TitleScreen,
    Loom,
    WorldTransition(String),
    InWorld(String),
    Pause,
    Cutscene(String),
    Dialogue(String),
}

/// Root Game struct – implementiert das Engine Game trait.
pub struct Threadwalker {
    pub state: GameState,
    pub player: PlayerData,
    pub loom: LoomState,
}

impl Threadwalker {
    pub fn new() -> Self {
        Self {
            state: GameState::Loading,
            player: PlayerData::default(),
            loom: LoomState::new(),
        }
    }
}

impl Game for Threadwalker {
    fn init(&mut self, _ctx: &mut GameContext) {
        self.state = GameState::TitleScreen;
    }

    fn update(&mut self, ctx: &mut GameContext) -> SceneAction {
        match &self.state {
            GameState::Loading => {}
            GameState::TitleScreen => {
                if ctx.input.pressed(KeyCode::Enter) {
                    self.state = GameState::Loom;
                }
            }
            GameState::Loom => {
                self.loom.update(ctx, &mut self.player);
            }
            GameState::InWorld(world_id) => {
                let _world_id = world_id.clone();
            }
            _ => {}
        }
        SceneAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext) {
        match &self.state {
            GameState::TitleScreen => {
                ctx.draw_text("THREADWALKER", 160.0, 120.0, Color::WHITE);
                ctx.draw_text("Press ENTER to start", 140.0, 160.0, Color::WHITE);
            }
            GameState::Loom => {
                self.loom.draw(ctx, &self.player);
            }
            GameState::InWorld(_world_id) => {}
            _ => {}
        }
    }
}
