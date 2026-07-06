use serde::Deserialize;
use std::collections::HashMap;

/// Definition eines Cross-World Items.
#[derive(Debug, Clone, Deserialize)]
pub struct CrossWorldItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source_world: String,
    pub stackable: bool,
}

/// RON-Dateiformat.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemsData {
    pub items: Vec<CrossWorldItem>,
}

/// Katalog aller Cross-World Items.
pub struct ItemCatalog {
    pub items: HashMap<String, CrossWorldItem>,
}

impl ItemCatalog {
    pub fn load_embedded() -> Self {
        let ron_str = include_str!("../../../assets/data/items.ron");
        let data: ItemsData =
            ron::from_str(ron_str).expect("items.ron ist kein gültiges RON (ItemsData)");
        let mut items = HashMap::new();
        for item in data.items {
            if let Some(old) = items.insert(item.id.clone(), item) {
                debug_assert!(false, "items.ron: doppelte Item-ID '{}'", old.id);
            }
        }
        Self { items }
    }

    pub fn get(&self, id: &str) -> Option<&CrossWorldItem> {
        self.items.get(id)
    }

    pub fn name<'a>(&'a self, id: &'a str) -> &'a str {
        self.items.get(id).map(|i| i.name.as_str()).unwrap_or(id)
    }
}
