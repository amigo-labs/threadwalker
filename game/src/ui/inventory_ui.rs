use amigo_engine::prelude::*;

use crate::cross_world::items::ItemCatalog;
use crate::player::inventory::Inventory;
use crate::systems::content_keys;
use crate::systems::localization::GameLocale;

/// Deterministisch sortierte Item-Liste (nach deutschem Namen, unabhängig
/// von der Sprache) für Anzeige und Auswahl-Navigation – `states.rs` und
/// die Anzeige müssen dieselbe Reihenfolge sehen.
pub fn sorted_items(inventory: &Inventory, catalog: &ItemCatalog) -> Vec<(String, u32)> {
    let mut items: Vec<(String, u32)> = inventory
        .items
        .iter()
        .filter(|(_, count)| **count > 0)
        .map(|(id, count)| (id.clone(), *count))
        .collect();
    items.sort_by(|a, b| catalog.name(&a.0).cmp(catalog.name(&b.0)));
    items
}

/// Zeichnet das Inventar-Overlay mit Auswahl-Cursor.
pub fn draw_inventory(
    ctx: &mut DrawContext,
    inventory: &Inventory,
    catalog: &ItemCatalog,
    selected: usize,
    locale: &GameLocale,
) {
    // Panel-Hintergrund
    ctx.draw_rect(
        Rect::new(80.0, 40.0, 320.0, 190.0),
        Color::new(0.05, 0.05, 0.1, 0.95),
    );
    ctx.draw_rect(
        Rect::new(80.0, 40.0, 320.0, 1.0),
        Color::new(0.4, 0.5, 0.7, 0.8),
    );

    ctx.draw_text(&locale.get("inventory_title"), 90.0, 46.0, Color::WHITE);
    ctx.draw_text(
        &locale.get("overlay_close_hint"),
        330.0,
        46.0,
        Color::new(0.5, 0.5, 0.5, 0.7),
    );

    let items = sorted_items(inventory, catalog);

    if items.is_empty() {
        ctx.draw_text(
            &locale.get("inventory_empty"),
            220.0,
            130.0,
            Color::new(0.4, 0.4, 0.4, 0.6),
        );
        return;
    }

    let selected = selected.min(items.len() - 1);
    let mut y = 64.0;
    for (i, (item_id, count)) in items.iter().enumerate() {
        let name = locale.content(&content_keys::item_name(item_id), catalog.name(item_id));
        let text = if *count > 1 {
            format!("{} x{}", name, count)
        } else {
            name.to_string()
        };
        let is_selected = i == selected;
        let color = if is_selected {
            Color::new(1.0, 0.9, 0.4, 1.0)
        } else {
            Color::new(0.8, 0.8, 0.8, 1.0)
        };
        let prefix = if is_selected { "> " } else { "  " };
        ctx.draw_text(&format!("{}{}", prefix, text), 90.0, y, color);

        // Beschreibung
        if let Some(item) = catalog.get(item_id) {
            ctx.draw_text(
                &locale.content(&content_keys::item_description(item_id), &item.description),
                96.0,
                y + 10.0,
                Color::new(0.5, 0.5, 0.5, 0.8),
            );
        }

        y += 24.0;
        if y > 210.0 {
            break;
        }
    }

    // Verwenden-Hinweis (aktuell nur Heiltrank)
    if items
        .get(selected)
        .map(|(id, _)| id == "health_potion")
        .unwrap_or(false)
    {
        ctx.draw_text(
            &locale.get("inventory_use_hint"),
            90.0,
            218.0,
            Color::new(0.5, 0.8, 0.5, 0.9),
        );
    }
}
