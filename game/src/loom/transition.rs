/// Übergangseffekt zwischen Loom und Welt.
pub struct WorldTransition {
    pub target_world: String,
    pub progress: f32, // 0.0 → 1.0
    pub fade_out: bool,
}

impl WorldTransition {
    pub fn new(target_world: String) -> Self {
        Self {
            target_world,
            progress: 0.0,
            fade_out: true,
        }
    }

    /// Returns true when transition is complete.
    pub fn update(&mut self, dt: f32) -> bool {
        self.progress += dt * 2.0;
        self.progress >= 1.0
    }
}
