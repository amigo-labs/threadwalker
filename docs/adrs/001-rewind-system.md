# ADR-001: Rewind System als Engine-Feature

## Status

Vorgeschlagen (Engine-Feature offen). **Umsetzungsstand:** Im Spiel läuft die
unter „Konsequenzen" vorgesehene Übergangslösung – Option A als Game-Layer-
Rewind in `game/src/systems/rewind.rs` (Ring-Buffer aus `GameSnapshot`,
Welten liefern `snapshot()`/`restore()` über das `World`-Trait; bisher nur
Kippfels). Seit amigo-engine Rev 6351f75 existiert
`amigo_core::state_rewind` mit `RewindBuffer<T>` (Ring-Buffer, Delta-
Kompression) und `RewindController<T>` – die hier vorgeschlagene API.
Die Umstellung von `GameRewind` darauf ist ein eigener Folgeauftrag; die
Story-Konsequenzen bleiben im Game-Layer.

## Kontext

Threadwalkers Kern-Mechanik "Thread-Sense" erlaubt dem Spieler, in der Zeit
zurückzuspulen. Die amigo-engine hat aktuell KEIN RewindBuffer- oder
RewindController-System. Die Engine bietet aber die nötigen Bausteine:
`SimulationRunner` (feste Tick-Rate), serialisierbare Components, und ein
ECS-ähnliches World-System.

### Optionen

**A) Game-Layer Rewind (verworfen)**
- Snapshots von `PlayerData` + `WorldState` im Game-Crate.
- Pro: Sofort umsetzbar, keine Engine-Änderung.
- Contra: Limitiert auf Game-eigene Daten. Kein ECS-Snapshot. Keine
  Deterministic-Replay-Garantie. Jedes Welt-Modul müsste manuell
  Snapshot/Restore implementieren.

**B) Engine-Feature (gewählt)**
- `RewindBuffer<T>` + `RewindController` in `amigo_core`.
- Ring-Buffer für N Ticks an ECS-Snapshots.
- Automatisches Capture bei jedem Sim-Tick.
- Rewind = Buffer rückwärts abspielen.
- Pro: Universell, deterministisch, jede Component automatisch erfasst.
- Contra: Erfordert Engine-PR, Memory-Overhead (mitigierbar durch Delta-Snapshots).

## Entscheidung

Option B: Rewind wird als `amigo_core`-Feature implementiert.

## Vorgeschlagene Engine-API

```rust
/// Ring-Buffer für Game-State Snapshots.
pub struct RewindBuffer<T: Clone> {
    buffer: VecDeque<T>,
    capacity: usize,          // z.B. 300 = 5 Sekunden bei 60 Hz
}

impl<T: Clone> RewindBuffer<T> {
    pub fn new(capacity: usize) -> Self;
    pub fn push(&mut self, snapshot: T);
    pub fn pop(&mut self) -> Option<T>;      // Letzten Snapshot holen
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn clear(&mut self);
}

/// Controller der Rewind-Logik orchestriert.
pub struct RewindController {
    state: RewindState,
    speed: f32,               // 1.0 = normal rewind, 2.0 = fast
    max_duration_secs: f32,   // Max Rewind-Dauer
}

pub enum RewindState {
    Inactive,
    Recording,
    Rewinding { remaining: f32 },
    Paused,
}

impl RewindController {
    pub fn new(max_duration_secs: f32) -> Self;
    pub fn start_rewind(&mut self);
    pub fn stop_rewind(&mut self);
    pub fn update(&mut self, dt: f32) -> RewindAction;
    pub fn is_rewinding(&self) -> bool;
}

pub enum RewindAction {
    None,
    RestoreSnapshot,           // Game soll nächsten Snapshot laden
    RewindComplete,            // Rewind fertig
}
```

## Game-Layer Integration

```rust
// game/src/systems/rewind.rs
pub struct GameRewind {
    buffer: RewindBuffer<GameSnapshot>,
    controller: RewindController,
    total_rewinds: u32,
    destabilization: f32,
}

#[derive(Clone)]
pub struct GameSnapshot {
    player: PlayerData,
    bessi: BessiState,
    world_state: Vec<u8>,     // Serialisierter Welt-Zustand
    tick: u64,
}
```

### Story-Konsequenzen (Game-Layer, nicht Engine)

- Jeder Rewind erhöht `destabilization` um 0.02.
- Post-Processing wird proportional verzerrt (ChromaticAberration).
- Glaszeit: Rewind unbegrenzt, aber `destabilization` steigt 3x schneller.
- Akt III: `destabilization > 0.8` → Archiv-Welten sichtbar.
- 0 Rewinds → Geheimes Achievement + `ArmState::Resolved`.

## Konsequenzen

- Engine-PR nötig in `amigo-engine` Repository.
- Game-Layer kann mit Placeholder-Implementierung starten (Option A als Übergang).
- Memory: ~1KB pro Snapshot × 300 = ~300KB (akzeptabel).
- Delta-Snapshots als spätere Optimierung möglich.
