use amigo_engine::prelude::*;

use crate::player::journal::Journal;
use crate::systems::localization::GameLocale;

/// Sichtbare Titelzeilen der Liste.
pub const LIST_ROWS: usize = 6;
/// Zeichen je Textzeile (Panel 340 Pixel, Schrift etwa 6 Pixel je Zeichen).
pub const TEXT_COLS: usize = 54;
/// Textzeilen unter der Liste.
pub const TEXT_ROWS: usize = 8;

/// Erste sichtbare Zeile, damit die Auswahl in der Liste bleibt.
pub fn first_visible(count: usize, selected: usize, rows: usize) -> usize {
    if count <= rows {
        0
    } else {
        selected.saturating_sub(rows - 1).min(count - rows)
    }
}

/// Bricht `text` in Zeilen von höchstens `cols` Zeichen um.
pub fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > cols {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(word);
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// Zeichnet das Journal-Overlay: oben die entdeckten Titel (Auswahl mit
/// ↑/↓), darunter der umbrochene Text des gewählten Eintrags.
pub fn draw_journal(
    ctx: &mut DrawContext,
    journal: &Journal,
    selected: usize,
    locale: &GameLocale,
) {
    // Panel-Hintergrund
    ctx.draw_rect(
        Rect::new(60.0, 30.0, 360.0, 210.0),
        Color::new(0.06, 0.05, 0.03, 0.95),
    );
    ctx.draw_rect(
        Rect::new(60.0, 30.0, 360.0, 1.0),
        Color::new(0.5, 0.4, 0.3, 0.8),
    );

    ctx.draw_text(
        &locale.get("journal_title"),
        70.0,
        36.0,
        Color::new(0.9, 0.8, 0.6, 1.0),
    );
    ctx.draw_text(
        &locale.get("overlay_close_hint"),
        330.0,
        36.0,
        Color::new(0.5, 0.5, 0.5, 0.7),
    );

    let discovered: Vec<_> = journal.entries.iter().filter(|e| e.discovered).collect();

    if discovered.is_empty() {
        ctx.draw_text(
            &locale.get("journal_empty"),
            140.0,
            130.0,
            Color::new(0.5, 0.5, 0.5, 0.6),
        );
        return;
    }

    let selected = selected.min(discovered.len() - 1);
    let first = first_visible(discovered.len(), selected, LIST_ROWS);
    for (row, (i, entry)) in discovered
        .iter()
        .enumerate()
        .skip(first)
        .take(LIST_ROWS)
        .enumerate()
    {
        let y = 52.0 + row as f32 * 11.0;
        let (mark, color) = if i == selected {
            ("> ", Color::new(1.0, 0.9, 0.6, 1.0))
        } else {
            ("  ", Color::new(0.7, 0.66, 0.55, 0.9))
        };
        ctx.draw_text(&format!("{mark}{}", entry.title), 70.0, y, color);
    }
    ctx.draw_rect(
        Rect::new(70.0, 52.0 + LIST_ROWS as f32 * 11.0 + 2.0, 340.0, 1.0),
        Color::new(0.5, 0.4, 0.3, 0.5),
    );
    let text_top = 52.0 + LIST_ROWS as f32 * 11.0 + 8.0;
    for (row, line) in wrap(&discovered[selected].text, TEXT_COLS)
        .iter()
        .take(TEXT_ROWS)
        .enumerate()
    {
        ctx.draw_text(
            line,
            76.0,
            text_top + row as f32 * 11.0,
            Color::new(0.75, 0.72, 0.62, 0.95),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::journal::Journal;

    #[test]
    fn the_list_scrolls_with_the_selection() {
        assert_eq!(first_visible(4, 3, LIST_ROWS), 0);
        assert_eq!(first_visible(12, 0, LIST_ROWS), 0);
        assert_eq!(first_visible(12, 5, LIST_ROWS), 0);
        assert_eq!(first_visible(12, 6, LIST_ROWS), 1);
        assert_eq!(first_visible(12, 11, LIST_ROWS), 6);
    }

    #[test]
    fn every_entry_fits_the_panel() {
        for e in Journal::with_default_entries().entries {
            let rows = wrap(&e.text, TEXT_COLS);
            assert!(
                rows.len() <= TEXT_ROWS,
                "{} hat {} Zeilen",
                e.id,
                rows.len()
            );
            assert!(
                rows.iter().all(|r| r.chars().count() <= TEXT_COLS),
                "{}",
                e.id
            );
            assert!(e.title.chars().count() + 2 <= TEXT_COLS, "{}", e.id);
        }
    }
}
