use amigo_engine::amigo_core::localization::{LocaleId, LocaleManager, StringEntry};
use rustc_hash::FxHashMap;
use std::collections::HashMap;
use std::path::Path;

/// Game-Layer Localization-Wrapper.
///
/// Kapselt den Engine `LocaleManager` mit Game-spezifischen Defaults:
/// - Deutsch als Hauptsprache und Fallback (`LocaleManager::new("de")`):
///   fehlt ein Key in en.ron, erscheint der deutsche Text. Die Key-Parität
///   sichert `locale_files_have_identical_key_sets` in tests/consistency.rs.
/// - Germanische Plural-Regeln für Deutsch.
/// - Alle Texte über `get()`, nie hardcoded.
pub struct GameLocale {
    pub manager: LocaleManager,
    /// Englische Übersetzungen der Inhalte (Welten, Items, Journal,
    /// Achievements, Dialoge). Keys aus `systems::content_keys`.
    content_en: HashMap<String, String>,
}

impl Default for GameLocale {
    fn default() -> Self {
        Self::new()
    }
}

impl GameLocale {
    /// Erstellt den Locale-Manager mit Deutsch als Default.
    pub fn new() -> Self {
        Self {
            manager: LocaleManager::new(LocaleId::new("de")),
            content_en: HashMap::new(),
        }
    }

    /// Lädt die eingebetteten Locale-Tabellen (de + en).
    pub fn load_embedded() -> Self {
        let mut this = Self::new();
        let de: FxHashMap<String, StringEntry> =
            ron::from_str(include_str!("../../../assets/locale/de.ron"))
                .expect("locale/de.ron ist kein gültiges RON (String -> StringEntry)");
        let en: FxHashMap<String, StringEntry> =
            ron::from_str(include_str!("../../../assets/locale/en.ron"))
                .expect("locale/en.ron ist kein gültiges RON (String -> StringEntry)");
        this.manager.insert_table(LocaleId::new("de"), de);
        this.manager.insert_table(LocaleId::new("en"), en);
        this.content_en = Self::embedded_content_en();
        this
    }

    /// Eingebettete Inhaltsübersetzungen (Englisch).
    pub fn embedded_content_en() -> HashMap<String, String> {
        ron::from_str(include_str!("../../../assets/locale/content.en.ron"))
            .expect("locale/content.en.ron ist kein gültiges RON (String -> String)")
    }

    /// Inhaltstext in der aktiven Sprache. Deutsch ist die Quelle in den
    /// Datendateien (`source`); andere Sprachen kommen aus der
    /// Übersetzungsschicht, fehlt eine Übersetzung, erscheint die Quelle.
    pub fn content(&self, key: &str, source: &str) -> String {
        if self.current_locale() == "de" {
            return source.to_string();
        }
        self.content_en
            .get(key)
            .cloned()
            .unwrap_or_else(|| source.to_string())
    }

    /// Wechselt zyklisch zwischen den verfügbaren Sprachen (de ↔ en).
    pub fn toggle_language(&mut self) {
        let next = if self.current_locale() == "de" {
            "en"
        } else {
            "de"
        };
        self.set_locale(next);
    }

    /// Lädt Locale-Dateien aus dem Assets-Verzeichnis (Dev/Hot-Reload).
    /// Erwartet: `assets/locale/de.ron`, `assets/locale/en.ron`.
    #[allow(dead_code)] // TODO: für Hot-Reload im Dev-Modus vorgesehen.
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
