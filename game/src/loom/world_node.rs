use amigo_engine::prelude::Color;

use crate::worlds::Genre;

/// Ein Knoten auf dem Loom (Worldmap).
#[derive(Debug, Clone)]
pub struct WorldNode {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub genre: Genre,
    pub x: f32,
    pub y: f32,
    pub color: Color,
    /// Aktueller Lock-Status (abgeleitet aus `base_locked` + Inventar,
    /// siehe `LoomState::sync_with_player`).
    pub locked: bool,
    /// Grundzustand aus worlds.ron: Welt ist per Item-Schloss gesichert.
    pub base_locked: bool,
    pub required_items: Vec<String>,
    pub connections: Vec<usize>, // Indizes in die nodes-Liste
    pub visited: bool,
    pub completed: bool,
    pub star_rating: Option<u8>,
}
