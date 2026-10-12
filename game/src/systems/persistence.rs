use amigo_engine::amigo_core::achievements::AchievementSaveData;
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::bessi::BessiState;
use crate::player::PlayerData;
use crate::systems::achievements::GameAchievements;
use crate::systems::difficulty::PerformanceTracker;
use crate::systems::rewind::GameRewind;

/// Alles was gespeichert wird.
#[derive(Clone, Serialize, Deserialize)]
pub struct ThreadwalkerSave {
    pub player: PlayerData,
    pub bessi: BessiState,
    /// Reserviert für zukünftige In-World-Saves. Aktuell immer leer:
    /// Welten werden bei jedem Betreten frisch aufgebaut und Quickload
    /// kehrt designgemäß zum Loom zurück.
    pub world_states: HashMap<String, Vec<u8>>,
    pub performance: PerformanceTracker,
    pub rewind: RewindSaveData,
    pub playtime: f64,
    pub version: u32,
    /// Achievement-Fortschritt (seit Save-Version 2). `None` bei Saves der
    /// Version 1 – dann startet der Tracker frisch und die Story-Flags werden
    /// per `sync_progression` erneut gespiegelt.
    #[serde(default)]
    pub achievements: Option<AchievementSaveData>,
}

/// Rewind-bezogene Daten die persistent sind (nicht der Buffer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewindSaveData {
    pub total_rewinds: u32,
    pub destabilization: f32,
}

impl From<&GameRewind> for RewindSaveData {
    fn from(rewind: &GameRewind) -> Self {
        Self {
            total_rewinds: rewind.total_rewinds,
            destabilization: rewind.destabilization,
        }
    }
}

/// Aktuelle Save-Version für Migration.
/// - 1: Erstversion.
/// - 2: `achievements` ergänzt (optional, ältere Saves laden ohne).
/// - 3: `player.world_stars` ergänzt (serde-default leer; `total_stars`
///   bleibt gültig, Sterne pro Welt sind für alte Stände unbekannt).
/// - 4: `player.journal` speichert nur entdeckte IDs; ältere Saves mit
///   kompletten Einträgen werden weiter gelesen (`Journal`-Deserialize).
pub const SAVE_VERSION: u32 = 4;

/// Game-Layer Persistence-Manager.
pub struct GamePersistence {
    pub save_manager: SaveManager,
}

impl Default for GamePersistence {
    fn default() -> Self {
        Self::new()
    }
}

impl GamePersistence {
    pub fn new() -> Self {
        let config = SaveConfig {
            max_slots: 10,
            autosave_slots: 3,
            autosave_interval_secs: 0.0, // Manuell getriggert
            app_name: "threadwalker".into(),
        };

        Self {
            save_manager: SaveManager::new(config),
        }
    }

    /// Manueller Save in einen Slot.
    pub fn save(&self, slot: u32, label: &str, data: &ThreadwalkerSave) -> Result<(), SaveError> {
        self.save_manager.save(slot, label, data, data.playtime)
    }

    /// Laden aus einem Slot (mit Versions-Prüfung).
    pub fn load(&self, slot: u32) -> Result<ThreadwalkerSave, SaveError> {
        let save: ThreadwalkerSave = self.save_manager.load(slot)?;
        Self::validate_version(&save)?;
        // save.version < SAVE_VERSION: hier künftig Migrationen einhängen.
        Ok(save)
    }

    /// Neuere Saves als die unterstützte Version werden abgelehnt statt
    /// halb-korrekt geladen.
    pub fn validate_version(save: &ThreadwalkerSave) -> Result<(), SaveError> {
        if save.version > SAVE_VERSION {
            return Err(SaveError::DeserializeError(format!(
                "Save-Version {} ist neuer als unterstützt ({})",
                save.version, SAVE_VERSION
            )));
        }
        Ok(())
    }

    // TODO(M3): Ohne Aufrufer – für das Lade-Menü mit mehreren Slots;
    // aktuell gibt es nur Quicksave/-load auf Slot 0.
    /// Alle belegten Slots auflisten (für Load-UI).
    pub fn list_slots(&self) -> Vec<SlotInfo> {
        self.save_manager.list_slots()
    }

    /// Baut ein ThreadwalkerSave aus dem aktuellen Spielzustand.
    /// `playtime` ist denormalisierte Slot-Metadata; kanonisch ist
    /// `player.playtime`.
    pub fn build_save(
        player: &PlayerData,
        bessi: &BessiState,
        rewind: &GameRewind,
        performance: &PerformanceTracker,
        achievements: &GameAchievements,
    ) -> ThreadwalkerSave {
        ThreadwalkerSave {
            player: player.clone(),
            bessi: bessi.clone(),
            world_states: HashMap::new(),
            performance: performance.clone(),
            rewind: RewindSaveData::from(rewind),
            playtime: player.playtime,
            version: SAVE_VERSION,
            achievements: Some(achievements.save_data()),
        }
    }
}
