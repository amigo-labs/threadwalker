use serde::Deserialize;
use std::collections::HashMap;

use crate::systems::content_keys;
use crate::systems::localization::GameLocale;

/// Ein Knoten im Dialogbaum.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogueNode {
    pub id: String,
    pub speaker: String,
    pub text: String,
    #[serde(default)]
    pub choices: Vec<DialogueChoice>,
    /// Nächster Knoten wenn keine Choices vorhanden (linearer Dialog).
    #[serde(default)]
    pub next: Option<String>,
    /// Flag das gesetzt wird wenn dieser Knoten erreicht wird.
    #[serde(default)]
    pub sets_flag: Option<String>,
    /// Item das der Spieler erhält.
    #[serde(default)]
    pub gives_item: Option<String>,
    /// Gold das der Spieler erhält (oder verliert bei negativem Wert).
    #[serde(default)]
    pub gold_change: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogueChoice {
    pub text: String,
    pub next_node: Option<String>,
    /// Nur sichtbar wenn dieses Flag gesetzt ist.
    #[serde(default)]
    pub required_flag: Option<String>,
    /// Flag das gesetzt wird wenn gewählt.
    #[serde(default)]
    pub sets_flag: Option<String>,
    /// Gold-Kosten: Choice ist nur wählbar, wenn der Spieler sie sich
    /// leisten kann (Anzeige ausgegraut sonst).
    #[serde(default)]
    pub cost: u32,
}

/// RON-Dateiformat für Dialoge.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogueFile {
    pub dialogues: Vec<DialogueNode>,
}

/// Runner der Dialoge abspielt.
pub struct DialogueRunner {
    /// Knoten in der aktiven Sprache (siehe `localize`).
    pub nodes: HashMap<String, DialogueNode>,
    /// Deutsche Quellknoten, wie geladen.
    source_nodes: HashMap<String, DialogueNode>,
    pub current_node_id: Option<String>,
    /// Typewriter: wie viele Zeichen des aktuellen Textes sichtbar sind.
    pub visible_chars: usize,
    pub typewriter_timer: f32,
    /// Ausgewählte Choice (Index).
    pub selected_choice: usize,
    /// Flags die während dieses Dialogs gesetzt wurden.
    pub pending_flags: Vec<String>,
    /// Items die während dieses Dialogs gegeben wurden.
    pub pending_items: Vec<String>,
    /// Gold-Änderungen.
    pub pending_gold: i32,
}

