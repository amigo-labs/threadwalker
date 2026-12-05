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
        Color::new(0.06, 0.05, 0.03, 1.0),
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

    let lines = journal_lines(journal, selected);
    if lines.is_empty() {
        ctx.draw_text(
            &locale.get("journal_empty"),
            140.0,
            130.0,
            Color::new(0.5, 0.5, 0.5, 0.6),
        );
        return;
    }
    for line in &lines {
        let color = match line.kind {
            LineKind::Selected => Color::new(1.0, 0.9, 0.6, 1.0),
            LineKind::Title => Color::new(0.7, 0.66, 0.55, 0.9),
            LineKind::Text => Color::new(0.75, 0.72, 0.62, 0.95),
        };
        ctx.draw_text(&line.text, line.x, line.y, color);
    }
    ctx.draw_rect(
        Rect::new(70.0, SEPARATOR_Y, 340.0, 1.0),
        Color::new(0.5, 0.4, 0.3, 0.5),
    );
}

/// Art einer Zeile im Journal-Overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Titel in der Liste.
    Title,
    /// Der gewählte Titel.
    Selected,
    /// Umbrochener Text des gewählten Eintrags.
    Text,
}

/// Eine Textzeile des Journal-Overlays mit Position.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub kind: LineKind,
}

const LIST_TOP: f32 = 52.0;
const ROW_H: f32 = 11.0;
const SEPARATOR_Y: f32 = LIST_TOP + LIST_ROWS as f32 * ROW_H + 2.0;

/// Die Zeilen des Overlays: oben die sichtbaren Titel (die Auswahl mit
/// „> “), darunter der umbrochene Text des gewählten Eintrags. Leer, wenn
/// noch nichts entdeckt ist.
pub fn journal_lines(journal: &Journal, selected: usize) -> Vec<Line> {
    let discovered: Vec<_> = journal.entries.iter().filter(|e| e.discovered).collect();
    if discovered.is_empty() {
        return Vec::new();
    }
    let selected = selected.min(discovered.len() - 1);
    let first = first_visible(discovered.len(), selected, LIST_ROWS);
    let mut lines = Vec::new();
    for (row, (i, entry)) in discovered
        .iter()
        .enumerate()
        .skip(first)
        .take(LIST_ROWS)
        .enumerate()
    {
        let (mark, kind) = if i == selected {
            ("> ", LineKind::Selected)
        } else {
            ("  ", LineKind::Title)
        };
        lines.push(Line {
            text: format!("{mark}{}", entry.title),
            x: 70.0,
            y: LIST_TOP + row as f32 * ROW_H,
            kind,
        });
    }
    let text_top = SEPARATOR_Y + 6.0;
    for (row, text) in wrap(&discovered[selected].text, TEXT_COLS)
        .into_iter()
        .take(TEXT_ROWS)
        .enumerate()
    {
        lines.push(Line {
            text,
            x: 76.0,
            y: text_top + row as f32 * ROW_H,
            kind: LineKind::Text,
        });
    }
    lines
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

    #[test]
    fn the_overlay_lists_titles_and_shows_the_selected_text_inside_the_panel() {
        let mut journal = Journal::with_default_entries();
        assert!(journal_lines(&journal, 0).is_empty(), "leer ohne Einträge");
        for e in &mut journal.entries {
            e.discovered = true;
        }
        let found: Vec<_> = journal.entries.iter().collect();
        assert!(found.len() > LIST_ROWS, "genug Einträge zum Rollen");
        for selected in [0, 3, found.len() - 1] {
            let lines = journal_lines(&journal, selected);
            let titles: Vec<_> = lines.iter().filter(|l| l.kind != LineKind::Text).collect();
            let first = first_visible(found.len(), selected, LIST_ROWS);
            assert_eq!(titles.len(), LIST_ROWS);
            for (k, l) in titles.iter().enumerate() {
                assert!(l.text.ends_with(&found[first + k].title));
            }
            let chosen: Vec<_> = titles
                .iter()
                .filter(|l| l.kind == LineKind::Selected)
                .collect();
            assert_eq!(chosen.len(), 1);
            assert_eq!(chosen[0].text, format!("> {}", found[selected].title));
            let text: Vec<_> = lines
                .iter()
                .filter(|l| l.kind == LineKind::Text)
                .map(|l| l.text.clone())
                .collect();
            assert_eq!(text, wrap(&found[selected].text, TEXT_COLS));
            let last_title = titles.iter().map(|l| l.y).fold(0.0, f32::max);
            for l in &lines {
                if l.kind == LineKind::Text {
                    assert!(
                        l.y > SEPARATOR_Y && SEPARATOR_Y > last_title,
                        "Text unter der Liste"
                    );
                }
                // Panel 60..420 × 30..240, Schrift etwa 6 × 8 Pixel.
                assert!(l.x >= 60.0 && l.x + l.text.chars().count() as f32 * 6.0 <= 420.0);
                assert!(l.y >= 30.0 && l.y + 8.0 <= 240.0, "{} bei {}", l.text, l.y);
            }
        }
        // Eine zu große Auswahl zeigt den letzten Eintrag.
        assert_eq!(
            journal_lines(&journal, 999),
            journal_lines(&journal, found.len() - 1)
        );
    }
}
