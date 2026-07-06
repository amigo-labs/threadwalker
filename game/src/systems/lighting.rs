// TODO(M3): Noch nicht verdrahtet – Lighting-Profile pro Welt (Kabinett
// nutzt aktuell ein eigenes einfaches Licht-Modell im Welt-Code).
use amigo_engine::prelude::*;

use crate::bessi::BessiForm;

/// Pro-Welt Lighting-Profil.
pub struct WorldLightingProfile {
    pub ambient: AmbientLight,
    pub static_lights: Vec<PointLight>,
}

/// Erstellt das Bessi-Licht basierend auf ihrer aktuellen Form.
pub fn bessi_light(form: &BessiForm, position: (f32, f32)) -> PointLight {
    match form {
        BessiForm::Spark => PointLight {
            position,
            color: Color::rgb(1.0, 0.75, 0.0), // Amber
            intensity: 0.3,
            radius: 40.0,
            falloff: 2.0,
        },
        BessiForm::Flame => PointLight {
            position,
            color: Color::rgb(1.0, 0.55, 0.0), // Orange
            intensity: 0.5,
            radius: 60.0,
            falloff: 2.0,
        },
        BessiForm::Wisp => PointLight {
            position,
            color: Color::rgb(0.0, 0.78, 1.0), // Cyan
            intensity: 0.7,
            radius: 80.0,
            falloff: 1.8,
        },
        BessiForm::Nova => PointLight {
            position,
            color: Color::rgb(1.0, 1.0, 1.0), // White
            intensity: 1.0,
            radius: 120.0,
            falloff: 1.5,
        },
    }
}

// --- Welt-Lighting-Presets ---

pub fn rostgarten_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(1.0, 0.7, 0.3), // Warm Kupfer
            intensity: 0.4,
        },
        static_lights: vec![PointLight {
            position: (120.0, 80.0),
            color: Color::rgb(1.0, 0.39, 0.08),
            intensity: 0.8,
            radius: 50.0,
            falloff: 2.0,
        }],
    }
}

pub fn knochenhain_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.5, 0.5, 0.8), // Kalt Mond
            intensity: 0.2,
        },
        static_lights: vec![PointLight {
            position: (200.0, 150.0),
            color: Color::rgb(1.0, 0.63, 0.2),
            intensity: 0.9,
            radius: 45.0,
            falloff: 2.2,
        }],
    }
}

pub fn kabinett_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.2, 0.15, 0.1), // Dunkel
            intensity: 0.15,
        },
        static_lights: vec![
            PointLight {
                position: (80.0, 60.0),
                color: Color::rgb(1.0, 0.78, 0.39),
                intensity: 0.5,
                radius: 30.0,
                falloff: 2.5,
            },
            PointLight {
                position: (200.0, 120.0),
                color: Color::rgb(1.0, 0.75, 0.35),
                intensity: 0.4,
                radius: 25.0,
                falloff: 2.5,
            },
        ],
    }
}

pub fn meer_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.2, 0.4, 0.5), // Blau-Grün
            intensity: 0.3,
        },
        static_lights: vec![PointLight {
            position: (150.0, 90.0),
            color: Color::rgb(1.0, 0.86, 0.47),
            intensity: 0.6,
            radius: 35.0,
            falloff: 2.0,
        }],
    }
}

pub fn sporenwolke_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.08, 0.2, 0.16), // Dunkles Grün
            intensity: 0.15,
        },
        static_lights: vec![PointLight {
            position: (100.0, 100.0),
            color: Color::rgb(0.39, 1.0, 0.71),
            intensity: 0.4,
            radius: 40.0,
            falloff: 1.8,
        }],
    }
}

pub fn glaszeit_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.71, 0.71, 0.78), // Kalt, entsättigt
            intensity: 0.5,
        },
        static_lights: Vec::new(),
    }
}

pub fn frequenz_lighting() -> WorldLightingProfile {
    WorldLightingProfile {
        ambient: AmbientLight {
            color: Color::rgb(0.12, 0.04, 0.2), // Dunkles Violett
            intensity: 0.2,
        },
        static_lights: Vec::new(), // Dynamisch per Beat
    }
}
