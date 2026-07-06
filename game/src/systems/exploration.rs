// TODO(M3): Noch nicht verdrahtet – Fog-of-War-Kern für die Overworld-Welten
// (Sporenwolke, Knochenhain, Meer). Wird mit dem Engine-Cluster "Overworld"
// angebunden (scope-vertical-slice-plan.md §4).
use amigo_engine::amigo_core::fog_of_war::{update_visibility, FogOfWarGrid, TileVisibility};
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::arm::ArmState;

/// Pro-Welt Explorations-Konfiguration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationConfig {
    pub fog_enabled: bool,
    pub grid_width: u32,
    pub grid_height: u32,
    /// Basis-Sichtradius in Tiles um den Spieler.
    pub reveal_radius: u32,
    /// Extra-Radius durch Arm-Upgrades.
    pub arm_bonus_radius: u32,
    /// Erkundete Tiles bleiben dauerhaft sichtbar.
    pub persist_explored: bool,
}

impl Default for ExplorationConfig {
    fn default() -> Self {
        Self {
            fog_enabled: true,
            grid_width: 60,
            grid_height: 34,
            reveal_radius: 4,
            arm_bonus_radius: 1,
            persist_explored: true,
        }
    }
}

/// Metroidvania-Gate: Blockiert Bereiche bis Bedingungen erfüllt sind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GateRequirement {
    /// Mindest-Arm-Level.
    ArmState(ArmState),
    /// Bestimmtes Cross-World-Item nötig.
    CrossWorldItem(String),
    /// Story-Flag muss gesetzt sein.
    StoryFlag(String),
}

/// Metroidvania-Gate an einer bestimmten Tile-Position.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gate {
    pub position: (u32, u32),
    pub requirement: GateRequirement,
}

/// Welt-Exploration-State mit Fog of War und Gates.
pub struct WorldExploration {
    pub config: ExplorationConfig,
    pub fog: FogOfWarGrid,
    pub gates: Vec<Gate>,
}

impl WorldExploration {
    pub fn new(config: ExplorationConfig, gates: Vec<Gate>) -> Self {
        let fog = FogOfWarGrid::new(config.grid_width, config.grid_height);
        Self { config, fog, gates }
    }

    /// Aktualisiert die Sichtbarkeit basierend auf Spieler-Position und Arm-State.
    pub fn update_visibility(
        &mut self,
        player_tile_x: i32,
        player_tile_y: i32,
        arm_state: &ArmState,
    ) {
        if !self.config.fog_enabled {
            return;
        }

        let bonus = if arm_state.has_thread_sense() {
            self.config.arm_bonus_radius
        } else {
            0
        };
        let radius = self.config.reveal_radius + bonus;
        let observer = IVec2::new(player_tile_x, player_tile_y);

        update_visibility(observer, radius, &mut self.fog);
    }

    /// Prüft ob ein Gate passierbar ist.
    pub fn can_pass_gate(
        &self,
        gate: &Gate,
        arm_state: &ArmState,
        items: &[String],
        flags: &std::collections::HashSet<String>,
    ) -> bool {
        match &gate.requirement {
            GateRequirement::ArmState(required) => {
                arm_progression_index(arm_state) >= arm_progression_index(required)
            }
            GateRequirement::CrossWorldItem(item_id) => items.contains(item_id),
            GateRequirement::StoryFlag(flag) => flags.contains(flag),
        }
    }

    /// Prüft ob ein Tile sichtbar ist (für Rendering und Gameplay).
    pub fn is_tile_visible(&self, x: i32, y: i32) -> bool {
        if !self.config.fog_enabled {
            return true;
        }
        self.fog.visibility_at(x, y) == TileVisibility::Visible
    }

    /// Prüft ob ein Tile bereits erkundet wurde.
    pub fn is_tile_explored(&self, x: i32, y: i32) -> bool {
        if !self.config.fog_enabled {
            return true;
        }
        matches!(
            self.fog.visibility_at(x, y),
            TileVisibility::Explored | TileVisibility::Visible
        )
    }
}

/// Hilfsfunktion: ArmState → numerischer Index für Vergleiche.
fn arm_progression_index(state: &ArmState) -> u8 {
    match state {
        ArmState::Elbow => 0,
        ArmState::Shoulder => 1,
        ArmState::Chest => 2,
        ArmState::Half => 3,
        ArmState::Full => 4,
        ArmState::Resolved => 5,
    }
}
