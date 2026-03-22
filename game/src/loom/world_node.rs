use amigo_engine::prelude::Color;

/// Ein Knoten auf dem Loom (Worldmap).
#[derive(Debug, Clone)]
pub struct WorldNode {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub genre: String,
    pub x: f32,
    pub y: f32,
    pub color: Color,
    pub locked: bool,
    pub required_items: Vec<String>,
    pub connections: Vec<usize>, // Indizes in die nodes-Liste
    pub visited: bool,
    pub completed: bool,
    pub star_rating: Option<u8>,
}
