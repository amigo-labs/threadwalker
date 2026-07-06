use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Ein Eintrag in `assets/data/story_flags.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct FlagDefinition {
    pub id: String,
    pub description: String,
}

/// RON-Dateiformat.
#[derive(Debug, Clone, Deserialize)]
pub struct FlagsData {
    pub flags: Vec<FlagDefinition>,
}

/// Registry aller kanonischen Story-Flags.
///
/// Quelle: `assets/data/story_flags.ron`. Dient als Validierung gegen
/// Flag-Drift: Im Code gesetzte Flags müssen hier registriert sein
/// (Debug-Warnung bei unbekannten Flags, Konsistenz-Test in `tests`).
pub struct FlagRegistry {
    pub definitions: Vec<FlagDefinition>,
    known: HashSet<String>,
}

impl FlagRegistry {
    /// Lädt die Registry aus dem eingebetteten RON-String.
    pub fn load_embedded() -> Self {
        let ron_str = include_str!("../../../assets/data/story_flags.ron");
        let data: FlagsData =
            ron::from_str(ron_str).expect("story_flags.ron ist kein gültiges RON (FlagsData)");
        let known = data.flags.iter().map(|f| f.id.clone()).collect();
        Self {
            definitions: data.flags,
            known,
        }
    }

    /// Globale, einmal geladene Instanz.
    pub fn global() -> &'static FlagRegistry {
        static REGISTRY: OnceLock<FlagRegistry> = OnceLock::new();
        REGISTRY.get_or_init(FlagRegistry::load_embedded)
    }

    pub fn is_known(&self, flag: &str) -> bool {
        self.known.contains(flag)
    }

    /// Warnt (nur in Debug-Builds) wenn ein unregistriertes Flag gesetzt wird.
    pub fn warn_if_unknown(flag: &str) {
        #[cfg(debug_assertions)]
        if !Self::global().is_known(flag) {
            eprintln!(
                "[story_flags] Warnung: Flag '{}' ist nicht in story_flags.ron registriert",
                flag
            );
        }
        #[cfg(not(debug_assertions))]
        let _ = flag;
    }
}
