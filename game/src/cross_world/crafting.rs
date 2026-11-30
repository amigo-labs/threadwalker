// TODO(M3): Stub ohne craft()-Logik. Die Ambosswelt (Welt 6) hat nur das
// Rhythmus-Schmieden; Grists Rezept-Crafting über alle Welten ist eine eigene
// Spec (Backlog in docs/specs/README.md), recipes.ron existiert noch nicht.
/// Grist's Schmiede – Cross-World Crafting System.
pub struct CraftingRecipe {
    pub id: String,
    pub name: String,
    pub ingredients: Vec<(String, u32)>, // (item_id, count)
    pub result: String,
    pub result_count: u32,
}

pub struct Forge {
    pub recipes: Vec<CraftingRecipe>,
    pub unlocked: bool,
}

impl Default for Forge {
    fn default() -> Self {
        Self::new()
    }
}

impl Forge {
    pub fn new() -> Self {
        Self {
            recipes: Vec::new(),
            unlocked: false,
        }
    }
}
