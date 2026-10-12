pub mod bessi;
pub mod cross_world;
pub mod loom;
pub mod player;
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
