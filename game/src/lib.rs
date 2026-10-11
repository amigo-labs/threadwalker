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
/// Workaround für ein Engine-Verhalten (amigo-engine Rev 8fbd0d6b,
/// `crates/amigo_engine/src/engine.rs`, normaler Fenster-Loop): `Game::update`
/// läuft zwar im Fixed-Step-Loop, `ctx.time.dt` wird dort aber auf das reale
/// Frame-Delta gesetzt (gedeckelt auf 0,25 s) und für jeden Tick des Frames
/// wiederverwendet. Nur der Headless-Pfad liefert die Tick-Dauer. Folge: bei
/// 30 FPS liefe die Simulation doppelt, bei 144 Hz etwa 0,4-fach so schnell,
/// und nach einem Hänger könnten Bewegungsschritte Wände überspringen.
/// Bis die Engine das korrigiert, rechnen alle Update-Pfade mit dieser
/// Konstante; `ctx.time.dt` bleibt dem Rendering vorbehalten.
pub const TICK_DT: f32 = amigo_engine::amigo_core::TimeInfo::TICK_DURATION as f32;
