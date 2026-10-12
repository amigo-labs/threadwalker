use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cross-World Inventar.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Inventory {
    pub items: HashMap<String, u32>, // item_id → count
}

impl Inventory {
    pub fn add(&mut self, item_id: &str, count: u32) {
        *self.items.entry(item_id.to_string()).or_insert(0) += count;
    }

    pub fn has(&self, item_id: &str) -> bool {
        self.items.get(item_id).copied().unwrap_or(0) > 0
    }

    pub fn count(&self, item_id: &str) -> u32 {
        self.items.get(item_id).copied().unwrap_or(0)
    }

    pub fn remove(&mut self, item_id: &str, count: u32) -> bool {
        if let Some(current) = self.items.get_mut(item_id) {
            if *current >= count {
                *current -= count;
                return true;
            }
        }
        false
    }
}
