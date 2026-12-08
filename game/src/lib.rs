pub mod bessi;
pub mod cross_world;
pub mod input;
pub mod loom;
pub mod player;
pub mod replay;
pub mod settings;
pub mod sound;
pub mod states;
pub mod story;
pub mod systems;
pub mod ui;
pub mod worlds;

/// Feste Tick-Dauer für alle Simulationsschritte in `update` (1/60 s).
///
/// Historie: Bis amigo-engine Rev 8fbd0d6b setzte der Fenster-Loop
/// `ctx.time.dt` auf das reale Frame-Delta statt auf die Tick-Dauer, obwohl
/// `Game::update` im Fixed-Step-Loop lief. Seit Rev 6351f75 (`tick.rs`) ist
/// `ctx.time.dt` im Update die Tick-Dauer. Die Konstante bleibt als einzige
/// Quelle für Simulations-dt im Game-Layer: sie ist unabhängig vom
/// Engine-Loop korrekt und dokumentiert, dass Spiellogik nie mit dem
/// Render-Delta rechnet.
pub const TICK_DT: f32 = amigo_engine::amigo_core::TimeInfo::TICK_DURATION as f32;

// ---------------------------------------------------------------------------
// Bildgeometrie (ADR-002, Spec aufloesung-640x360)
// ---------------------------------------------------------------------------

/// Virtuelle Auflösung des Spiels.
pub const SCREEN_W: f32 = 640.0;
pub const SCREEN_H: f32 = 360.0;

/// Entwurfsbereich: Alle Layouts, die noch nicht auf das große Bild umgebaut
/// sind, zeichnen in (0, 0)–(480, 270). Er sitzt mittig im Bild.
pub const DESIGN_W: f32 = 480.0;
pub const DESIGN_H: f32 = 270.0;
/// Mitte des Entwurfsbereichs – dorthin schaut die Kamera.
pub const DESIGN_CX: f32 = DESIGN_W / 2.0;
pub const DESIGN_CY: f32 = DESIGN_H / 2.0;

/// Sichtbereich in Entwurfs-Koordinaten: was das Bild tatsächlich zeigt.
pub const VIEW_LEFT: f32 = DESIGN_CX - SCREEN_W / 2.0;
pub const VIEW_TOP: f32 = DESIGN_CY - SCREEN_H / 2.0;
pub const VIEW_RIGHT: f32 = DESIGN_CX + SCREEN_W / 2.0;
pub const VIEW_BOTTOM: f32 = DESIGN_CY + SCREEN_H / 2.0;

/// Der ganze Sichtbereich als Rechteck, für bildfüllende Flächen.
pub fn view_rect() -> amigo_engine::prelude::Rect {
    amigo_engine::prelude::Rect::new(VIEW_LEFT, VIEW_TOP, SCREEN_W, SCREEN_H)
}

/// Zeilen für welt-eigene HUD-Angaben im oberen Rand, über der Karte.
pub const HUD_ROW1: f32 = VIEW_TOP + 6.0;
pub const HUD_ROW2: f32 = VIEW_TOP + 18.0;
/// Steuerungshinweis im unteren Rand, unter der Karte.
pub const HINT_X: f32 = VIEW_LEFT + 8.0;
pub const HINT_Y: f32 = VIEW_BOTTOM - 14.0;
