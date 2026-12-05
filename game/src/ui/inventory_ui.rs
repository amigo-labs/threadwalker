use amigo_engine::prelude::*;

use crate::ui::journal_ui::{first_visible, wrap};

use crate::cross_world::items::ItemCatalog;
use crate::player::inventory::Inventory;
use crate::systems::localization::GameLocale;

/// Deterministisch sortierte Item-Liste (nach Anzeigename) für Anzeige und
/// Auswahl-Navigation.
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

/// Sichtbare Namen der Liste.
pub const LIST_ROWS: usize = 7;
/// Zeichen je Beschreibungszeile (Panel 320 Pixel, etwa 6 Pixel je Zeichen).
pub const TEXT_COLS: usize = 48;
/// Beschreibungszeilen unter der Liste.
pub const TEXT_ROWS: usize = 5;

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
        Color::new(0.05, 0.05, 0.1, 1.0),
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

    // Oben die Namen (die Liste rollt mit der Auswahl), darunter die
    // umbrochene Beschreibung des gewählten Gegenstands.
    let selected = selected.min(items.len() - 1);
    let first = first_visible(items.len(), selected, LIST_ROWS);
    for (row, (i, (item_id, count))) in items
        .iter()
        .enumerate()
        .skip(first)
        .take(LIST_ROWS)
        .enumerate()
    {
        let name = catalog.name(item_id);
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
        ctx.draw_text(
            &format!("{}{}", prefix, text),
            90.0,
            62.0 + row as f32 * 11.0,
            color,
        );
    }
    let line_y = 62.0 + LIST_ROWS as f32 * 11.0 + 2.0;
    ctx.draw_rect(
        Rect::new(90.0, line_y, 300.0, 1.0),
        Color::new(0.4, 0.5, 0.7, 0.5),
    );
    if let Some(item) = catalog.get(&items[selected].0) {
        for (row, line) in wrap(&item.description, TEXT_COLS)
            .iter()
            .take(TEXT_ROWS)
            .enumerate()
        {
            ctx.draw_text(
                line,
                96.0,
                line_y + 6.0 + row as f32 * 11.0,
                Color::new(0.65, 0.65, 0.7, 0.9),
            );
        }
    }

    // Verwenden-Hinweis (Heiltrank, Mark-Salbe)
    let hint = match items.get(selected).map(|(id, _)| id.as_str()) {
        Some("health_potion") => Some(locale.get("inventory_use_hint")),
        Some("marrow_salve") => Some(locale.get("salve_use_hint")),
        _ => None,
    };
    if let Some(hint) = hint {
        ctx.draw_text(&hint, 90.0, 218.0, Color::new(0.5, 0.8, 0.5, 0.9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_fits_the_panel() {
        let catalog = ItemCatalog::load_embedded();
        let ids = [
            "health_potion",
            "gravitit_crystal",
            "living_seed",
            "shadow_key",
            "deep_coral",
            "iron_bloom",
            "spore_echo",
            "rhythm_shard",
            "bone_marrow",
            "marrow_salve",
            "voting_seal",
            "glass_memory",
            "inverse_thread",
        ];
        for id in ids {
            let item = catalog.get(id).expect("Gegenstand im Katalog");
            let rows = wrap(&item.description, TEXT_COLS);
            assert!(rows.len() <= TEXT_ROWS, "{id}: {} Zeilen", rows.len());
            assert!(rows.iter().all(|r| r.chars().count() <= TEXT_COLS), "{id}");
            // "> " + Name + " x99"
            assert!(item.name.chars().count() + 6 <= TEXT_COLS + 2, "{id}");
        }
    }
}
