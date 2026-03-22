use serde::{Deserialize, Serialize};

/// Die drei Akte der Threadwalker-Geschichte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    One,   // Erwachen, erste Welten
    Two,   // Wahrheit über den Arm
    Three, // Das Archiv, Konfrontation
}
