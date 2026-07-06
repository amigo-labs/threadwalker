// TODO(M3): Noch nicht verdrahtet – Spatial-Audio-Presets für Meer,
// Sporenwolke und Frequenz. Anbindung folgt mit diesen Welten.
use amigo_engine::amigo_audio::spatial::{
    AttenuationModel, SpatialAudioSystem, SpatialEmitter, SpatialListener,
};
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Statische Klangquelle in einer Welt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmbientSource {
    pub position: (f32, f32),
    pub sound_id: String,
    pub max_distance: f32,
    pub looping: bool,
    pub gain: f32,
}

/// Pro-Welt Audio-Konfiguration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldAudioConfig {
    /// Statische Ambient-Quellen (Wasser, Maschinen, Pilze, etc.).
    pub ambient_sources: Vec<AmbientSource>,
    /// Attenuation-Modell für die Welt.
    pub attenuation: AttenuationConfig,
    /// Hörreichweite (halbe Viewport-Breite in Pixeln).
    pub listener_viewport_half: f32,
}

/// Serialisierbare Attenuation-Config (Engine's AttenuationModel nutzt Fix-Typen).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttenuationConfig {
    Linear,
    InverseSquare { ref_distance: f32 },
}

impl AttenuationConfig {
    pub fn to_engine_model(&self) -> AttenuationModel {
        match self {
            AttenuationConfig::Linear => AttenuationModel::Linear,
            AttenuationConfig::InverseSquare { ref_distance } => {
                AttenuationModel::InverseSquare {
                    ref_distance: Fix::from_num(*ref_distance),
                }
            }
        }
    }
}

impl Default for WorldAudioConfig {
    fn default() -> Self {
        Self {
            ambient_sources: Vec::new(),
            attenuation: AttenuationConfig::Linear,
            listener_viewport_half: 240.0,
        }
    }
}

/// Welt-Spatial-Audio-State zur Laufzeit.
pub struct WorldSpatialAudio {
    pub config: WorldAudioConfig,
    pub system: SpatialAudioSystem,
    pub listener: SpatialListener,
}

impl WorldSpatialAudio {
    pub fn new(config: WorldAudioConfig) -> Self {
        let listener = SpatialListener::from_camera_params(
            0.0,
            0.0,
            config.listener_viewport_half * 2.0,
        );
        Self {
            config,
            system: SpatialAudioSystem::new(),
            listener,
        }
    }

    /// Listener-Position aktualisieren (Spieler-Position).
    pub fn update_listener(&mut self, x: f32, y: f32) {
        self.listener = SpatialListener::from_camera_params(
            x,
            y,
            self.config.listener_viewport_half * 2.0,
        );
    }

    /// Erstellt einen SpatialEmitter aus einer AmbientSource.
    pub fn emitter_for_source(&self, source: &AmbientSource) -> SpatialEmitter {
        SpatialEmitter {
            position: SimVec2::new(
                Fix::from_num(source.position.0),
                Fix::from_num(source.position.1),
            ),
            max_distance: Fix::from_num(source.max_distance),
            attenuation: self.config.attenuation.to_engine_model(),
            gain: source.gain,
            ..SpatialEmitter::default()
        }
    }
}

// --- Welt-spezifische Presets ---

/// Meer (Stealth): Wasser, Wachen-Schritte, Echo.
pub fn meer_audio_config() -> WorldAudioConfig {
    WorldAudioConfig {
        ambient_sources: vec![AmbientSource {
            position: (0.0, 0.0),
            sound_id: "sfx_water_ambient".into(),
            max_distance: 200.0,
            looping: true,
            gain: 0.6,
        }],
        attenuation: AttenuationConfig::InverseSquare {
            ref_distance: 30.0,
        },
        listener_viewport_half: 240.0,
    }
}

/// Sporenwolke: Biolumineszenz-Pilze summen.
pub fn sporenwolke_audio_config() -> WorldAudioConfig {
    WorldAudioConfig {
        ambient_sources: vec![AmbientSource {
            position: (0.0, 0.0),
            sound_id: "sfx_spore_hum".into(),
            max_distance: 100.0,
            looping: true,
            gain: 0.4,
        }],
        attenuation: AttenuationConfig::InverseSquare {
            ref_distance: 20.0,
        },
        listener_viewport_half: 200.0,
    }
}

/// Frequenz: Instrumente aus verschiedenen Richtungen.
pub fn frequenz_audio_config() -> WorldAudioConfig {
    WorldAudioConfig {
        ambient_sources: Vec::new(), // Dynamisch pro Beat
        attenuation: AttenuationConfig::Linear,
        listener_viewport_half: 240.0,
    }
}
