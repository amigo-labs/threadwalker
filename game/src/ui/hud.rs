use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::worlds::Genre;

/// Zeichnet das In-World HUD (HP, Gold). Weltname und Genre zeichnet
/// `ActiveWorld::draw` über `draw_world_label` aus der Weltliste.
pub fn draw_hud(ctx: &mut DrawContext, player: &PlayerData) {
    // --- HP-Balken oben links ---
    let hp_bg = Rect::new(8.0, 6.0, 80.0, 8.0);
    ctx.draw_rect(hp_bg, Color::new(0.15, 0.05, 0.05, 0.8));

    let hp_frac = (player.hp as f32 / player.max_hp.max(1) as f32).clamp(0.0, 1.0);
    let hp_color = if hp_frac > 0.5 {
        Color::new(0.3, 0.8, 0.3, 1.0)
    } else if hp_frac > 0.25 {
        Color::new(0.9, 0.7, 0.2, 1.0)
    } else {
        Color::new(0.9, 0.2, 0.2, 1.0)
    };
    ctx.draw_rect(Rect::new(8.0, 6.0, 80.0 * hp_frac, 8.0), hp_color);

    // HP Text
    ctx.draw_text(
        &format!("{}/{}", player.hp, player.max_hp),
        10.0,
        6.0,
        Color::WHITE,
    );

    // --- Gold oben links unter HP ---
    ctx.draw_text(
        &format!("{}G", player.gold),
        10.0,
        18.0,
        Color::new(1.0, 0.85, 0.3, 1.0),
    );
}

/// Weltname und Genre oben rechts.
pub fn draw_world_label(
    ctx: &mut DrawContext,
    world_name: &str,
    genre: &Genre,
    locale: &GameLocale,
) {
    ctx.draw_text(world_name, 380.0, 6.0, Color::new(0.7, 0.7, 0.7, 0.8));
    ctx.draw_text(
        &locale.get(genre.locale_key()),
        380.0,
        18.0,
        Color::new(0.5, 0.5, 0.5, 0.6),
    );
}
