/// Dialogue-System für NPC-Gespräche und Story-Sequenzen.
pub struct DialogueNode {
    pub id: String,
    pub speaker: String,
    pub text: String,
    pub choices: Vec<DialogueChoice>,
}

pub struct DialogueChoice {
    pub text: String,
    pub next_node: Option<String>,
    pub required_flag: Option<String>,
    pub sets_flag: Option<String>,
}

pub struct DialogueRunner {
    pub current_node: Option<String>,
    pub nodes: Vec<DialogueNode>,
}

impl DialogueRunner {
    pub fn new() -> Self {
        Self {
            current_node: None,
            nodes: Vec::new(),
        }
    }
}
