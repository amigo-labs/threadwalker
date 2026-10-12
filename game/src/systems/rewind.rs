use amigo_engine::amigo_core::state_rewind::{CompressionMode, RewindBuffer};
use serde::{Deserialize, Serialize};

use crate::bessi::BessiState;
use crate::player::PlayerData;

/// Standard-Kapazität: 300 Snapshots = 5 Sekunden bei 60 Hz.
const DEFAULT_CAPACITY: usize = 300;

/// Kompression des Ring-Buffers: alle 30 Frames ein Keyframe, dazwischen
/// Byte-Deltas. Gemessen (release, Snapshot ≈ 0,8 KB JSON, 300 Frames):
/// ohne Kompression 4,4 µs Aufzeichnen / 1,0 µs Rückspulen pro Tick und 300
/// volle Kopien; mit Delta 12,5 µs / 11,8 µs und nur 11 volle Kopien. Beides
/// liegt unter 0,1 % eines 16-ms-Ticks, Delta spart ~95 % Speicher.
const COMPRESSION: CompressionMode = CompressionMode::Delta {
    keyframe_interval: 30,
};

/// Game-State Snapshot für den Rewind-Buffer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub player: PlayerData,
    pub bessi: BessiState,
    /// Serialisierter Welt-spezifischer Zustand.
    pub world_state: Vec<u8>,
    pub tick: u64,
}

fn new_buffer(capacity: usize) -> RewindBuffer<GameSnapshot> {
    RewindBuffer::with_compression(capacity, COMPRESSION)
}

fn default_buffer() -> RewindBuffer<GameSnapshot> {
    new_buffer(DEFAULT_CAPACITY)
}

/// Game-Layer Rewind (Thread-Sense) auf Basis von
/// `amigo_core::state_rewind::RewindBuffer` (ADR-001).
///
/// Der Engine-Buffer liefert Ring-Speicher, Zeiger und Zeitlinien-Fork beim
/// nächsten Aufzeichnen; hier liegt die Spielsemantik: Rewind startet nur mit
/// etwas zum Zurückspulen, der Present-Frame wird übersprungen, jede Nutzung
/// kostet Destabilisierung.
#[derive(Serialize, Deserialize)]
pub struct GameRewind {
    /// Ring-Buffer der Snapshots (flüchtig, nicht im Save).
    #[serde(skip, default = "default_buffer")]
    buffer: RewindBuffer<GameSnapshot>,
    /// Maximale Anzahl Snapshots. Änderungen greifen beim nächsten
    /// `push_snapshot` (der Buffer wird dann neu aufgebaut).
    pub max_snapshots: usize,
    /// Arm-Wachstum pro Rewind-Nutzung.
    pub rewind_cost: f32,
    /// Gesamtanzahl der Rewinds (persistent, für Achievement).
    pub total_rewinds: u32,
    /// Destabilisierung 0.0–1.0, steigt mit jedem Rewind.
    /// Beeinflusst Post-Processing und Story.
    pub destabilization: f32,
    /// Ob gerade zurückgespult wird.
    #[serde(skip)]
    rewinding: bool,
}

impl std::fmt::Debug for GameRewind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameRewind")
            .field("buffer_len", &self.buffer_len())
            .field("max_snapshots", &self.max_snapshots)
            .field("total_rewinds", &self.total_rewinds)
            .field("destabilization", &self.destabilization)
            .field("rewinding", &self.rewinding)
            .finish()
    }
}

impl Default for GameRewind {
    fn default() -> Self {
        Self {
            buffer: default_buffer(),
            max_snapshots: DEFAULT_CAPACITY,
            rewind_cost: 0.02,
            total_rewinds: 0,
            destabilization: 0.0,
            rewinding: false,
        }
    }
}

impl GameRewind {
    /// Speichert einen Snapshot (wird jeden Tick aufgerufen). Während des
    /// Rückspulens wird nichts aufgezeichnet; das erste Aufzeichnen danach
    /// verwirft die "Zukunft" hinter dem Zeiger (Fork der Zeitlinie).
    pub fn push_snapshot(&mut self, snapshot: GameSnapshot) {
        if self.rewinding {
            return;
        }
        let capacity = self.max_snapshots.max(1);
        if self.buffer.capacity() != capacity {
            self.buffer = new_buffer(capacity);
        }
        self.buffer.record(&snapshot);
    }

