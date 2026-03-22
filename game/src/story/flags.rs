use std::collections::HashSet;

/// Story-Flag System – globaler Zustand für narrative Verzweigungen.
pub struct StoryFlags {
    pub flags: HashSet<String>,
}

impl StoryFlags {
    pub fn new() -> Self {
        Self {
            flags: HashSet::new(),
        }
    }

    pub fn set(&mut self, flag: &str) {
        self.flags.insert(flag.to_string());
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }
}
