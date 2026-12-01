use amigo_engine::prelude::*;

/// Zeichnet Hintergrund-Partikel (Nebel-Effekt).
pub fn draw_background_particles(ctx: &mut DrawContext, _time: f32) {
    ctx.draw_rect(crate::view_rect(), Color::new(0.02, 0.02, 0.08, 1.0));
}
