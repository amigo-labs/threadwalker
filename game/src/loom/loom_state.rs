use amigo_engine::prelude::*;

use crate::loom::world_node::WorldNode;
use crate::player::PlayerData;

/// Zustand der Worldmap ("Das Loom").
pub struct LoomState {
    pub selected_node: usize,
    pub nodes: Vec<WorldNode>,
    pub camera_x: f32,
    pub camera_y: f32,
}

impl LoomState {
    pub fn new() -> Self {
        Self {
            selected_node: 0,
            nodes: Vec::new(),
            camera_x: 240.0,
            camera_y: 135.0,
        }
    }

    pub fn update(&mut self, ctx: &mut GameContext, _player: &mut PlayerData) {
        if ctx.input.pressed(KeyCode::ArrowUp) && self.selected_node > 0 {
            self.selected_node -= 1;
        }
        if ctx.input.pressed(KeyCode::ArrowDown) && self.selected_node + 1 < self.nodes.len() {
            self.selected_node += 1;
        }
    }

    pub fn draw(&self, ctx: &mut DrawContext, _player: &PlayerData) {
        // Hintergrund: Tiefes Dunkelblau
        ctx.draw_rect(Rect::new(0.0, 0.0, 480.0, 270.0), Color::new(0.02, 0.02, 0.08, 1.0));

        // Knoten zeichnen
        for (i, node) in self.nodes.iter().enumerate() {
            let color = if i == self.selected_node {
                Color::WHITE
            } else if node.locked {
                Color::new(0.3, 0.3, 0.3, 0.5)
            } else {
                node.color
            };
            ctx.draw_rect(Rect::new(node.x - 8.0, node.y - 8.0, 16.0, 16.0), color);
        }

        // Info-Panel unten
        if let Some(node) = self.nodes.get(self.selected_node) {
            ctx.draw_text(&node.name, 10.0, 240.0, Color::WHITE);
            ctx.draw_text(&node.subtitle, 10.0, 252.0, Color::new(0.7, 0.7, 0.7, 1.0));
        }
    }
}
