/// Übergangseffekt zwischen Loom und Welt.
pub struct WorldTransition {
    pub target_world: String,
    /// Anzeigename der Zielwelt (für den Übergangs-Screen).
    pub display_name: String,
    pub progress: f32, // 0.0 → 1.0
}

impl WorldTransition {
    pub fn new(target_world: String, display_name: String) -> Self {
        Self {
            target_world,
            display_name,
            progress: 0.0,
        }
    }

    /// Returns true when transition is complete.
    pub fn update(&mut self, dt: f32) -> bool {
        self.progress += dt * 2.0;
        self.progress >= 1.0
    }
}
