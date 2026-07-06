// TODO(M3): Stub ohne craft()-Logik – Grists Schmiede kommt mit der
// Amboss-Welt (Welt 6); Rezept-Daten (recipes.ron) existieren noch nicht.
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
