use amigo_engine::prelude::*;

use crate::loom::world_node::WorldNode;

/// Zeichnet Fäden (leuchtende Linien) zwischen verbundenen Knoten.
pub fn draw_threads(ctx: &mut DrawContext, nodes: &[WorldNode]) {
    for node in nodes {
        for &conn_idx in &node.connections {
            if let Some(target) = nodes.get(conn_idx) {
                let color = if node.locked || target.locked {
                    Color::new(0.2, 0.2, 0.2, 0.3)
                } else {
                    Color::new(0.4, 0.5, 0.8, 0.6)
                };
                ctx.draw_rect(Rect::new(node.x, node.y, target.x - node.x, 1.0), color);
            }
        }
    }
}

/// Zeichnet Hintergrund-Partikel (Nebel-Effekt).
pub fn draw_background_particles(ctx: &mut DrawContext, _time: f32) {
    ctx.draw_rect(Rect::new(0.0, 0.0, 480.0, 270.0), Color::new(0.02, 0.02, 0.08, 1.0));
}
