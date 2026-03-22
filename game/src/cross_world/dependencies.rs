/// Prüft ob eine Welt freigeschaltet werden kann basierend auf dem Inventar.
pub fn can_unlock_world(required_items: &[String], inventory: &crate::player::inventory::Inventory) -> bool {
    required_items.iter().all(|item| inventory.has(item))
}
