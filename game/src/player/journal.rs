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
    /// Journal mit den Einträgen des Vertical Slice (M1) und Orins sieben
    /// Tagebucheinträgen (Spec orins-tagebuch).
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
                entry(
                    "journal_orin_1",
                    "Orins Tagebuch #1",
                    "Gefunden auf einem schwebenden Fels: Tag 12. Er hat mir heute seinen Arm gezeigt, wie ein Kind eine Zeichnung zeigt. „Guck mal, Orin. Er leuchtet, wenn ich traurig bin.“ Ich konnte ihn nicht ansehen. Nicht den Arm – den Jungen. Aber er hat gelacht. Für heute reicht das.",
                    JournalCategory::Lore,
                    "orin_journal_1",
                ),
                entry(
                    "journal_orin_2",
                    "Orins Tagebuch #2",
                    "In einer verschlossenen Schublade: Tag 89. Er hat gefragt, ob er eine Familie hatte. Ich habe gelogen und „wahrscheinlich“ gesagt. Die Wahrheit ist: Ich weiß es. Ich habe sie gesehen. Kurz bevor ich den Befehl ausgeführt habe.",
                    JournalCategory::Lore,
                    "orin_journal_2",
                ),
                entry(
                    "journal_orin_3",
                    "Orins Tagebuch #3",
                    "In einen Amboss graviert: Tag 154. Ich wollte ihm beibringen, die Fäden zu sehen. Er hat den Kupferarm ausgestreckt: „Da! Ein Faden!“ Es war eine Wäscheleine. Ich habe gelacht. Zum ersten Mal seit Jahren.",
                    JournalCategory::Lore,
                    "orin_journal_3",
                ),
                entry(
                    "journal_orin_4",
                    "Orins Tagebuch #4",
                    "Eine Audiobotschaft, Orins Stimme bricht: Ich war ein Archivar. Ich habe Welten gelöscht und es Wartung genannt. Deine Welt war mein erster Auftrag. Du warst drei. Alles außer dir – dein Arm hat sich am Riss festgekrallt. Vergib mir. Oder nicht. Beides ist mehr, als ich verdiene.",
                    JournalCategory::Lore,
                    "orin_journal_4",
                ),
                entry(
                    "journal_orin_5",
                    "Orins Tagebuch #5",
                    "Auf einen Knochen geritzt: Deine Welt war die erste, die ich gelöscht habe. Du hattest ein Stofftier. Blau, mit einem Ohr. Ich habe es behalten. Es liegt in der Höhle, wo die Knochen singen. Es hieß „Nori“. Ich weiß nicht, warum mir das das Herz bricht.",
                    JournalCategory::Lore,
                    "orin_journal_5",
                ),
                entry(
                    "journal_orin_6",
                    "Orins Tagebuch #6",
                    "In den Sockel einer Krähenstatue geritzt: Tag 78. Der Rat fragte, ob die Löschungen notwendig seien. Ich sagte ja. Ab wann wird eine Lüge, die man oft genug erzählt, zur Wahrheit? Bei dreiunddreißig. So viele habe ich gelöscht, bevor ich aufhörte, es eine Lüge zu nennen.",
                    JournalCategory::Lore,
                    "orin_journal_6",
                ),
                entry(
                    "journal_orin_7",
                    "Orins Tagebuch #7",
                    "In einem Zeitkristall: Ich habe Amigo heute zum letzten Mal gesehen, in einem Zeitfragment. Er war älter, der Arm bedeckte seinen halben Körper. Und er lächelte – sein echtes Lächeln. Entweder hat er gewonnen. Oder er hat aufgehört zu kämpfen. Beides bricht mir das Herz.",
                    JournalCategory::Lore,
                    "orin_journal_7",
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
