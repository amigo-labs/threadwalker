use amigo_engine::prelude::*;

use crate::cross_world::items::ItemCatalog;
use crate::player::inventory::Inventory;

/// Zeichnet das Inventar-Overlay.
pub fn draw_inventory(ctx: &mut DrawContext, inventory: &Inventory, catalog: &ItemCatalog) {
    // Panel-Hintergrund
    ctx.draw_rect(
        Rect::new(80.0, 40.0, 320.0, 190.0),
        Color::new(0.05, 0.05, 0.1, 0.95),
    );
    ctx.draw_rect(
        Rect::new(80.0, 40.0, 320.0, 1.0),
        Color::new(0.4, 0.5, 0.7, 0.8),
    );

    ctx.draw_text("Inventar", 90.0, 46.0, Color::WHITE);

    let mut y = 64.0;
    for (item_id, count) in &inventory.items {
        if *count == 0 {
            continue;
        }
        let name = catalog.name(item_id);
        let text = if *count > 1 {
            format!("{} x{}", name, count)
        } else {
            name.to_string()
        };
        ctx.draw_text(&text, 96.0, y, Color::new(0.8, 0.8, 0.8, 1.0));

        // Beschreibung
        if let Some(item) = catalog.get(item_id) {
            ctx.draw_text(
                &item.description,
                96.0,
                y + 10.0,
                Color::new(0.5, 0.5, 0.5, 0.8),
            );
        }

        y += 24.0;
        if y > 220.0 {
            break;
        }
    }

    if inventory.items.is_empty() || inventory.items.values().all(|&c| c == 0) {
        ctx.draw_text(
            "Leer",
            220.0,
            130.0,
            Color::new(0.4, 0.4, 0.4, 0.6),
        );
    }
}
