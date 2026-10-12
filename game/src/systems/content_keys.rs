//! Keys der Übersetzungsschicht für Inhalte (`assets/locale/content.en.ron`).
//!
//! Deutsche Inhaltstexte bleiben Quelle in den Datendateien; diese Funktionen
//! bilden die Keys, unter denen `GameLocale::content` die Übersetzung sucht.
//! Code und Konsistenztests nutzen dieselben Funktionen.

pub fn world_name(id: &str) -> String {
    format!("world.{id}.name")
}

pub fn world_subtitle(id: &str) -> String {
    format!("world.{id}.subtitle")
}

pub fn item_name(id: &str) -> String {
    format!("item.{id}.name")
}

pub fn item_description(id: &str) -> String {
    format!("item.{id}.description")
}

pub fn journal_title(id: &str) -> String {
    format!("journal.{id}.title")
}

pub fn journal_text(id: &str) -> String {
    format!("journal.{id}.text")
}

pub fn achievement_name(id: &str) -> String {
    format!("achievement.{id}.name")
}

pub fn dialog_text(node: &str) -> String {
    format!("dialog.{node}.text")
}

pub fn dialog_speaker(node: &str) -> String {
    format!("dialog.{node}.speaker")
}

pub fn dialog_choice(node: &str, index: usize) -> String {
    format!("dialog.{node}.choice.{index}")
}
