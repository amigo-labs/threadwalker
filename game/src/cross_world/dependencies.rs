/// Prüft ob eine Welt freigeschaltet werden kann basierend auf dem Inventar.
/// Einzige Quelle für die Item-Schloss-Regel (genutzt von `LoomState::sync_with_player`).
pub fn can_unlock_world(
    required_items: &[String],
    inventory: &crate::player::inventory::Inventory,
) -> bool {
    required_items.iter().all(|item| inventory.has(item))
}
