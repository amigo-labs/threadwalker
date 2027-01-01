//! Einstellungen des Geräts (Spec `eingabe-einstellungen`): Sprache,
//! Lautstärken und umbelegte Tasten. Sie liegen in einer eigenen Datei
//! `settings.ron` neben den Spielständen und gehören nicht zum Spielstand.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use amigo_engine::amigo_input::action_map::{key_from_name, key_name, named_keys};
use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::input::{self, act};
use crate::systems::localization::GameLocale;

/// Name der Datei neben dem Ordner der Spielstände.
pub const SETTINGS_FILE: &str = "settings.ron";
/// Ein Schritt der Lautstärke-Regler in Prozentpunkten.
pub const VOLUME_STEP: u8 = 10;
const VOLUME_MAX: u8 = 100;
const LANGUAGES: [&str; 2] = ["de", "en"];

/// Was `settings.ron` trägt. Fehlende Felder nehmen den Standardwert.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: String,
    /// Lautstärken in Prozent, 0 bis 100.
    pub master: u8,
    pub music: u8,
    pub sfx: u8,
    /// Umbelegte Aktionen: Name der Aktion → ihre Tasten. Was hier fehlt,
    /// gilt wie in `assets/input.ron`.
    pub keys: BTreeMap<String, Vec<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: LANGUAGES[0].to_string(),
            master: VOLUME_MAX,
            music: 70,
            sfx: VOLUME_MAX,
            keys: BTreeMap::new(),
        }
    }
}

/// Die Aktionen, die sich in den Einstellungen umbelegen lassen.
pub fn rebindable_actions() -> Vec<String> {
    input::action_defs()
        .into_iter()
        .filter(|d| d.rebind)
        .map(|d| d.name)
        .collect()
}

/// Wo `settings.ron` liegt, wenn die Spielstände in `save_dir` liegen.
pub fn file_beside(save_dir: &Path) -> PathBuf {
    save_dir.parent().unwrap_or(save_dir).join(SETTINGS_FILE)
}

impl Settings {
    /// Liest die Einstellungen. Eine fehlende Datei ergibt still die
    /// Standardwerte, eine unlesbare meldet es und ergibt sie auch.
    pub fn load(path: &Path) -> Self {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("{} nicht lesbar ({e}), Standardwerte", path.display());
                }
                return Self::default();
            }
        };
        match ron::from_str::<Settings>(&text) {
            Ok(settings) => settings.sanitized(),
            Err(e) => {
                eprintln!("{} unbrauchbar ({e}), Standardwerte", path.display());
                Self::default()
            }
        }
    }

    /// Ersetzt, was das Spiel nicht kennt, durch den Standard: unbekannte
    /// Sprache, zu laute Regler, unbekannte Aktionen und Tastennamen.
    pub fn sanitized(mut self) -> Self {
        if !LANGUAGES.contains(&self.language.as_str()) {
            self.language = LANGUAGES[0].to_string();
        }
        self.master = self.master.min(VOLUME_MAX);
        self.music = self.music.min(VOLUME_MAX);
        self.sfx = self.sfx.min(VOLUME_MAX);
        let known = rebindable_actions();
        self.keys.retain(|action, keys| {
            keys.retain(|key| key_from_name(key).is_some());
            known.contains(action) && !keys.is_empty()
        });
        self
    }

    /// Schreibt die Einstellungen; legt den Ordner an, wenn er fehlt.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Stellt Sprache, Lautstärken und Belegung im laufenden Spiel ein.
    pub fn apply(&self, ctx: &mut GameContext, locale: &mut GameLocale) {
        locale.set_locale(&self.language);
        ctx.audio
            .set_master_volume(fraction(self.master), Fade::NONE);
        ctx.audio
            .set_bus_volume(Bus::Music, fraction(self.music), Fade::NONE);
        ctx.audio
            .set_bus_volume(Bus::Sfx, fraction(self.sfx), Fade::NONE);
        let mut bindings = input::default_bindings();
        for (action, keys) in &self.keys {
            input::set_keys(&mut bindings, action, keys);
        }
        ctx.bindings = bindings;
    }
}

fn fraction(percent: u8) -> f32 {
    f32::from(percent.min(VOLUME_MAX)) / f32::from(VOLUME_MAX)
}

