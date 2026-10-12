use amigo_engine::prelude::*;

use crate::player::journal::Journal;
use crate::systems::content_keys;
use crate::systems::localization::GameLocale;

/// Zeichnet das Journal-Overlay.
pub fn draw_journal(ctx: &mut DrawContext, journal: &Journal, locale: &GameLocale) {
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

    let mut y = 54.0;
    for entry in &discovered {
        let title = locale.content(&content_keys::journal_title(&entry.id), &entry.title);
        let text = locale.content(&content_keys::journal_text(&entry.id), &entry.text);
        ctx.draw_text(&title, 76.0, y, Color::new(0.9, 0.85, 0.7, 1.0));
        ctx.draw_text(&text, 76.0, y + 11.0, Color::new(0.6, 0.6, 0.5, 0.8));
        y += 28.0;
        if y > 230.0 {
            break;
        }
    }
}
