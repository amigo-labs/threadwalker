use amigo_engine::amigo_core::spline::{CatmullRomSpline, CubicBezier};
use amigo_engine::prelude::*;

// TODO(M3): Noch nicht verdrahtet – das Loom zeichnet Fäden als gerade
// Pixel-Linien (loom_state.rs). LoomThread ersetzt sie durch animierte
// Bezier-Fäden, sobald das Loom-Rendering überarbeitet wird.
/// Loom-Faden: animierte Bezier-Kurve zwischen zwei Welten.
#[derive(Debug, Clone)]
pub struct LoomThread {
    pub bezier: CubicBezier,
    /// Partikel-Position auf der Kurve (0.0–1.0, animiert).
    pub particle_t: f32,
    /// Geschwindigkeit der Partikel-Animation.
    pub pulse_speed: f32,
    pub color: Color,
    /// Faden intakt oder gerissen?
    pub active: bool,
}

fn to_sim(x: f32, y: f32) -> SimVec2 {
    SimVec2::new(Fix::from_num(x), Fix::from_num(y))
}

fn from_sim(v: SimVec2) -> (f32, f32) {
    let r = v.to_render();
    (r.x, r.y)
}

impl LoomThread {
    pub fn new(from: (f32, f32), to: (f32, f32), color: Color) -> Self {
        let dx = to.0 - from.0;
        let dy = to.1 - from.1;

        Self {
            bezier: CubicBezier::new(
                to_sim(from.0, from.1),
                to_sim(from.0 + dx * 0.3, from.1 + dy * 0.1),
                to_sim(from.0 + dx * 0.7, from.1 + dy * 0.9),
                to_sim(to.0, to.1),
            ),
            particle_t: 0.0,
            pulse_speed: 0.3,
            color,
            active: true,
        }
    }

    /// Animiert die Partikel auf dem Faden.
    pub fn update(&mut self, dt: f32) {
        if !self.active {
            return;
        }
        self.particle_t += self.pulse_speed * dt;
        if self.particle_t > 1.0 {
            self.particle_t -= 1.0;
        }
    }

    /// Gibt die aktuelle Partikel-Position auf der Kurve zurück.
    pub fn particle_position(&self) -> (f32, f32) {
        from_sim(self.bezier.sample(Fix::from_num(self.particle_t)))
    }

    /// Samplet N Punkte entlang der Kurve (für Line-Rendering).
    pub fn sample_points(&self, segments: usize) -> Vec<(f32, f32)> {
        let segments = segments.max(1); // 0 Segmente → Division durch 0
        (0..=segments)
            .map(|i| {
                let t = Fix::from_num(i as f32 / segments as f32);
                from_sim(self.bezier.sample(t))
            })
            .collect()
    }
}

/// Bessi-Follow-Spline: smooth movement hinter dem Spieler.
// TODO(M4): Noch nicht verdrahtet – Bessi schwebt aktuell an festen
// Offsets (World::companion_pos); weiches Folgen kommt mit den Bessi-
// Zuständen aus dem Drehbuch.
pub struct BessiFollowPath {
    history: Vec<SimVec2>,
    max_history: usize,
}

impl Default for BessiFollowPath {
    fn default() -> Self {
        Self::new()
    }
}

impl BessiFollowPath {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            max_history: 8,
        }
    }

    /// Neue Spieler-Position registrieren.
    pub fn push_position(&mut self, x: f32, y: f32) {
        self.history.push(to_sim(x, y));
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
    }

    /// Bessi-Position auf dem Spline berechnen (hinkt hinterher).
    pub fn bessi_position(&self, lag: f32) -> Option<(f32, f32)> {
        if self.history.len() < 4 {
            return self.history.first().map(|p| from_sim(*p));
        }

        let spline = CatmullRomSpline::new(self.history.clone());
        let t = Fix::from_num((1.0 - lag).clamp(0.0, 1.0));
        Some(from_sim(spline.sample(t)))
    }
}

/// Kamera-Pfad für cinematische Sequenzen über CatmullRom.
// TODO(M4): Noch nicht verdrahtet – Kamerafahrten für Cutscenes
// (systems/cutscenes.rs).
pub struct CameraPath {
    spline: CatmullRomSpline,
    duration: f32,
    elapsed: f32,
}

impl CameraPath {
    pub fn new(waypoints: Vec<(f32, f32)>, duration: f32) -> Self {
        let sim_waypoints: Vec<SimVec2> = waypoints.iter().map(|(x, y)| to_sim(*x, *y)).collect();

        Self {
            spline: CatmullRomSpline::new(sim_waypoints),
            // duration == 0 würde in `position` NaN erzeugen.
            duration: duration.max(f32::EPSILON),
            elapsed: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.elapsed = (self.elapsed + dt).min(self.duration);
    }

    pub fn position(&self) -> (f32, f32) {
        let t = Fix::from_num((self.elapsed / self.duration).clamp(0.0, 1.0));
        from_sim(self.spline.sample(t))
    }

    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}