    /// Startet den Rewind-Modus.
    ///
    /// Der Frame unter dem Zeiger ist der aktuelle Zustand und gilt ab jetzt
    /// als verbraucht, damit der erste `rewind_step` sichtbar zurückspult.
    /// Mit nur dem Present-Frame gibt es nichts zurückzuspulen – dann startet
    /// der Rewind nicht und kostet nichts.
    pub fn start_rewind(&mut self) {
        if !self.rewinding && self.buffer_len() > 1 {
            self.rewinding = true;
        }
    }

    /// Stoppt den Rewind und verbucht die Kosten.
    pub fn stop_rewind(&mut self) {
        if self.rewinding {
            self.rewinding = false;
            self.total_rewinds += 1;
            self.destabilization = (self.destabilization + self.rewind_cost).min(1.0);
        }
    }

    /// Holt den nächsten (älteren) Snapshot beim Zurückspulen.
    /// Gibt `None` zurück wenn nichts Älteres mehr da ist → Rewind endet.
    pub fn rewind_step(&mut self) -> Option<GameSnapshot> {
        if !self.rewinding {
            return None;
        }
        let snapshot = self.buffer.step_back();
        if snapshot.is_none() {
            self.stop_rewind();
        }
        snapshot
    }

    /// Stellt die persistenten Felder aus einem Save wieder her.
    /// Buffer und Rewind-Modus sind flüchtig und werden zurückgesetzt.
    pub fn apply_save_data(&mut self, data: &crate::systems::persistence::RewindSaveData) {
        self.total_rewinds = data.total_rewinds;
        self.destabilization = data.destabilization;
        self.buffer.clear();
        self.rewinding = false;
    }

    pub fn is_rewinding(&self) -> bool {
        self.rewinding
    }

    /// Frames, die noch zur Verfügung stehen: alle bis einschließlich des
    /// Zeigers; während des Rückspulens zählt der Frame unter dem Zeiger als
    /// bereits verbraucht. Frames "in der Zukunft" (nach einem Rewind, vor
    /// dem nächsten Aufzeichnen) zählen nicht.
    pub fn buffer_len(&self) -> usize {
        let Some(oldest) = self.buffer.oldest_tick() else {
            return 0;
        };
        let current = self.buffer.current_tick();
        if current < oldest {
            return 0;
        }
        let available = (current - oldest + 1) as usize;
        if self.rewinding {
            available - 1
        } else {
            available
        }
    }

    /// Kennzahlen des Engine-Buffers (Speicher, Keyframes, Aufzeichnungszeit).
    pub fn buffer_stats(&self) -> &amigo_engine::amigo_core::state_rewind::RewindStats {
        self.buffer.last_stats()
    }

    /// Leert den Snapshot-Puffer (beim Welt-Wechsel: Snapshots gehören
    /// immer zur aktiven Welt).
    pub fn clear_buffer(&mut self) {
        self.buffer.clear();
        self.rewinding = false;
    }

    // TODO(M3): Ohne Aufrufer – die Glaszeit-Welt schaltet beim Betreten
    // auf dreifache Kosten und beim Verlassen zurück.
    /// Glaszeit-Modus: dreifache Destabilisierung.
    pub fn set_glaszeit_mode(&mut self) {
        self.rewind_cost = 0.06;
    }

    /// Normaler Modus wiederherstellen.
    pub fn set_normal_mode(&mut self) {
        self.rewind_cost = 0.02;
    }

    // TODO(M4): Ohne Aufrufer – Endings und Archiv-Sichtbarkeit (Akt III)
    // werten diese Prüfungen aus.
    /// Prüft ob das geheime Ende möglich ist (0 Rewinds).
    pub fn qualifies_for_secret_ending(&self) -> bool {
        self.total_rewinds == 0
    }

    /// Prüft ob die Archiv-Welten sichtbar sind (hohe Destabilisierung).
    pub fn archive_worlds_visible(&self) -> bool {
        self.destabilization > 0.8
    }
}
