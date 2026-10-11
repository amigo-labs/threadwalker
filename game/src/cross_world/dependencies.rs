// Hinweis: Die Loom-Unlock-Pruefung nutzt aktuell die inline-Variante in
// loom_state.rs; diese Funktion bleibt als wiederverwendbare API bestehen
// (genutzt von Tests).
/// Prüft ob eine Welt freigeschaltet werden kann basierend auf dem Inventar.
pub fn can_unlock_world(
    required_items: &[String],
    inventory: &crate::player::inventory::Inventory,
) -> bool {
    required_items.iter().all(|item| inventory.has(item))
}
