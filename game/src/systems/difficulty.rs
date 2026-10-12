use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// TODO(M3): Nur teilweise verdrahtet – states.rs schreibt rewind_count und
// die Weltzeiten. Tode (record_death), Ressourcen-Effizienz und die Tier-
// Auswertung (tier_for_checkpoint, global_tier, WorldDifficultyConfig)
// haben noch keine Aufrufer; bis dahin bleibt der Regler wirkungslos.
/// Unsichtbarer Schwierigkeitsregler — trackt Spieler-Performance und passt
/// pro Welt die Parameter an. Kein UI-Element zeigt den Tier an.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceTracker {
    /// Tode pro Checkpoint (checkpoint_id → Anzahl).
    pub deaths_per_checkpoint: HashMap<String, u32>,
    /// Abschlusszeit pro Welt in Sekunden.
    pub world_completion_times: HashMap<String, f64>,
    /// Ressourcen-Effizienz: genutztes Gold / verfügbares Gold (0.0–1.0).
    pub resource_efficiency: f32,
    /// Anzahl der Thread-Sense Rewinds (gesamt).
    pub rewind_count: u32,
}

impl Default for PerformanceTracker {
    fn default() -> Self {
        Self {
            deaths_per_checkpoint: HashMap::new(),
            world_completion_times: HashMap::new(),
            resource_efficiency: 0.5,
            rewind_count: 0,
        }
    }
}

/// Schwierigkeitsstufe — wird pro Welt-Abschnitt automatisch gewählt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DifficultyTier {
    /// Weniger Gegner, mehr Drops, zusätzliche Checkpoints.
    Story,
    /// Standard-Balancing.
    Normal,
    /// Härtere Varianten, weniger Drops, versteckte Bonus-Gegner.
    Challenge,
    /// Geheime Extra-Challenges, spawnen nur bei hoher Performance.
    ThreadRiss,
}

/// Genre-spezifische Schwierigkeitsmodifikatoren.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldDifficultyConfig {
    pub enemy_hp_mult: f32,
    pub enemy_count_mult: f32,
    pub drop_rate_mult: f32,
    /// TD: Wave-Geschwindigkeit.
    pub wave_speed_mult: f32,
    /// Platformer: Checkpoint-Dichte (1.0 = normal, 2.0 = doppelt so viele).
    pub checkpoint_density: f32,
    /// Roguelike: Loot-Qualität.
    pub loot_quality_mult: f32,
}

impl Default for WorldDifficultyConfig {
    fn default() -> Self {
        Self {
            enemy_hp_mult: 1.0,
            enemy_count_mult: 1.0,
            drop_rate_mult: 1.0,
            wave_speed_mult: 1.0,
            checkpoint_density: 1.0,
            loot_quality_mult: 1.0,
        }
    }
}

impl PerformanceTracker {
    /// Registriert einen Tod an einem Checkpoint.
    pub fn record_death(&mut self, checkpoint_id: &str) {
        *self
            .deaths_per_checkpoint
            .entry(checkpoint_id.to_string())
            .or_insert(0) += 1;
    }

    /// Registriert die Abschlusszeit einer Welt.
    pub fn record_world_completion(&mut self, world_id: &str, time_secs: f64) {
        self.world_completion_times
            .insert(world_id.to_string(), time_secs);
    }

    /// Bestimmt den Schwierigkeitstier für einen Checkpoint.
    pub fn tier_for_checkpoint(&self, checkpoint_id: &str) -> DifficultyTier {
        let deaths = self
            .deaths_per_checkpoint
            .get(checkpoint_id)
            .copied()
            .unwrap_or(0);

        if deaths >= 3 {
            DifficultyTier::Story
        } else {
            DifficultyTier::Normal
        }
    }

    /// Bestimmt den globalen Tier basierend auf Gesamt-Performance.
    pub fn global_tier(&self) -> DifficultyTier {
        let total_deaths: u32 = self.deaths_per_checkpoint.values().sum();
        let worlds_completed = self.world_completion_times.len() as u32;

        if worlds_completed == 0 {
            return DifficultyTier::Normal;
        }

        let death_rate = total_deaths as f32 / worlds_completed.max(1) as f32;

        if death_rate < 0.5 && self.resource_efficiency > 0.7 && self.rewind_count == 0 {
            DifficultyTier::ThreadRiss
        } else if death_rate < 1.0 && self.resource_efficiency > 0.5 {
            DifficultyTier::Challenge
        } else if death_rate > 5.0 {
            DifficultyTier::Story
        } else {
            DifficultyTier::Normal
        }
    }
}

impl WorldDifficultyConfig {
    /// Erzeugt Config für einen bestimmten Tier.
    pub fn for_tier(tier: DifficultyTier) -> Self {
        match tier {
            DifficultyTier::Story => Self {
                enemy_hp_mult: 0.7,
                enemy_count_mult: 0.6,
                drop_rate_mult: 1.5,
                wave_speed_mult: 0.7,
                checkpoint_density: 2.0,
                loot_quality_mult: 1.3,
            },
            DifficultyTier::Normal => Self::default(),
            DifficultyTier::Challenge => Self {
                enemy_hp_mult: 1.3,
                enemy_count_mult: 1.2,
                drop_rate_mult: 0.8,
                wave_speed_mult: 1.3,
                checkpoint_density: 0.7,
                loot_quality_mult: 0.9,
            },
            DifficultyTier::ThreadRiss => Self {
                enemy_hp_mult: 1.6,
                enemy_count_mult: 1.5,
                drop_rate_mult: 0.5,
                wave_speed_mult: 1.5,
                checkpoint_density: 0.5,
                loot_quality_mult: 0.7,
            },
        }
    }
}
