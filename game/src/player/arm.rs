use serde::{Deserialize, Serialize};

/// Zustand des mechanischen Arms – wächst über die Story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
        matches!(
            self,
            ArmState::Chest | ArmState::Half | ArmState::Full | ArmState::Resolved
        )
    }

    fn from_ron_name(name: &str) -> Option<ArmState> {
        Some(match name {
            "Elbow" => ArmState::Elbow,
            "Shoulder" => ArmState::Shoulder,
            "Chest" => ArmState::Chest,
            "Half" => ArmState::Half,
            "Full" => ArmState::Full,
            "Resolved" => ArmState::Resolved,
            _ => return None,
        })
    }

    /// Ordnungsindex zum Vergleichen von Stufen (Resolved zählt als höchste).
    pub fn order(&self) -> u8 {
        match self {
            ArmState::Elbow => 0,
            ArmState::Shoulder => 1,
            ArmState::Chest => 2,
            ArmState::Half => 3,
            ArmState::Full => 4,
            ArmState::Resolved => 5,
        }
    }
}

// ---------------------------------------------------------------------------
// Arm-Progression (geladen aus assets/data/arm_progression.ron)
// ---------------------------------------------------------------------------

/// Eine Stufe des Arm-Stufenplans.
#[derive(Debug, Clone, Deserialize)]
pub struct ArmStageDef {
    pub state: String,
    /// Welt-Bereich, z.B. "1-3", "13" – oder nicht-numerisch ("Ending B").
    pub worlds: String,
    pub act: String,
    pub visual_description: String,
    pub abilities: Vec<String>,
    pub memory_loss: Vec<String>,
    pub narrative_notes: String,
    pub saturation: f32,
    pub chromatic_aberration: f32,
    pub ui_glitch_chance: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArmProgressionData {
    pub stages: Vec<ArmStageDef>,
}

/// Datengetriebener Stufenplan: mappt Spielfortschritt auf ArmState.
pub struct ArmProgression {
    pub stages: Vec<ArmStageDef>,
}

impl ArmProgression {
    pub fn load_embedded() -> Self {
        let ron_str = include_str!("../../../assets/data/arm_progression.ron");
        let data: ArmProgressionData = ron::from_str(ron_str)
            .expect("arm_progression.ron ist kein gültiges RON (ArmProgressionData)");
        Self {
            stages: data.stages,
        }
    }

    /// ArmState für den aktuellen Fortschritt: Der Arm wächst beim Betreten
    /// des jeweiligen Welt-Bogens, d.h. nach `completed` Abschlüssen gilt der
    /// Bereich, der Welt `completed + 1` enthält. Nicht-numerische Bereiche
    /// ("Ending B") werden ignoriert – `Resolved` wird nur über das Ende
    /// erreicht, nie über den Zähler.
    pub fn stage_for_completed(&self, completed: usize) -> ArmState {
        let next_world = completed as u32 + 1;
        let mut best = ArmState::Elbow;
        for stage in &self.stages {
            let Some(state) = ArmState::from_ron_name(&stage.state) else {
                continue;
            };
            let Some((min, _max)) = parse_world_range(&stage.worlds) else {
                continue;
            };
            if next_world >= min && state.order() > best.order() && state != ArmState::Resolved {
                best = state;
            }
        }
        best
    }

    /// Stufen-Definition für einen ArmState (für Effektwerte/Beschreibung).
    pub fn stage_def(&self, state: ArmState) -> Option<&ArmStageDef> {
        self.stages
            .iter()
            .find(|s| ArmState::from_ron_name(&s.state) == Some(state))
    }
}

/// Parst "1-3" → (1, 3) bzw. "13" → (13, 13). Nicht-numerisch → None.
fn parse_world_range(range: &str) -> Option<(u32, u32)> {
    let range = range.trim();
    if let Some((a, b)) = range.split_once('-') {
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    } else {
        let v: u32 = range.parse().ok()?;
        Some((v, v))
    }
}
