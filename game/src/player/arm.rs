use serde::{Deserialize, Serialize};

/// Zustand des mechanischen Arms – wächst über die Story.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmState {
    Elbow,    // Welt 1-3: bis zum Ellenbogen
    Shoulder, // Welt 4-6: bis zur Schulter
    Chest,    // Welt 7-9: über die Brust
    Half,     // Welt 10-12: halber Körper
    Full,     // Welt 13: fast vollständig
    Resolved, // Geheimes Ende: der Arm wird still
}

impl ArmState {
    /// Welche Fähigkeiten hat der Arm in diesem Zustand?
    pub fn has_thread_sense(&self) -> bool {
        true // Ab Elbow verfügbar
    }

    pub fn has_thread_grip(&self) -> bool {
        !matches!(self, ArmState::Elbow)
    }

    pub fn has_thread_cut(&self) -> bool {
        matches!(self, ArmState::Chest | ArmState::Half | ArmState::Full | ArmState::Resolved)
    }
}
