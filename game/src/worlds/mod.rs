pub mod meridian;
pub mod kippfels;
pub mod rostgarten;
pub mod kabinett;
pub mod meer;
pub mod amboss;
pub mod sporenwolke;
pub mod frequenz;
pub mod knochenhain;
pub mod parlament;
pub mod glaszeit;
pub mod inverse_meridian;
pub mod archiv;

use std::collections::HashMap;

/// Genre-Typen für die Welten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Genre {
    Hub,
    Platformer,
    TowerDefense,
    DungeonCrawler,
    Stealth,
    FarmingCrafting,
    Collection,
    RhythmShmup,
    Survival,
    TacticsRPG,
    PuzzleAdventure,
    StoryRPG,
    Roguelike,
}

/// Definition einer Welt (Daten aus worlds.ron).
pub struct WorldDefinition {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub genre: Genre,
    pub position: (f32, f32),
    pub color: [f32; 4],
    pub locked: bool,
    pub required_items: Vec<String>,
    pub connections: Vec<String>,
}

/// Registry aller Welt-Definitionen.
pub struct WorldRegistry {
    pub definitions: HashMap<String, WorldDefinition>,
}

impl WorldRegistry {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
        }
    }
}
