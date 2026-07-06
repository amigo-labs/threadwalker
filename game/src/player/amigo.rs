use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::player::arm::ArmState;
use crate::player::inventory::Inventory;
use crate::player::journal::Journal;
use crate::story::acts::Act;

/// Amigos persistente Daten – überlebt alle Welten.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerData {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub arm_state: ArmState,

    pub inventory: Inventory,
    pub journal: Journal,
    pub gold: u32,

    pub story_flags: HashSet<String>,
    pub current_act: Act,
    pub worlds_visited: HashSet<String>,
    pub worlds_completed: HashSet<String>,
    pub total_stars: u32,

    pub playtime: f64,
    pub save_slot: u8,
}

impl PlayerData {
    /// Setzt ein Story-Flag und validiert es (Debug) gegen die FlagRegistry.
    pub fn set_flag(&mut self, flag: &str) {
        crate::story::flags::FlagRegistry::warn_if_unknown(flag);
        self.story_flags.insert(flag.to_string());
    }

    pub fn has_flag(&self, flag: &str) -> bool {
        self.story_flags.contains(flag)
    }
}

impl Default for PlayerData {
    fn default() -> Self {
        Self {
            name: "Amigo".to_string(),
            hp: 100,
            max_hp: 100,
            arm_state: ArmState::Elbow,
            inventory: Inventory::default(),
            journal: Journal::with_default_entries(),
            // Kleines Startbudget, damit der Meridian-Shop nicht von Anfang
            // an unbenutzbar ist (Gold-Quellen kommen mit späteren Welten).
            gold: 15,
            story_flags: HashSet::new(),
            current_act: Act::One,
            worlds_visited: HashSet::new(),
            worlds_completed: HashSet::new(),
            total_stars: 0,
            playtime: 0.0,
            save_slot: 0,
        }
    }
}
