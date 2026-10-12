// TODO(M3): Noch nicht verdrahtet – NPC-Tagesablauf, Kreaturen-KI und
// Fraktionen für Meridian, Sporenwolke und Parlament. MeridianWorld nutzt
// derzeit eine eigene, einfache NPC-Struktur; Anbindung mit dem
// Beziehungssystem (Achievement `all_npcs_max_relationship`).
use amigo_engine::amigo_core::agents::{Agent, NeedType, Needs};
use amigo_engine::amigo_core::behavior_tree::{BehaviorTree, BtContext, BtRegistry, NodeStatus};
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tageszeit für NPC-Schedules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Morning,   // 06:00–12:00
    Afternoon, // 12:00–18:00
    Evening,   // 18:00–22:00
    Night,     // 22:00–06:00
}

/// Tagesplan-Eintrag: Wo ein NPC zu welcher Tageszeit ist.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub time: TimeOfDay,
    pub location: String,
    pub activity: String,
}

/// Meridian-Hub NPC mit Utility AI (Agent/Needs-System).
pub struct MeridianNpc {
    pub id: String,
    pub agent: Agent,
    pub schedule: Vec<ScheduleEntry>,
    /// Beziehung zu Amigo (-1.0 = feindlich, 1.0 = beste Freunde).
    pub relationship: f32,
    /// Dialog-Pool, gefiltert nach Beziehung und Needs.
    pub dialogue_pool: Vec<DialogueEntry>,
}

/// Konditionaler Dialog basierend auf NPC-Zustand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogueEntry {
    pub key: String,
    pub min_relationship: f32,
    pub required_need: Option<(NeedType, f32)>,
}

impl MeridianNpc {
    pub fn new(id: &str, entity: EntityId, schedule: Vec<ScheduleEntry>) -> Self {
        let needs = Needs::human();
        let agent = Agent::new(entity, id, needs);
        Self {
            id: id.to_string(),
            agent,
            schedule,
            relationship: 0.0,
            dialogue_pool: Vec::new(),
        }
    }

    /// Gibt den aktuellen Schedule-Eintrag zurück.
    pub fn current_activity(&self, time: TimeOfDay) -> Option<&ScheduleEntry> {
        self.schedule.iter().find(|e| e.time == time)
    }

    /// Passt die Beziehung an (clamp -1.0 bis 1.0).
    pub fn adjust_relationship(&mut self, delta: f32) {
        self.relationship = (self.relationship + delta).clamp(-1.0, 1.0);
    }

    /// Wählt den passendsten Dialog basierend auf aktuellem Zustand:
    /// höchste erfüllte `min_relationship`, Need-Bedingung muss erfüllt sein.
    pub fn pick_dialogue(&self) -> Option<&str> {
        self.dialogue_pool
            .iter()
            .filter(|d| self.relationship >= d.min_relationship)
            .filter(|d| {
                d.required_need
                    .is_none_or(|(need, threshold)| self.agent.needs.get(need) >= threshold)
            })
            .max_by(|a, b| {
                a.min_relationship
                    .partial_cmp(&b.min_relationship)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|d| d.key.as_str())
    }
}

/// Kreaturen-AI für Sporenwolke, Meer etc. über Behavior Trees.
pub struct CreatureAi {
    pub entity_id: String,
    pub tree: BehaviorTree,
    pub registry: BtRegistry,
    /// Alertness für Stealth-Welten (0.0 = ruhig, 1.0 = Alarm).
    pub alertness: f32,
    /// Aktuelles Verhalten als Debug-Label.
    pub current_behavior: String,
}

impl CreatureAi {
    pub fn new(entity_id: &str, tree: BehaviorTree, registry: BtRegistry) -> Self {
        Self {
            entity_id: entity_id.to_string(),
            tree,
            registry,
            alertness: 0.0,
            current_behavior: "idle".to_string(),
        }
    }

    /// Tick der Behavior Tree. Gibt den aktuellen Status zurück.
    pub fn update(&mut self, ctx: &BtContext) -> NodeStatus {
        self.tree.tick(ctx, &self.registry)
    }

    /// Alertness erhöhen (z.B. Spieler gesehen).
    pub fn alert(&mut self, amount: f32) {
        self.alertness = (self.alertness + amount).min(1.0);
    }

    /// Alertness über Zeit abbauen.
    pub fn decay_alertness(&mut self, dt: f32, decay_rate: f32) {
        self.alertness = (self.alertness - decay_rate * dt).max(0.0);
    }
}

/// Krähen-Fraktion für Parlament (Agent/Needs-System).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faction {
    pub id: String,
    pub name: String,
    /// Einstellung gegenüber Amigo (-1.0 bis 1.0).
    pub disposition: f32,
    /// Einstellungen gegenüber anderen Fraktionen.
    pub faction_relations: HashMap<String, f32>,
}

impl Faction {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            disposition: 0.0,
            faction_relations: HashMap::new(),
        }
    }

    /// Reaktion auf Spieler-Entscheidung.
    pub fn react_to_decision(&mut self, impact: f32) {
        self.disposition = (self.disposition + impact).clamp(-1.0, 1.0);
    }
}
