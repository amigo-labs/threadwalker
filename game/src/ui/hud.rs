use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::worlds::Genre;

/// Zeichnet das In-World HUD.
pub fn draw_hud(
    ctx: &mut DrawContext,
    player: &PlayerData,
    world_id: &str,
    genre: &Genre,
    locale: &GameLocale,
) {
    // Das HUD sitzt in den echten Bildecken (Sichtbereich), nicht im
    // mittigen Entwurfsbereich.
    let left = crate::VIEW_LEFT + 8.0;
    let top = crate::VIEW_TOP + 6.0;
    // Breit genug für das längste Genre („Farming/Handwerk“, 16 Zeichen).
    let right = crate::VIEW_RIGHT - 112.0;

    // --- HP-Balken oben links ---
    let hp_bg = Rect::new(left, top, 80.0, 8.0);
    ctx.draw_rect(hp_bg, Color::new(0.15, 0.05, 0.05, 0.8));

    let hp_frac = (player.hp as f32 / player.max_hp.max(1) as f32).clamp(0.0, 1.0);
    let hp_color = if hp_frac > 0.5 {
        Color::new(0.3, 0.8, 0.3, 1.0)
    } else if hp_frac > 0.25 {
        Color::new(0.9, 0.7, 0.2, 1.0)
    } else {
        Color::new(0.9, 0.2, 0.2, 1.0)
    };
    ctx.draw_rect(Rect::new(left, top, 80.0 * hp_frac, 8.0), hp_color);

    // HP Text
    ctx.draw_text(
        &format!("{}/{}", player.hp, player.max_hp),
        left + 2.0,
        top,
        Color::WHITE,
    );

    // --- Gold oben links unter HP ---
    ctx.draw_text(
        &format!("{}G", player.gold),
        left + 2.0,
        top + 12.0,
        Color::new(1.0, 0.85, 0.3, 1.0),
    );

    // --- Welt-Name oben rechts ---
    ctx.draw_text(
        &crate::worlds::world_name(locale, world_id),
        right,
        top,
        Color::new(0.7, 0.7, 0.7, 0.8),
    );

    // --- Genre-Label ---
    ctx.draw_text(
        &locale.get(genre.locale_key()),
        right,
        top + 12.0,
        Color::new(0.5, 0.5, 0.5, 0.6),
    );
}
