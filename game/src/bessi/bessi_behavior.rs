use amigo_engine::prelude::*;

use crate::bessi::bessi::{BessiForm, BessiState};
use crate::player::PlayerData;
use crate::story::acts::Act;

/// Bessi schwebt neben dem Cursor auf dem Loom, pulsiert, reagiert auf Hover.
pub fn update_bessi_idle(bessi: &mut BessiState, dt: f32) {
    bessi.pulse_timer += dt;
    if bessi.pulse_timer > std::f32::consts::TAU {
        bessi.pulse_timer -= std::f32::consts::TAU;
    }
}

/// Entwickelt Bessis Form entlang der Akte (bessi.rs: Spark → Flame nach
/// Akt I, → Wisp nach Akt II, → Nova im Finale). Setzt `bessi_evolved`
/// beim ersten Formwechsel.
///
/// `finale_worlds` sind alle Welten außer dem Hub
/// (`WorldRegistry::non_hub_ids`). Vorher stand hier `>= 13` – mit 13
/// Welten inklusive Meridian, das nie abgeschlossen wird, war Nova
/// unerreichbar.
pub fn update_bessi_form(
    bessi: &mut BessiState,
    player: &mut PlayerData,
    finale_worlds: &[String],
) {
    let all_done = !finale_worlds.is_empty()
        && finale_worlds
            .iter()
            .all(|w| player.worlds_completed.contains(w));
    let target = if all_done {
        BessiForm::Nova
    } else {
        match player.current_act {
            Act::One => BessiForm::Spark,
            Act::Two => BessiForm::Flame,
            Act::Three => BessiForm::Wisp,
        }
    };
    if bessi.form != target {
        bessi.form = target;
        player.set_flag("bessi_evolved");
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