impl Default for DialogueRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogueRunner {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            source_nodes: HashMap::new(),
            current_node_id: None,
            visible_chars: 0,
            typewriter_timer: 0.0,
            selected_choice: 0,
            pending_flags: Vec::new(),
            pending_items: Vec::new(),
            pending_gold: 0,
        }
    }

    /// Lädt Dialoge aus einem RON-String.
    pub fn load_from_str(&mut self, ron_str: &str) {
        let data: DialogueFile = ron::from_str(ron_str).expect("Failed to parse dialogue RON");
        for node in data.dialogues {
            self.source_nodes.insert(node.id.clone(), node.clone());
            self.nodes.insert(node.id.clone(), node);
        }
    }

    /// Baut die Knoten in der aktiven Sprache aus den deutschen Quellen neu
    /// (Text, Sprecher, Choice-Texte). Läuft beim Betreten der Welt und nach
    /// jedem Sprachwechsel – nicht erst beim Zeichnen, weil die
    /// Schreibmaschine die Zeichen des angezeigten Texts zählt.
    pub fn localize(&mut self, locale: &GameLocale) {
        for (id, source) in &self.source_nodes {
            let mut node = source.clone();
            node.text = locale.content(&content_keys::dialog_text(id), &source.text);
            node.speaker = locale.content(&content_keys::dialog_speaker(id), &source.speaker);
            for (i, choice) in node.choices.iter_mut().enumerate() {
                choice.text = locale.content(&content_keys::dialog_choice(id, i), &choice.text);
            }
            self.nodes.insert(id.clone(), node);
        }
        // Sprachwechsel mitten im Knoten: Fortschritt auf die neue Länge klemmen.
        if let Some(node) = self.current_node() {
            let len = node.text.chars().count();
            self.visible_chars = self.visible_chars.min(len);
        }
    }

    /// Startet einen Dialog bei einem bestimmten Knoten.
    pub fn start(&mut self, node_id: &str) {
        if self.nodes.contains_key(node_id) {
            self.current_node_id = Some(node_id.to_string());
            self.visible_chars = 0;
            self.typewriter_timer = 0.0;
            self.selected_choice = 0;
            self.pending_flags.clear();
            self.pending_items.clear();
            self.pending_gold = 0;
            self.apply_node_effects(node_id);
        }
    }

    /// Wendet die Effekte eines Knotens an (Flags, Items, Gold).
    fn apply_node_effects(&mut self, node_id: &str) {
        if let Some(node) = self.nodes.get(node_id).cloned() {
            if let Some(flag) = &node.sets_flag {
                self.pending_flags.push(flag.clone());
            }
            if let Some(item) = &node.gives_item {
                self.pending_items.push(item.clone());
            }
            self.pending_gold += node.gold_change;
        }
    }

    pub fn is_active(&self) -> bool {
        self.current_node_id.is_some()
    }

    pub fn current_node(&self) -> Option<&DialogueNode> {
        self.current_node_id
            .as_ref()
            .and_then(|id| self.nodes.get(id))
    }

    /// Typewriter-Effekt updaten. Gibt true zurück wenn der Text komplett ist.
    pub fn update_typewriter(&mut self, dt: f32) -> bool {
        if let Some(node) = self.current_node() {
            let total = node.text.chars().count();
            if self.visible_chars >= total {
                return true;
            }
            self.typewriter_timer += dt;
            // 30 Zeichen pro Sekunde
            let chars_per_sec = 30.0;
            while self.typewriter_timer >= 1.0 / chars_per_sec {
                self.typewriter_timer -= 1.0 / chars_per_sec;
                self.visible_chars += 1;
                if self.visible_chars >= total {
                    return true;
                }
            }
            false
        } else {
            true
        }
    }

    /// Text komplett anzeigen (Skip Typewriter).
    pub fn reveal_all(&mut self) {
        if let Some(node) = self.current_node() {
            self.visible_chars = node.text.chars().count();
        }
    }

    /// Gibt die sichtbaren Choices zurück (gefiltert nach Flags).
    pub fn visible_choices(
        &self,
        player_flags: &std::collections::HashSet<String>,
    ) -> Vec<(usize, &DialogueChoice)> {
        if let Some(node) = self.current_node() {
            node.choices
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    c.required_flag
                        .as_ref()
                        .is_none_or(|f| player_flags.contains(f))
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Advance: Nächster Knoten (bei linearem Dialog) oder beendet den Dialog.
    pub fn advance(&mut self) {
        let next = self.current_node().and_then(|n| n.next.clone());

        match next {
            Some(next_id) => self.jump_to(&next_id),
            // Kein nächster Knoten → Dialog beenden
            None => self.current_node_id = None,
        }
    }

    /// Springt zu einem Knoten. Zeigt die ID ins Leere (Tippfehler in den
    /// Dialogdaten), endet der Dialog kontrolliert – vorher blieb
    /// `is_active()` true ohne aktuellen Knoten, der Dialog-Input lief ins
    /// Leere und die Welt verarbeitete kein ESC mehr (Softlock).
    fn jump_to(&mut self, next_id: &str) {
        if !self.nodes.contains_key(next_id) {
            eprintln!(
                "Dialog: unbekannter Zielknoten '{}', Dialog wird beendet",
                next_id
            );
            self.current_node_id = None;
            return;
        }
        self.current_node_id = Some(next_id.to_string());
        self.visible_chars = 0;
        self.typewriter_timer = 0.0;
        self.selected_choice = 0;
        self.apply_node_effects(next_id);
    }

    /// Choice auswählen und zum nächsten Knoten springen.
    pub fn choose(&mut self, choice_index: usize) {
        // Daten erst extrahieren um Borrow-Konflikte zu vermeiden
        let (next_node, sets_flag) = match self.current_node() {
            Some(node) => match node.choices.get(choice_index) {
                Some(choice) => (choice.next_node.clone(), choice.sets_flag.clone()),
                None => (None, None),
            },
            None => (None, None),
        };

        if let Some(flag) = sets_flag {
            self.pending_flags.push(flag);
        }

        match next_node {
            Some(next_id) => self.jump_to(&next_id),
            None => self.current_node_id = None,
        }
    }

    /// Nimmt die aufgesammelten Flags/Items/Gold und gibt sie zurück.
    pub fn drain_effects(&mut self) -> (Vec<String>, Vec<String>, i32) {
        let flags = std::mem::take(&mut self.pending_flags);
        let items = std::mem::take(&mut self.pending_items);
        let gold = self.pending_gold;
        self.pending_gold = 0;
        (flags, items, gold)
    }
}
