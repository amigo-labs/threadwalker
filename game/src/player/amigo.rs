use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::player::arm::ArmState;
use crate::player::inventory::Inventory;
use crate::player::journal::Journal;
use crate::story::acts::Act;

/// Amigos persistente Daten – überlebt alle Welten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    /// Beste Sternewertung pro Welt (world_id -> 1..=3). Eine bessere
    /// Wiederholung ersetzt den Eintrag; `total_stars` ist die Summe.
    #[serde(default)]
    pub world_stars: HashMap<String, u8>,
    pub total_stars: u32,

    pub playtime: f64,
    pub save_slot: u8,
}

/// Welt, deren Abschluss einen Eintrag aus Orins Tagebuch freilegt.
pub const ORIN_JOURNAL: [(&str, &str); 7] = [
    ("kippfels", "orin_journal_1"),
    ("kabinett", "orin_journal_2"),
    ("amboss", "orin_journal_3"),
    ("frequenz", "orin_journal_4"),
    ("knochenhain", "orin_journal_5"),
    ("parlament", "orin_journal_6"),
    ("glaszeit", "orin_journal_7"),
];

/// Mark-Salben aus dem Knochenhain (Spec mark-salbe).
pub const MARROW_SALVES: u32 = 3;

impl PlayerData {
    /// Setzt ein Story-Flag und validiert es (Debug) gegen die FlagRegistry.
    pub fn set_flag(&mut self, flag: &str) {
        crate::story::flags::FlagRegistry::warn_if_unknown(flag);
        self.story_flags.insert(flag.to_string());
    }

    /// Hält eine Entscheidung zwischen zwei Flags fest. Die erste Wahl
    /// bleibt: Ist `rival` schon gesetzt, ändert ein späterer Besuch nichts.
    pub fn set_choice(&mut self, flag: &str, rival: &str) {
        if !self.has_flag(rival) {
            self.set_flag(flag);
        }
    }

    pub fn has_flag(&self, flag: &str) -> bool {
        self.story_flags.contains(flag)
    }

    /// Verbucht einen Weltabschluss. Gibt `true` zurück, wenn es der
    /// Erstabschluss war (Story-Flag, Performance-Eintrag). Sterne zählen
    /// als Bestwert pro Welt: eine schlechtere Wiederholung ändert nichts,
    /// eine bessere hebt nur die Differenz an – nie farmbar.
    pub fn record_world_completion(&mut self, world_id: &str, stars: u8) -> bool {
        let first = self.worlds_completed.insert(world_id.to_string());
        let stars = stars.min(3);
        match self.world_stars.get(world_id).copied() {
            // Welt ist abgeschlossen, aber ohne Bestwert: Spielstand vor
            // Save-Version 3. Die Wertung wird nur als Basis übernommen, sonst
            // würde die Summe die alten Sterne doppelt zählen.
            None if !first => {
                self.world_stars.insert(world_id.to_string(), stars);
            }
            best => {
                let best = best.unwrap_or(0);
                if stars > best {
                    self.total_stars += (stars - best) as u32;
                    self.world_stars.insert(world_id.to_string(), stars);
                }
            }
        }
        if first {
            self.set_flag(&format!("{}_complete", world_id));
        }
        self.sync_orin_journal();
        self.sync_marrow_salve();
        first
    }

    /// Gibt einmal die Mark-Salben, sobald der Knochenhain abgeschlossen ist,
    /// auch in alten Spielständen (Spec mark-salbe, AC-01, AC-02).
    pub fn sync_marrow_salve(&mut self) {
        if self.worlds_completed.contains("knochenhain")
            && !self.story_flags.contains("marrow_salve_given")
        {
            self.inventory.add("marrow_salve", MARROW_SALVES);
            self.set_flag("marrow_salve_given");
        }
    }

    /// Setzt die Flags für Orins Tagebuch-Einträge aller abgeschlossenen
    /// Welten (Drehbuch-Umsetzung §1.2). Idempotent; holt sie auch für
    /// Spielstände nach, die die Welt schon vorher abgeschlossen hatten.
    pub fn sync_orin_journal(&mut self) {
        for (world, flag) in ORIN_JOURNAL {
            if self.worlds_completed.contains(world) && !self.story_flags.contains(flag) {
                self.set_flag(flag);
            }
        }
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
            world_stars: HashMap::new(),
            total_stars: 0,
            playtime: 0.0,
            save_slot: 0,
        }
    }
}
