use amigo_engine::amigo_core::achievements::{AchievementTracker, AchievementDef};
use std::path::Path;

/// Game-Layer Achievement-Integration.
///
/// Wrappet den Engine `AchievementTracker` mit Threadwalker-spezifischen
/// Custom-Conditions und Convenience-Methoden.
pub struct GameAchievements {
    pub tracker: AchievementTracker,
}

impl GameAchievements {
    pub fn new() -> Self {
        Self {
            tracker: AchievementTracker::new(),
        }
    }

    /// Lädt Achievement-Definitionen aus RON-Datei.
    pub fn load_definitions(&mut self, path: &str) {
        let _ = self.tracker.load_definitions(Path::new(path));
    }

    /// Registriert die Threadwalker-spezifischen Custom-Conditions.
    pub fn register_custom_conditions(&mut self) {
        self.tracker.register_custom_condition(
            "rostgarten_perfect",
            |tracker: &AchievementTracker| tracker.stat_value("rostgarten_towers_lost") == 0.0,
        );

        self.tracker.register_custom_condition(
            "glaszeit_under_5min",
            |tracker: &AchievementTracker| tracker.stat_value("glaszeit_completion_time") < 300.0,
        );

        self.tracker.register_custom_condition(
            "all_npcs_max_relationship",
            |tracker: &AchievementTracker| tracker.is_flag_set("all_npcs_maxed"),
        );
    }

    // --- Convenience-Methoden für häufige Events ---

    /// Welt abgeschlossen. Nutzt dieselbe Konvention wie die Story-Flags
    /// (`<world_id>_complete`, siehe story_flags.ron).
    pub fn on_world_completed(&mut self, world_id: &str) {
        self.tracker.set_flag(&format!("{}_complete", world_id));
    }

    /// Tod an Checkpoint.
    pub fn on_death(&mut self, checkpoint_id: &str) {
        self.tracker
            .report_event(&format!("death_at_{}", checkpoint_id));
    }

    /// Rewind benutzt.
    pub fn on_rewind(&mut self) {
        self.tracker.increment_stat("total_rewinds", 1.0);
    }

    /// Boss besiegt.
    pub fn on_boss_defeated(&mut self, boss_id: &str) {
        self.tracker.set_flag(&format!("boss_{}_defeated", boss_id));
    }

    /// Thread-Riss gefunden und bestanden.
    pub fn on_thread_riss_completed(&mut self, world_id: &str) {
        self.tracker
            .set_flag(&format!("thread_riss_{}", world_id));
    }

    /// NPC-Beziehung geändert.
    pub fn on_relationship_maxed(&mut self, npc_id: &str) {
        self.tracker
            .set_flag(&format!("npc_{}_max_relationship", npc_id));
    }

    /// Kreatur gebunden (Sporenwolke).
    pub fn on_creature_bound(&mut self, creature_id: &str) {
        self.tracker
            .set_flag(&format!("creature_{}_bound", creature_id));
    }

    /// Gibt alle frisch freigeschalteten Achievements zurück (für Toast-UI).
    pub fn recently_unlocked(&self) -> Vec<String> {
        let mut unlocked = Vec::new();
        for def in self.tracker.all_definitions() {
            if let Some(progress) = self.tracker.get_progress(&def.id) {
                if progress.unlocked {
                    unlocked.push(def.id.clone());
                }
            }
        }
        unlocked
    }
}
