use amigo_engine::prelude::*;

use crate::loom::world_node::WorldNode;
use crate::systems::localization::GameLocale;

/// Zeichnet das Info-Panel für den ausgewählten Knoten.
pub fn draw_world_info_panel(ctx: &mut DrawContext, node: &WorldNode, locale: &GameLocale) {
    // Panel-Hintergrund
    ctx.draw_rect(
        Rect::new(4.0, 220.0, 472.0, 46.0),
        Color::new(0.05, 0.05, 0.12, 0.9),
    );

    // Welt-Name und Genre
    ctx.draw_text(&node.name, 10.0, 224.0, Color::WHITE);
    ctx.draw_text(
        &format!("Genre: {}", node.genre),
        300.0,
        224.0,
        Color::WHITE,
    );

    // Subtitle
    ctx.draw_text(
        &format!("\"{}\"", node.subtitle),
        10.0,
        236.0,
        Color::new(0.7, 0.7, 0.7, 1.0),
    );

    // Sterne
    if let Some(stars) = node.star_rating {
        let star_text: String = (0..3).map(|i| if i < stars { '★' } else { '☆' }).collect();
        ctx.draw_text(&star_text, 420.0, 224.0, Color::new(1.0, 0.9, 0.3, 1.0));
    }

    // Controls
    ctx.draw_text(
        &format!(
            "[ENTER] {}  [J/I] Journal/{}",
            locale.get("loom_enter"),
            locale.get("inventory_title")
        ),
        10.0,
        254.0,
        Color::new(0.5, 0.5, 0.5, 1.0),
    );
}
