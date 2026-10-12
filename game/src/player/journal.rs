use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashSet;

/// Orins Journal – Lore-Einträge, Sammelstücke, Notizen.
///
/// Im Spielstand stehen nur die IDs der entdeckten Einträge; Titel und Texte
/// kommen immer aus `with_default_entries`. Vorher lag das komplette Journal
/// samt Texten im Save – neue oder korrigierte Einträge erreichten
/// bestehende Spielstände nie.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
}

/// Gespeicherte Form (Save-Version 4+).
#[derive(Serialize, Deserialize)]
struct JournalSave {
    discovered: Vec<String>,
}

/// Lesbare Formen: neu (nur IDs) oder alt (komplette Einträge, Version ≤ 3).
#[derive(Deserialize)]
#[serde(untagged)]
enum JournalSaveCompat {
    Ids(JournalSave),
    Legacy { entries: Vec<JournalEntry> },
}

impl Serialize for Journal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut discovered: Vec<String> = self
            .entries
            .iter()
            .filter(|e| e.discovered)
            .map(|e| e.id.clone())
            .collect();
        discovered.sort();
        JournalSave { discovered }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Journal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ids: Vec<String> = match JournalSaveCompat::deserialize(deserializer)? {
            JournalSaveCompat::Ids(save) => save.discovered,
            JournalSaveCompat::Legacy { entries } => entries
                .into_iter()
                .filter(|e| e.discovered)
                .map(|e| e.id)
                .collect(),
        };
        let mut journal = Journal::with_default_entries();
        for id in &ids {
            journal.discover(id);
        }
        Ok(journal)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    pub title: String,
    pub text: String,
    pub category: JournalCategory,
    pub discovered: bool,
    /// Story-Flag, das diesen Eintrag freischaltet (None = manuell über
    /// `discover`).
    #[serde(default)]
    pub unlocked_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JournalCategory {
    Lore,
    Character,
    World,
    Collectible,
}

impl Journal {
    /// Journal mit den Einträgen des Vertical Slice (M1).
    /// TODO(M4): Journal-Pacing laut Drehbuch (7 Orin-Einträge) datengetrieben.
    pub fn with_default_entries() -> Self {
        let entry =
            |id: &str, title: &str, text: &str, cat: JournalCategory, flag: &str| JournalEntry {
                id: id.to_string(),
                title: title.to_string(),
                text: text.to_string(),
                category: cat,
                discovered: false,
                unlocked_by: Some(flag.to_string()),
            };
        Self {
            entries: vec![
                entry(
                    "journal_arm",
                    "Der Arm",
                    "Orin sagt, der Arm wächst mit jeder Welt. Der Faden gibt – und nimmt.",
                    JournalCategory::Lore,
                    "talked_about_arm",
                ),
                entry(
                    "journal_bessi",
                    "Bessi",
                    "Ein Funke mit bernsteinfarbenen Augen. Löste sich aus dem Rost und blieb.",
                    JournalCategory::Character,
                    "bessi_found",
                ),
                entry(
                    "journal_kippfels",
                    "Kippfels",
                    "Schwerkraft ist dort eine Blickrichtung. Der Gravitit-Kristall summt noch.",
                    JournalCategory::World,
                    "kippfels_complete",
                ),
                entry(
                    "journal_rostgarten",
                    "Rostgarten",
                    "Der letzte lebende Garten steht noch. Die Maschinen kamen in Wellen.",
                    JournalCategory::World,
                    "rostgarten_complete",
                ),
                entry(
                    "journal_kabinett",
                    "Das Kabinett",
                    "Erinnerungen einer sterbenden Gottheit, in Schubladen sortiert. Nur lebendes Licht hilft.",
                    JournalCategory::World,
                    "kabinett_complete",
                ),
            ],
        }
    }

    pub fn discover(&mut self, entry_id: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry_id) {
            entry.discovered = true;
        }
    }

    /// Schaltet alle Einträge frei, deren `unlocked_by`-Flag gesetzt ist.
    /// Idempotent – kann jeden Frame laufen.
    pub fn sync_with_flags(&mut self, flags: &HashSet<String>) {
        for entry in &mut self.entries {
            if !entry.discovered {
                if let Some(flag) = &entry.unlocked_by {
                    if flags.contains(flag) {
                        entry.discovered = true;
                    }
                }
            }
        }
    }
}
