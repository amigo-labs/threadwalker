// TODO(M3/M4): Noch nicht verdrahtet – PostFx-Profile pro Welt und
// Arm-Distortion (arm_progression.ron liefert die Werte bereits).
// Benoetigt Anbindung an die Engine-Post-Processing-Pipeline.
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::arm::ArmState;

/// Pro-Welt Post-Processing Profil.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldPostFxProfile {
    pub world_id: String,
    pub effects: Vec<PostEffect>,
}

/// Verwaltet Post-Processing-Effekte basierend auf Welt + Arm-Zustand + Destabilisierung.
pub struct PostFxManager {
    /// Basis-Effekte der aktuellen Welt.
    world_effects: Vec<PostEffect>,
    /// Zusätzliche Verzerrung durch Arm-Wachstum und Rewind-Destabilisierung.
    distortion_ca: f32,
    distortion_vignette: f32,
}

impl Default for PostFxManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PostFxManager {
    pub fn new() -> Self {
        Self {
            world_effects: Vec::new(),
            distortion_ca: 0.0,
            distortion_vignette: 0.0,
        }
    }

    /// Setzt die Basis-Effekte für eine Welt.
    pub fn set_world_profile(&mut self, effects: Vec<PostEffect>) {
        self.world_effects = effects;
    }

    /// Aktualisiert die Arm-Verzerrung (ArmState → ChromaticAberration).
    pub fn update_arm_distortion(&mut self, arm_state: &ArmState, destabilization: f32) {
        self.distortion_ca = arm_distortion_ca(arm_state) + destabilization * 3.0;
        self.distortion_vignette = destabilization * 0.4;
    }

    /// Baut den finalen Effekt-Stack (Welt + Verzerrung).
    pub fn build_effects(&self) -> Vec<PostEffect> {
        let mut effects = self.world_effects.clone();

        // Arm-/Destabilisierungs-Verzerrung on top
        if self.distortion_ca > 0.1 {
            effects.push(PostEffect::ChromaticAberration {
                offset: self.distortion_ca,
            });
        }
        if self.distortion_vignette > 0.05 {
            effects.push(PostEffect::Vignette {
                intensity: self.distortion_vignette,
                smoothness: 0.5,
            });
        }

        effects
    }
}

/// ArmState → ChromaticAberration-Offset.
fn arm_distortion_ca(arm: &ArmState) -> f32 {
    match arm {
        ArmState::Elbow => 0.0,
        ArmState::Shoulder => 0.5,
        ArmState::Chest => 1.0,
        ArmState::Half => 2.0,
        ArmState::Full => 4.0,
        ArmState::Resolved => 0.0, // Geheimes Ende: Arm wird still
    }
}

// --- Welt-Profile ---

pub fn glaszeit_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::Vignette {
            intensity: 0.6,
            smoothness: 0.8,
        },
        PostEffect::ColorGrading {
            brightness: 1.0,
            contrast: 1.1,
            saturation: 0.6,
        },
    ]
}

pub fn frequenz_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::Bloom {
            threshold: 0.3,
            intensity: 1.5,
        },
        PostEffect::ChromaticAberration { offset: 2.0 },
    ]
}

pub fn knochenhain_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::Vignette {
            intensity: 0.8,
            smoothness: 0.4,
        },
        PostEffect::ColorGrading {
            brightness: 0.8,
            contrast: 1.2,
            saturation: 0.7,
        },
    ]
}

pub fn inverse_meridian_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::CrtFilter {
            scanline_intensity: 0.5,
            curvature: 0.3,
        },
        PostEffect::ColorGrading {
            brightness: 1.0,
            contrast: 1.0,
            saturation: -1.0,
        },
    ]
}

pub fn rostgarten_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::Bloom {
            threshold: 0.5,
            intensity: 0.8,
        },
        PostEffect::ColorGrading {
            brightness: 1.05,
            contrast: 1.05,
            saturation: 0.9,
        },
    ]
}

pub fn meer_profile() -> Vec<PostEffect> {
    vec![
        PostEffect::Vignette {
            intensity: 0.4,
            smoothness: 0.6,
        },
        PostEffect::ColorGrading {
            brightness: 0.9,
            contrast: 1.1,
            saturation: 0.85,
        },
    ]
}
