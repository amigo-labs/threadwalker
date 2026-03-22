use amigo_engine::amigo_core::localization::{LocaleId, LocaleManager};
use std::path::Path;

/// Game-Layer Localization-Wrapper.
///
/// Kapselt den Engine `LocaleManager` mit Game-spezifischen Defaults:
/// - Deutsch als Hauptsprache, Englisch als Fallback.
/// - Germanische Plural-Regeln für Deutsch.
/// - Alle Texte über `get()`, nie hardcoded.
pub struct GameLocale {
    pub manager: LocaleManager,
}

impl GameLocale {
    /// Erstellt den Locale-Manager mit Deutsch als Default.
    pub fn new() -> Self {
        Self {
            manager: LocaleManager::new(LocaleId::new("de")),
        }
    }

    /// Lädt Locale-Dateien aus dem Assets-Verzeichnis.
    /// Erwartet: `assets/locale/de.ron`, `assets/locale/en.ron`.
    pub fn load_locales(&mut self, base_path: &str) {
        let de_path = format!("{}/de.ron", base_path);
        let en_path = format!("{}/en.ron", base_path);

        let _ = self
            .manager
            .load_locale(LocaleId::new("de"), Path::new(&de_path));
        let _ = self
            .manager
            .load_locale(LocaleId::new("en"), Path::new(&en_path));
    }

    /// Kurzform: Text per Key holen.
    pub fn get(&self, key: &str) -> String {
        self.manager.t(key)
    }

    /// Text mit Variablen-Interpolation.
    pub fn get_fmt(&self, key: &str, vars: &[(&str, &str)]) -> String {
        self.manager.t_fmt(key, vars)
    }

    /// Plural-Form (z.B. "3 Kristalle").
    pub fn get_plural(&self, key: &str, count: u32) -> String {
        self.manager.t_plural(key, count)
    }

    /// Sprache wechseln (z.B. aus dem Pause-Menü).
    pub fn set_locale(&mut self, locale: &str) {
        let _ = self.manager.set_locale(LocaleId::new(locale));
    }

    /// Aktuelle Sprache.
    pub fn current_locale(&self) -> String {
        self.manager.get_locale().as_str().to_string()
    }
}
