use serde::{Deserialize, Serialize};

use crate::player::arm::ArmState;

/// Die drei Akte der Threadwalker-Geschichte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    One,   // Erwachen, erste Welten
    Two,   // Wahrheit über den Arm
    Three, // Das Archiv, Konfrontation
}

impl Act {
    /// Leitet den Akt aus der Arm-Stufe ab (arm_progression.ron:
    /// Elbow/Shoulder = Akt I, Chest = Akt II, Half/Full = Akt III).
    pub fn for_arm(arm: ArmState) -> Act {
        match arm {
            ArmState::Elbow | ArmState::Shoulder => Act::One,
            ArmState::Chest => Act::Two,
            ArmState::Half | ArmState::Full | ArmState::Resolved => Act::Three,
        }
    }
}
