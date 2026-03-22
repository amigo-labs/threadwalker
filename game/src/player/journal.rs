use serde::{Deserialize, Serialize};

/// Orins Journal – Lore-Einträge, Sammelstücke, Notizen.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    pub title: String,
    pub text: String,
    pub category: JournalCategory,
    pub discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JournalCategory {
    Lore,
    Character,
    World,
    Collectible,
}

impl Journal {
    pub fn discover(&mut self, entry_id: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry_id) {
            entry.discovered = true;
        }
    }
}
