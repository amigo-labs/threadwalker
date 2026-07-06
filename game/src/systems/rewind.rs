use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use crate::bessi::BessiState;
use crate::player::PlayerData;

/// Game-State Snapshot für den Rewind-Buffer.
/// Wenn das Engine-Feature (ADR-001) existiert, wird dies durch
/// `amigo_engine::RewindBuffer<GameSnapshot>` ersetzt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub player: PlayerData,
    pub bessi: BessiState,
    /// Serialisierter Welt-spezifischer Zustand.
    pub world_state: Vec<u8>,
    pub tick: u64,
}

/// Game-Layer Rewind-System.
///
/// Übergangsimplementierung bis das Engine-Feature (ADR-001) fertig ist.
/// Speichert Snapshots in einem Ring-Buffer und spielt sie rückwärts ab.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameRewind {
    /// Ring-Buffer der Snapshots (neuester am Ende).
    #[serde(skip)]
    snapshots: VecDeque<GameSnapshot>,
    /// Maximale Anzahl Snapshots (300 = 5 Sekunden bei 60 Hz).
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

impl Default for GameRewind {
    fn default() -> Self {
        Self {
            snapshots: VecDeque::new(),
            max_snapshots: 300,
            rewind_cost: 0.02,
            total_rewinds: 0,
            destabilization: 0.0,
            rewinding: false,
        }
    }
}

impl GameRewind {
    /// Speichert einen Snapshot (wird jeden Tick aufgerufen).
    pub fn push_snapshot(&mut self, snapshot: GameSnapshot) {
        if self.rewinding {
            return;
        }
        if self.snapshots.len() >= self.max_snapshots {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(snapshot);
    }

    /// Startet den Rewind-Modus.
    ///
    /// Der zuletzt gepushte Snapshot entspricht dem aktuellen Zustand und wird
    /// verworfen, damit der erste `rewind_step` sichtbar zurückspult statt den
    /// Ist-Zustand zu liefern. Mit nur einem Snapshot (= Present-Frame) gibt es
    /// nichts zurückzuspulen – dann startet der Rewind gar nicht, damit keine
    /// Kosten (total_rewinds/Destabilisierung) ohne echtes Zurückspulen anfallen.
    pub fn start_rewind(&mut self) {
        if self.snapshots.len() > 1 {
            self.rewinding = true;
            self.snapshots.pop_back();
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
    /// Gibt `None` zurück wenn der Buffer leer ist → Rewind endet automatisch.
    pub fn rewind_step(&mut self) -> Option<GameSnapshot> {
        if !self.rewinding {
            return None;
        }
        let snapshot = self.snapshots.pop_back();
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
        self.snapshots.clear();
        self.rewinding = false;
    }

    pub fn is_rewinding(&self) -> bool {
        self.rewinding
    }

    pub fn buffer_len(&self) -> usize {
        self.snapshots.len()
    }

    /// Leert den Snapshot-Puffer (beim Welt-Wechsel: Snapshots gehören
    /// immer zur aktiven Welt).
    pub fn clear_buffer(&mut self) {
        self.snapshots.clear();
        self.rewinding = false;
    }

    /// Glaszeit-Modus: dreifache Destabilisierung.
    pub fn set_glaszeit_mode(&mut self) {
        self.rewind_cost = 0.06;
    }

    /// Normaler Modus wiederherstellen.
    pub fn set_normal_mode(&mut self) {
        self.rewind_cost = 0.02;
    }

    /// Prüft ob das geheime Ende möglich ist (0 Rewinds).
    pub fn qualifies_for_secret_ending(&self) -> bool {
        self.total_rewinds == 0
    }

    /// Prüft ob die Archiv-Welten sichtbar sind (hohe Destabilisierung).
    pub fn archive_worlds_visible(&self) -> bool {
        self.destabilization > 0.8
    }
}
