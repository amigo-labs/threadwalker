use amigo_engine::amigo_core::achievements::{
    AchievementDef, AchievementSaveData, AchievementTracker,
};

/// Game-Layer Achievement-Integration.
///
/// Wrappet den Engine `AchievementTracker` mit Threadwalker-spezifischen
/// Custom-Conditions und Convenience-Methoden. Definitionen kommen aus
/// `assets/data/achievements.ron`.
pub struct GameAchievements {
    pub tracker: AchievementTracker,
}

impl Default for GameAchievements {
    fn default() -> Self {
        Self::new()
    }
}

impl GameAchievements {
    pub fn new() -> Self {
        Self {
            tracker: AchievementTracker::new(),
        }
    }

    /// Lädt die eingebetteten Achievement-Definitionen und registriert die
    /// Custom-Conditions.
    pub fn load_embedded() -> Self {
        let ron_str = include_str!("../../../assets/data/achievements.ron");
        let defs: Vec<AchievementDef> = ron::from_str(ron_str)
            .expect("achievements.ron ist kein gültiges RON (Vec<AchievementDef>)");
        let mut this = Self::new();
        for def in defs {
            this.tracker.register(def);
        }
        this.register_custom_conditions();
        this
    }

    /// Registriert die Threadwalker-spezifischen Custom-Conditions.
    /// TODO(M3): werden aktiv, sobald die zugehörigen Welten Events melden.
    pub fn register_custom_conditions(&mut self) {
        self.tracker
            .register_custom_condition("rostgarten_perfect", |tracker: &AchievementTracker| {
                tracker.stat_value("rostgarten_towers_lost") == 0.0
            });

        self.tracker
            .register_custom_condition("glaszeit_under_5min", |tracker: &AchievementTracker| {
                tracker.stat_value("glaszeit_completion_time") < 300.0
            });

        self.tracker.register_custom_condition(
            "all_npcs_max_relationship",
            |tracker: &AchievementTracker| tracker.is_flag_set("all_npcs_maxed"),
        );
    }

    // --- Convenience-Methoden für häufige Events ---

    // TODO(M3): Ohne Aufrufer – Welt-Flags kommen über die Story-Flag-
    // Spiegelung in Threadwalker::sync_progression. Nur nutzen, wenn ein
    // Abschluss ohne Story-Flag gemeldet werden muss.
    /// Welt abgeschlossen. Nutzt dieselbe Konvention wie die Story-Flags
    /// (`<world_id>_complete`, siehe story_flags.ron).
    pub fn on_world_completed(&mut self, world_id: &str) {
        self.tracker.set_flag(&format!("{}_complete", world_id));
    }

    /// Tod an Checkpoint.
    /// TODO(M3): von den Welten melden lassen.
    pub fn on_death(&mut self, checkpoint_id: &str) {
        self.tracker
            .report_event(&format!("death_at_{}", checkpoint_id));
    }

    // TODO(M3): Ohne Aufrufer – `total_rewinds` wird in sync_progression
    // per set_stat gespiegelt. Nicht zusätzlich aufrufen, sonst zählt der
    // Stat doppelt.
    /// Rewind benutzt.
    pub fn on_rewind(&mut self) {
        self.tracker.increment_stat("total_rewinds", 1.0);
    }

    /// Boss besiegt.
    /// TODO(M4): Vela-Bossfight.
    pub fn on_boss_defeated(&mut self, boss_id: &str) {
        self.tracker.set_flag(&format!("boss_{}_defeated", boss_id));
    }

    /// Thread-Riss gefunden und bestanden.
    /// TODO(M3): Difficulty-System meldet Thread-Riss-Abschlüsse.
    pub fn on_thread_riss_completed(&mut self, world_id: &str) {
        self.tracker.set_flag(&format!("thread_riss_{}", world_id));
    }

    /// NPC-Beziehung maximiert.
    /// TODO(M3): NPC-Beziehungssystem (npc_ai.rs) anbinden.
    pub fn on_relationship_maxed(&mut self, npc_id: &str) {
        self.tracker
            .set_flag(&format!("npc_{}_max_relationship", npc_id));
    }

    /// Kreatur gebunden (Sporenwolke).
    /// TODO(M3): Sporenwolke-Welt.
    pub fn on_creature_bound(&mut self, creature_id: &str) {
        self.tracker
            .set_flag(&format!("creature_{}_bound", creature_id));
    }

    /// Persistenter Zustand (Fortschritt, Flags, Stats) für das Save.
    pub fn save_data(&self) -> AchievementSaveData {
        self.tracker.save_state()
    }

    /// Stellt den Zustand aus einem Save wieder her. `None` (Save ohne
    /// Achievement-Daten, Version 1) setzt den Tracker auf den Startzustand
    /// zurück, damit keine Altlasten der laufenden Session übrig bleiben.
    pub fn apply_save_data(&mut self, data: Option<&AchievementSaveData>) {
        match data {
            Some(data) => self.tracker.load_state(data),
            None => *self = Self::load_embedded(),
        }
    }

    /// Nimmt die frisch freigeschalteten Achievements (für Toast-UI).
    /// Jede ID wird genau einmal geliefert.
    pub fn drain_recent(&mut self) -> Vec<String> {
        self.tracker.drain_toasts()
    }

    /// Anzeigename eines Achievements (Fallback: ID).
    pub fn name_of(&self, id: &str) -> String {
        self.tracker
            .all_definitions()
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.to_string())
    }
}
