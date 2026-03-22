/// Definition eines Cross-World Items.
pub struct CrossWorldItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source_world: String, // Welche Welt dropt dieses Item
    pub stackable: bool,
}
