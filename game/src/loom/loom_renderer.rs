use amigo_engine::prelude::*;

/// Zeichnet Hintergrund-Partikel (Nebel-Effekt).
pub fn draw_background_particles(ctx: &mut DrawContext, _time: f32) {
    ctx.draw_rect(
        Rect::new(0.0, 0.0, 480.0, 270.0),
        Color::new(0.02, 0.02, 0.08, 1.0),
    );
}