/// Eine Zeile des Einstellungsmenüs.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Language,
    Master,
    Music,
    Sfx,
    /// Eine umbelegbare Aktion.
    Key(String),
    Reset,
}

/// Das Einstellungsmenü. Es baut seine Anzeige jeden Tick neu mit `ctx.ui`
/// (Bildschirmraum, die Engine zeichnet sie über allem).
#[derive(Debug, Clone)]
pub struct SettingsMenu {
    open: bool,
    selected: usize,
    /// Wartet auf die Taste für die gewählte Aktion.
    capturing: bool,
    rows: Vec<Row>,
}

impl Default for SettingsMenu {
    fn default() -> Self {
        Self::new()
    }
}

// Anordnung im Bildschirmraum (640×360).
const PANEL: Rect = Rect {
    x: 120.0,
    y: 12.0,
    w: 400.0,
    h: 336.0,
};
const LABEL_X: f32 = 144.0;
const VALUE_X: f32 = 360.0;
const TITLE_Y: f32 = 22.0;
const ROWS_Y: f32 = 42.0;
const ROW_H: f32 = 11.0;
const BAR_W: f32 = 100.0;
const HINT_Y: f32 = 334.0;

impl SettingsMenu {
    pub fn new() -> Self {
        let mut rows = vec![Row::Language, Row::Master, Row::Music, Row::Sfx];
        rows.extend(rebindable_actions().into_iter().map(Row::Key));
        rows.push(Row::Reset);
        Self {
            open: false,
            selected: 0,
            capturing: false,
            rows,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Wartet das Menü gerade auf eine Taste?
    pub fn is_capturing(&self) -> bool {
        self.capturing
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected_row(&self) -> &Row {
        // `selected` bleibt unter `rows.len()`, und `rows` endet immer auf
        // `Reset`; der Rückfall ist nur für den Typ da.
        self.rows.get(self.selected).unwrap_or(&Row::Reset)
    }

    pub fn open(&mut self) {
        self.open = true;
        self.selected = 0;
        self.capturing = false;
    }

    /// Ein Tick des offenen Menüs: Eingabe verarbeiten, Einstellungen
    /// anwenden, Anzeige bauen. Gibt zurück, ob sich eine Einstellung
    /// geändert hat (dann speichert der Aufrufer).
    pub fn update(
        &mut self,
        ctx: &mut GameContext,
        settings: &mut Settings,
        locale: &mut GameLocale,
    ) -> bool {
        let changed = if self.capturing {
            self.capture(ctx, settings)
        } else {
            self.navigate(ctx, settings)
        };
        if changed {
            settings.apply(ctx, locale);
        }
        if self.open {
            self.build(ctx, settings, locale);
        }
        changed
    }

    /// Nimmt die nächste gedrückte Taste für die gewählte Aktion. Hier wird
    /// die Taste selbst gelesen, nicht eine Aktion: Gesucht ist ja die Taste.
    fn capture(&mut self, ctx: &GameContext, settings: &mut Settings) -> bool {
        // `cancel` ist nicht umbelegbar: Escape oder Ost am Gamepad.
        if input::pressed(ctx, act::CANCEL) {
            self.capturing = false;
            return false;
        }
        let Some(name) = named_keys()
            .find(|&key| ctx.input.pressed(key))
            .and_then(short_key_name)
        else {
            return false;
        };
        self.capturing = false;
        let Row::Key(action) = self.selected_row().clone() else {
            return false;
        };
        settings.keys.insert(action, vec![name]);
        true
    }

    fn navigate(&mut self, ctx: &GameContext, settings: &mut Settings) -> bool {
        if input::pressed(ctx, act::CANCEL) {
            self.open = false;
            return false;
        }
        let left = input::pressed(ctx, act::LEFT);
        let right = input::pressed(ctx, act::RIGHT);
        let confirm = input::pressed(ctx, act::CONFIRM);
        // Vor allem anderen: Liegt `confirm` auf einer Pfeiltaste oder auf der
        // Taste, die das Menü schließt, käme sonst niemand mehr zurück.
        if confirm && *self.selected_row() == Row::Reset && !settings.keys.is_empty() {
            settings.keys.clear();
            return true;
        }
        let count = self.rows.len();
        if input::pressed(ctx, act::UP) {
            self.selected = (self.selected + count - 1) % count;
            return false;
        }
        if input::pressed(ctx, act::DOWN) {
            self.selected = (self.selected + 1) % count;
            return false;
        }
        if input::pressed(ctx, act::SETTINGS) && !(left || right || confirm) {
            self.open = false;
            return false;
        }
        match self.selected_row().clone() {
            Row::Language if left || right || confirm => {
                let at = LANGUAGES
                    .iter()
                    .position(|l| *l == settings.language)
                    .unwrap_or(0);
                settings.language = LANGUAGES[(at + 1) % LANGUAGES.len()].to_string();
                true
            }
            Row::Master => step(&mut settings.master, left, right),
            Row::Music => step(&mut settings.music, left, right),
            Row::Sfx => step(&mut settings.sfx, left, right),
            Row::Key(_) if confirm => {
                self.capturing = true;
                false
            }
            _ => false,
        }
    }

    fn build(&self, ctx: &mut GameContext, settings: &Settings, locale: &GameLocale) {
        let dim = Color::new(0.6, 0.6, 0.7, 1.0);
        let accent = Color::new(0.95, 0.8, 0.35, 1.0);
        let screen = Rect::new(0.0, 0.0, crate::SCREEN_W, crate::SCREEN_H);
        ctx.ui.filled_rect(screen, Color::new(0.0, 0.0, 0.0, 0.85));
        ctx.ui.panel(PANEL, Color::new(0.05, 0.05, 0.1, 1.0));
        ctx.ui.pixel_text(
            &locale.get("settings_title"),
            LABEL_X,
            TITLE_Y,
            Color::WHITE,
        );

        for (i, row) in self.rows.iter().enumerate() {
            let y = ROWS_Y + i as f32 * ROW_H;
            let chosen = i == self.selected;
            let color = if chosen { accent } else { Color::WHITE };
            if chosen {
                ctx.ui.pixel_text(">", LABEL_X - 10.0, y, accent);
            }
            let (label, value) = match row {
                Row::Language => (
                    locale.get("settings_language"),
                    settings.language.to_uppercase(),
                ),
                Row::Master => (locale.get("settings_master"), percent(settings.master)),
                Row::Music => (locale.get("settings_music"), percent(settings.music)),
                Row::Sfx => (locale.get("settings_sfx"), percent(settings.sfx)),
                Row::Key(action) => (
                    locale.get(&action_label_key(action)),
                    if chosen && self.capturing {
                        locale.get("settings_press_key")
                    } else {
                        input::keys_of(&ctx.bindings, action).join(", ")
                    },
                ),
                Row::Reset => (locale.get("settings_reset"), String::new()),
            };
            ctx.ui.pixel_text(&label, LABEL_X, y, color);
            let volume = match row {
                Row::Master => Some(settings.master),
                Row::Music => Some(settings.music),
                Row::Sfx => Some(settings.sfx),
                _ => None,
            };
            if let Some(volume) = volume {
                let bar = Rect::new(VALUE_X, y, BAR_W, 7.0);
                ctx.ui.progress_bar(bar, fraction(volume), color);
                ctx.ui.pixel_text(&value, VALUE_X + BAR_W + 8.0, y, color);
            } else {
                ctx.ui.pixel_text(&value, VALUE_X, y, color);
            }
        }
        ctx.ui
            .pixel_text(&locale.get("settings_hint"), LABEL_X, HINT_Y, dim);
    }
}

/// Der Name einer Taste, wie `assets/input.ron` ihn schreibt: Die Engine
/// nennt Buchstaben und Ziffern "KeyW" und "Digit1", versteht aber auch
/// "W" und "1".
fn short_key_name(key: KeyCode) -> Option<String> {
    let name = key_name(key)?;
    let short = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .filter(|rest| key_from_name(rest) == Some(key));
    Some(short.unwrap_or(name).to_string())
}

/// Der Locale-Key für den Namen einer Aktion im Menü.
pub fn action_label_key(action: &str) -> String {
    format!("action_{action}")
}

fn percent(volume: u8) -> String {
    format!("{volume} %")
}

/// Dreht einen Regler um einen Schritt; `true`, wenn er sich bewegt hat.
fn step(volume: &mut u8, down: bool, up: bool) -> bool {
    let before = *volume;
    if down {
        *volume = volume.saturating_sub(VOLUME_STEP);
    }
    if up {
        *volume = (*volume + VOLUME_STEP).min(VOLUME_MAX);
    }
    *volume != before
}
