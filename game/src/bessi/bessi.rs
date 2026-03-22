use serde::{Deserialize, Serialize};

/// Bessi – Amigos Companion, eine flackernde Energie-Kreatur.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BessiState {
    pub form: BessiForm,
    pub mood: f32, // 0.0 = traurig, 1.0 = glücklich
    pub pulse_timer: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BessiForm {
    Spark,    // Anfangsform: kleiner Funke
    Flame,    // Nach Akt I: kleine Flamme
    Wisp,     // Nach Akt II: schwebendes Licht
    Nova,     // Finales Spiel: strahlend
}

impl Default for BessiState {
    fn default() -> Self {
        Self {
            form: BessiForm::Spark,
            mood: 0.5,
            pulse_timer: 0.0,
        }
    }
}
