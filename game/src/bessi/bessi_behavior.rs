use amigo_engine::prelude::*;

use crate::bessi::bessi::{BessiForm, BessiState};

/// Bessi schwebt neben dem Cursor auf dem Loom, pulsiert, reagiert auf Hover.
pub fn update_bessi_idle(bessi: &mut BessiState, dt: f32) {
    bessi.pulse_timer += dt;
    if bessi.pulse_timer > std::f32::consts::TAU {
        bessi.pulse_timer -= std::f32::consts::TAU;
    }
}

pub fn draw_bessi(ctx: &mut DrawContext, bessi: &BessiState, x: f32, y: f32) {
    let alpha = 0.6 + 0.4 * bessi.pulse_timer.sin();
    let size = match bessi.form {
        BessiForm::Spark => 4.0,
        BessiForm::Flame => 6.0,
        BessiForm::Wisp => 8.0,
        BessiForm::Nova => 10.0,
    };
    ctx.draw_rect(
        Rect::new(x - size / 2.0, y - size / 2.0, size, size),
        Color::new(0.9, 0.7, 1.0, alpha),
    );
}
