// Welt 2: Kippfels – Wo die Schwerkraft dem Blick folgt (Puzzle-Platformer)
//
// Kern-Mechanik: Amigo kann die Schwerkraft umkehren (oben <-> unten). Spikes
// auf Boden und Decke zwingen ihn, im richtigen Moment zu flippen. Der Arm
// (Thread-Grip) kann sich an leuchtende Faden-Anker klinken und Amigo dorthin
// ziehen – optionale Mementos in höher gelegenen Nischen.
//
// Belohnung: Gravitit-Kristall (schaltet Rostgarten frei).

use amigo_engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{Genre, World, WorldAction};

const TILE: f32 = 12.0;
const MAP_W: usize = 60;
const MAP_H: usize = 22;

const MOVE_SPEED: f32 = 110.0;
const GRAVITY: f32 = 900.0;
const MAX_FALL: f32 = 320.0;
const HALF_W: f32 = 4.0;
const HALF_H: f32 = 5.5;

const GRAPPLE_RANGE: f32 = 64.0;
const GRAPPLE_SPEED: f32 = 260.0;

// Tile-Typen
const T_EMPTY: u8 = 0;
const T_SOLID: u8 = 1;
const T_SPIKE: u8 = 2;
const T_CRYSTAL: u8 = 3;
const T_CHECKPOINT: u8 = 5;

pub struct KippfelsWorld {
    tiles: Vec<u8>,
    anchors: Vec<(f32, f32)>,

    px: f32,
    py: f32,
    vx: f32,
    vy: f32,
    /// +1.0 = Schwerkraft nach unten, -1.0 = nach oben.
    grav_dir: f32,
    facing: f32,

    spawn_x: f32,
    spawn_y: f32,

    /// Aktuell angeklinkter Anker (Index in `anchors`).
    latched: Option<usize>,
    mementos: u32,
    /// Pro Anker: Memento bereits eingesammelt (Index wie `anchors`).
    collected: Vec<bool>,

    crystal_collected: bool,
    deaths: u32,
    flash: f32,
}

impl Default for KippfelsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl KippfelsWorld {
    pub fn new() -> Self {
        let (tiles, anchors) = build_level();
        let spawn_x = 3.0 * TILE;
        let spawn_y = (MAP_H as f32 - 2.0) * TILE - HALF_H;
        let collected = vec![false; anchors.len()];
        Self {
            tiles,
            anchors,
            px: spawn_x,
            py: spawn_y,
            vx: 0.0,
            vy: 0.0,
            grav_dir: 1.0,
            facing: 1.0,
            spawn_x,
            spawn_y,
            latched: None,
            mementos: 0,
            collected,
            crystal_collected: false,
            deaths: 0,
            flash: 0.0,
        }
    }

    fn tile_at(&self, tx: i32, ty: i32) -> u8 {
        if tx < 0 || ty < 0 || tx >= MAP_W as i32 || ty >= MAP_H as i32 {
            return T_SOLID;
        }
        self.tiles[ty as usize * MAP_W + tx as usize]
    }

    fn is_solid(&self, x: f32, y: f32) -> bool {
        let tx = (x / TILE).floor() as i32;
        let ty = (y / TILE).floor() as i32;
        self.tile_at(tx, ty) == T_SOLID
    }

    fn solid_box(&self, cx: f32, cy: f32) -> bool {
        self.is_solid(cx - HALF_W, cy - HALF_H)
            || self.is_solid(cx + HALF_W, cy - HALF_H)
            || self.is_solid(cx - HALF_W, cy + HALF_H)
            || self.is_solid(cx + HALF_W, cy + HALF_H)
    }

    /// Prüft, welcher Sondertyp aktuell vom Spieler-Körper überlappt wird.
    fn overlaps(&self, kind: u8) -> bool {
        let corners = [
            (self.px - HALF_W, self.py - HALF_H),
            (self.px + HALF_W, self.py - HALF_H),
            (self.px - HALF_W, self.py + HALF_H),
            (self.px + HALF_W, self.py + HALF_H),
            (self.px, self.py),
        ];
        corners.iter().any(|(x, y)| {
            let tx = (x / TILE).floor() as i32;
            let ty = (y / TILE).floor() as i32;
            self.tile_at(tx, ty) == kind
        })
    }

    /// Sichtbarer Dorn-Bereich eines Spike-Tiles (deckungsgleich mit draw()).
    fn spike_rect(tx: i32, ty: i32) -> (f32, f32, f32, f32) {
        let x = tx as f32 * TILE;
        let y = ty as f32 * TILE;
        (x + 1.0, y + 3.0, TILE - 2.0, TILE - 4.0)
    }

    /// Trifft der Spielerkörper einen gezeichneten Dorn? Vorher zählte das
    /// volle 12x12-Tile, der Tod kam bis zu 3 px über dem sichtbaren Spike.
    fn touches_spike(&self) -> bool {
        let (l, t, r, b) = (
            self.px - HALF_W,
            self.py - HALF_H,
            self.px + HALF_W,
            self.py + HALF_H,
        );
        let tx0 = (l / TILE).floor() as i32;
        let tx1 = (r / TILE).floor() as i32;
        let ty0 = (t / TILE).floor() as i32;
        let ty1 = (b / TILE).floor() as i32;
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if self.tile_at(tx, ty) != T_SPIKE {
                    continue;
                }
                let (sx, sy, sw, sh) = Self::spike_rect(tx, ty);
                if l < sx + sw && r > sx && t < sy + sh && b > sy {
                    return true;
                }
            }
        }
        false
    }

    /// Zieht Amigo einen Tick weit zum angeklinkten Anker (Schwerkraft wird
    /// ignoriert). Führt der nächste Schritt in ein Solid-Tile, löst sich der
    /// Faden an Ort und Stelle – vorher wurde der Körper ins Tile gezogen und
    /// saß dort fest (`solid_box` blockiert dann jede Bewegung, Softlock).
    /// Das Memento eines Ankers zählt nur beim ersten Erreichen.
    fn grapple_step(&mut self, dt: f32) {
        let Some(idx) = self.latched else {
            return;
        };
        let (ax, ay) = self.anchors[idx];
        let dx = ax - self.px;
        let dy = ay - self.py;
        let dist = (dx * dx + dy * dy).sqrt().max(0.001);
        let step = GRAPPLE_SPEED * dt;
        let arrives = dist <= step + 2.0;
        let (nx, ny) = if arrives {
            (ax, ay)
        } else {
            (self.px + dx / dist * step, self.py + dy / dist * step)
        };

        if self.solid_box(nx, ny) {
            self.latched = None;
            return;
        }

        self.px = nx;
        self.py = ny;
        if arrives {
            self.vx = 0.0;
            self.vy = 0.0;
            self.latched = None;
            if !self.collected[idx] {
                self.collected[idx] = true;
                self.mementos += 1;
            }
        }
    }

    fn respawn(&mut self) {
        self.px = self.spawn_x;
        self.py = self.spawn_y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.grav_dir = 1.0;
        self.latched = None;
        self.deaths += 1;
        self.flash = 0.4;
    }
}

impl World for KippfelsWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        player.worlds_visited.insert("kippfels".into());

        if self.flash > 0.0 {
            self.flash = (self.flash - dt).max(0.0);
        }

        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        if ctx.input.pressed(KeyCode::KeyR) {
            self.respawn();
            return WorldAction::Continue;
        }

        // --- Arm: Thread-Grip / Grapple ---
        if ctx.input.pressed(KeyCode::KeyF) {
            if self.latched.is_some() {
                self.latched = None;
            } else {
                // Nächsten Anker in Reichweite suchen.
                let mut best: Option<(usize, f32)> = None;
                for (i, (ax, ay)) in self.anchors.iter().enumerate() {
                    let d = ((ax - self.px).powi(2) + (ay - self.py).powi(2)).sqrt();
                    if d <= GRAPPLE_RANGE && best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((i, d));
                    }
                }
                self.latched = best.map(|(i, _)| i);
            }
        }

        if self.latched.is_some() {
            self.grapple_step(dt);
        } else {
            // --- Horizontale Bewegung ---
            let mut dir = 0.0;
            if ctx.input.held(KeyCode::ArrowLeft) || ctx.input.held(KeyCode::KeyA) {
                dir -= 1.0;
            }
            if ctx.input.held(KeyCode::ArrowRight) || ctx.input.held(KeyCode::KeyD) {
                dir += 1.0;
            }
            if dir != 0.0 {
                self.facing = dir;
            }
            self.vx = dir * MOVE_SPEED;

            // --- Flip ---
            if ctx.input.pressed(KeyCode::Space)
                || ctx.input.pressed(KeyCode::ArrowUp)
                || ctx.input.pressed(KeyCode::KeyW)
            {
                self.grav_dir = -self.grav_dir;
            }

            // --- Schwerkraft ---
            self.vy += self.grav_dir * GRAVITY * dt;
            self.vy = self.vy.clamp(-MAX_FALL, MAX_FALL);

            // --- Bewegung mit Tile-Kollision (achsenweise) ---
            let nx = self.px + self.vx * dt;
            if !self.solid_box(nx, self.py) {
                self.px = nx;
            } else {
                self.vx = 0.0;
            }

            let ny = self.py + self.vy * dt;
            if !self.solid_box(self.px, ny) {
                self.py = ny;
            } else {
                self.vy = 0.0;
            }
        }

        // --- Gefahren & Ziel ---
        if self.touches_spike() {
            self.respawn();
            return WorldAction::Continue;
        }
        // Aus der Welt gefallen (Sicherheitsnetz)
        if self.py < -TILE || self.py > (MAP_H as f32 + 2.0) * TILE {
            self.respawn();
            return WorldAction::Continue;
        }
        // Checkpoint
        if self.overlaps(T_CHECKPOINT) {
            self.spawn_x = self.px;
            self.spawn_y = self.py;
        }

        if self.overlaps(T_CRYSTAL) && !self.crystal_collected {
            self.crystal_collected = true;
            // Belohnung nur beim Erstabschluss – Cross-World-Items werden nie
            // verbraucht, `has()` ist daher ein sicherer Marker.
            if !player.inventory.has("gravitit_crystal") {
                player.inventory.add("gravitit_crystal", 1);
            }
            // Sternebewertung: weniger Tode = mehr Sterne.
            let stars = if self.deaths == 0 {
                3
            } else if self.deaths <= 3 {
                2
            } else {
                1
            };
            return WorldAction::Complete { stars };
        }

        WorldAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        // Kamera folgt horizontal, vertikal fixiert (Level passt in die Höhe).
        let cam_x = (self.px - 240.0).clamp(0.0, MAP_W as f32 * TILE - 480.0);
        let cam_y = 0.0;

        // Hintergrund (schwindelerregender Abgrund)
        ctx.draw_rect(
            Rect::new(0.0, 0.0, 480.0, 270.0),
            Color::new(0.06, 0.07, 0.12, 1.0),
        );

        // Tiles
        for ty in 0..MAP_H {
            for tx in 0..MAP_W {
                let t = self.tiles[ty * MAP_W + tx];
                if t == T_EMPTY {
                    continue;
                }
                let x = tx as f32 * TILE - cam_x;
                let y = ty as f32 * TILE - cam_y;
                if !(-TILE..=480.0).contains(&x) {
                    continue;
                }
                match t {
                    T_SOLID => {
                        ctx.draw_rect(
                            Rect::new(x, y, TILE, TILE),
                            Color::new(0.22, 0.24, 0.34, 1.0),
                        );
                        ctx.draw_rect(
                            Rect::new(x, y, TILE, 1.5),
                            Color::new(0.34, 0.38, 0.52, 1.0),
                        );
                    }
                    T_SPIKE => {
                        let (sx, sy, sw, sh) = Self::spike_rect(tx as i32, ty as i32);
                        ctx.draw_rect(
                            Rect::new(sx - cam_x, sy - cam_y, sw, sh),
                            Color::new(0.75, 0.25, 0.30, 1.0),
                        );
                    }
                    T_CHECKPOINT => {
                        ctx.draw_rect(
                            Rect::new(x + 5.0, y, 2.0, TILE),
                            Color::new(0.4, 0.8, 0.9, 0.7),
                        );
                    }
                    T_CRYSTAL => {
                        let pulse = 0.6 + 0.4 * (player.playtime as f32 * 4.0).sin();
                        ctx.draw_rect(
                            Rect::new(x + 2.0, y + 1.0, TILE - 4.0, TILE - 2.0),
                            Color::new(0.5, 0.85, 1.0, pulse),
                        );
                    }
                    _ => {}
                }
            }
        }

        // Faden-Anker
        for (ax, ay) in &self.anchors {
            let x = ax - cam_x;
            let y = ay - cam_y;
            if !(-TILE..=480.0).contains(&x) {
                continue;
            }
            let d = ((ax - self.px).powi(2) + (ay - self.py).powi(2)).sqrt();
            let in_range = d <= GRAPPLE_RANGE;
            let col = if in_range {
                Color::new(0.9, 0.7, 0.3, 0.95)
            } else {
                Color::new(0.6, 0.5, 0.35, 0.6)
            };
            ctx.draw_rect(Rect::new(x - 2.0, y - 2.0, 4.0, 4.0), col);
        }

        // Grapple-Faden
        if let Some(idx) = self.latched {
            let (ax, ay) = self.anchors[idx];
            let x0 = self.px - cam_x;
            let y0 = self.py - cam_y;
            let x1 = ax - cam_x;
            let y1 = ay - cam_y;
            let steps = ((x1 - x0).abs().max((y1 - y0).abs())).max(1.0) as i32;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                ctx.draw_rect(
                    Rect::new(x0 + (x1 - x0) * t - 0.5, y0 + (y1 - y0) * t - 0.5, 1.0, 1.0),
                    Color::new(0.95, 0.75, 0.4, 0.8),
                );
            }
        }

        // Amigo
        let sx = self.px - cam_x;
        let sy = self.py - cam_y;
        ctx.draw_rect(
            Rect::new(sx - HALF_W, sy - HALF_H, HALF_W * 2.0, HALF_H * 2.0),
            Color::new(0.9, 0.85, 0.7, 1.0),
        );
        // Der leuchtende Arm (Faden-Seite, in Blickrichtung)
        let arm_x = if self.facing >= 0.0 {
            sx + HALF_W - 1.0
        } else {
            sx - HALF_W - 1.0
        };
        ctx.draw_rect(
            Rect::new(arm_x, sy - 2.0, 3.0, 4.0),
            Color::new(0.85, 0.55, 0.25, 1.0),
        );

        // Tod-Flash
        if self.flash > 0.0 {
            ctx.draw_rect(
                Rect::new(0.0, 0.0, 480.0, 270.0),
                Color::new(0.7, 0.2, 0.2, self.flash),
            );
        }

        draw_hud(ctx, player, "Kippfels", &Genre::Platformer, locale);
        ctx.draw_text(
            &locale.get_fmt(
                "kippfels_mementos",
                &[("count", &self.mementos.to_string())],
            ),
            380.0,
            30.0,
            Color::new(0.8, 0.7, 0.4, 0.8),
        );
        ctx.draw_text(
            &locale.get("kippfels_controls"),
            6.0,
            258.0,
            Color::new(0.45, 0.45, 0.5, 0.7),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        // Bessi wird erst im Rostgarten getroffen.
        None
    }

    // Rewind (Thread-Sense): Kippfels ist die Präzisions-Welt – hier zählt
    // Zurückspulen am meisten. Snapshot enthält nur die mutierenden Felder;
    // `tiles`/`anchors` sind nach `build_level()` unveränderlich.
    fn snapshot(&self) -> Option<Vec<u8>> {
        serde_json::to_vec(&KippfelsSnapshot {
            px: self.px,
            py: self.py,
            vx: self.vx,
            vy: self.vy,
            grav_dir: self.grav_dir,
            facing: self.facing,
            spawn_x: self.spawn_x,
            spawn_y: self.spawn_y,
            latched: self.latched,
            mementos: self.mementos,
            collected: self.collected.clone(),
            crystal_collected: self.crystal_collected,
            deaths: self.deaths,
            flash: self.flash,
        })
        .ok()
    }

    fn restore(&mut self, data: &[u8]) {
        if let Ok(s) = serde_json::from_slice::<KippfelsSnapshot>(data) {
            self.px = s.px;
            self.py = s.py;
            self.vx = s.vx;
            self.vy = s.vy;
            self.grav_dir = s.grav_dir;
            self.facing = s.facing;
            self.spawn_x = s.spawn_x;
            self.spawn_y = s.spawn_y;
            self.latched = s.latched;
            self.mementos = s.mementos;
            if s.collected.len() == self.collected.len() {
                self.collected = s.collected;
            }
            self.crystal_collected = s.crystal_collected;
            self.deaths = s.deaths;
            self.flash = s.flash;
        }
    }
}

/// Kompakter Rewind-Snapshot: nur die Felder, die sich im Spielverlauf ändern.
#[derive(Serialize, Deserialize)]
struct KippfelsSnapshot {
    px: f32,
    py: f32,
    vx: f32,
    vy: f32,
    grav_dir: f32,
    facing: f32,
    spawn_x: f32,
    spawn_y: f32,
    latched: Option<usize>,
    mementos: u32,
    collected: Vec<bool>,
    crystal_collected: bool,
    deaths: u32,
    flash: f32,
}

/// Baut das handgesetzte Level. Garantiert begehbar: in keiner Spalte sind
/// Boden- UND Decken-Spikes gleichzeitig gesetzt.
fn build_level() -> (Vec<u8>, Vec<(f32, f32)>) {
    let mut t = vec![T_EMPTY; MAP_W * MAP_H];
    let set = |t: &mut Vec<u8>, x: usize, y: usize, v: u8| {
        if x < MAP_W && y < MAP_H {
            t[y * MAP_W + x] = v;
        }
    };

    // Rahmen: Decke (Reihe 0) und Boden (Reihe MAP_H-1) plus Seitenwände.
    for x in 0..MAP_W {
        set(&mut t, x, 0, T_SOLID);
        set(&mut t, x, MAP_H - 1, T_SOLID);
    }
    for y in 0..MAP_H {
        set(&mut t, 0, y, T_SOLID);
        set(&mut t, MAP_W - 1, y, T_SOLID);
    }

    let floor_body = MAP_H - 2; // Reihe, in der der Körper über dem Boden steht
    let ceil_body = 1; // Reihe direkt unter der Decke

    // Boden-Spikes (über Gruben). Querung: hoch flippen.
    for x in 14..19 {
        set(&mut t, x, floor_body, T_SPIKE);
    }
    for x in 30..35 {
        set(&mut t, x, floor_body, T_SPIKE);
    }
    // Decken-Spikes (zwingen wieder runter) – bewusst NICHT über Boden-Spikes.
    for x in 22..26 {
        set(&mut t, x, ceil_body, T_SPIKE);
    }
    for x in 40..45 {
        set(&mut t, x, ceil_body, T_SPIKE);
    }

    // Ein paar schwebende Plattformen als Würze.
    for x in 24..28 {
        set(&mut t, x, MAP_H - 6, T_SOLID);
    }
    for x in 36..40 {
        set(&mut t, x, 6, T_SOLID);
    }

    // Checkpoint in der Mitte.
    set(&mut t, 28, floor_body, T_CHECKPOINT);

    // Ziel-Kristall ganz rechts auf dem Boden.
    set(&mut t, MAP_W - 4, floor_body, T_CRYSTAL);

    // Optionale Grapple-Anker in höher gelegenen Nischen.
    let anchors = vec![
        (20.0 * TILE + 6.0, 5.0 * TILE),
        (38.0 * TILE + 6.0, 9.0 * TILE),
        (50.0 * TILE + 6.0, 4.0 * TILE),
    ];

    (t, anchors)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Grapple-Pull darf den Körper nie in ein Solid-Tile ziehen – egal aus
    /// welcher freien Startposition in Reichweite.
    #[test]
    fn grapple_never_pulls_into_solid_tiles() {
        let mut w = KippfelsWorld::new();
        let offsets: [(f32, f32); 8] = [
            (0.0, -48.0),
            (0.0, 48.0),
            (-48.0, 0.0),
            (48.0, 0.0),
            (34.0, -34.0),
            (-34.0, 34.0),
            (34.0, 34.0),
            (-34.0, -34.0),
        ];
        let mut checked = 0;
        for idx in 0..w.anchors.len() {
            for (ox, oy) in offsets {
                let (ax, ay) = w.anchors[idx];
                let (sx, sy) = (ax + ox, ay + oy);
                if w.solid_box(sx, sy) {
                    continue;
                }
                w.px = sx;
                w.py = sy;
                w.latched = Some(idx);
                for _ in 0..600 {
                    w.grapple_step(DT);
                    assert!(
                        !w.solid_box(w.px, w.py),
                        "Anker {idx}, Start ({sx},{sy}): Spieler steckt bei ({},{}) im Tile",
                        w.px,
                        w.py
                    );
                    if w.latched.is_none() {
                        break;
                    }
                }
                assert!(w.latched.is_none(), "Pull muss in endlicher Zeit enden");
                checked += 1;
            }
        }
        assert!(checked > 0, "Level hat Anker mit freien Startpositionen");
    }

    /// Spike-Hitbox ist deckungsgleich mit dem gezeichneten Dorn (y+3..y+11),
    /// nicht mit dem vollen Tile.
    #[test]
    fn spike_hitbox_matches_drawn_rect() {
        let mut w = KippfelsWorld::new();
        let (tx, ty) = (0..MAP_W * MAP_H)
            .find(|i| w.tiles[*i] == T_SPIKE)
            .map(|i| (i % MAP_W, i / MAP_W))
            .expect("Level hat Spikes");
        let cx = tx as f32 * TILE + TILE / 2.0;
        let tile_top = ty as f32 * TILE;
        w.px = cx;
        // Körper-Unterkante 2 px im Tile, aber über dem Dorn (beginnt bei +3).
        w.py = tile_top + 2.0 - HALF_H;
        assert!(w.overlaps(T_SPIKE), "altes Verhalten: volles Tile zählt");
        assert!(
            !w.touches_spike(),
            "neues Verhalten: über dem Dorn kein Treffer"
        );
        // Unterkante 4 px im Tile → im Dorn.
        w.py = tile_top + 4.0 - HALF_H;
        assert!(w.touches_spike());
    }

    /// Mementos zählen pro Anker genau einmal, auch bei erneutem Anklinken.
    #[test]
    fn memento_is_counted_once_per_anchor() {
        let mut w = KippfelsWorld::new();
        let (ax, ay) = w.anchors[0];
        assert!(!w.solid_box(ax, ay), "Anker 0 liegt im Freien");
        for _ in 0..3 {
            w.px = ax;
            w.py = ay;
            w.latched = Some(0);
            w.grapple_step(DT);
            assert!(w.latched.is_none());
        }
        assert_eq!(w.mementos, 1, "Memento darf nicht mehrfach zählen");

        // Rewind-Snapshot transportiert den Sammelstand mit.
        let snap = w.snapshot().expect("Kippfels unterstützt Snapshots");
        let mut fresh = KippfelsWorld::new();
        fresh.restore(&snap);
        assert_eq!(fresh.mementos, 1);
        assert!(fresh.collected[0]);
    }
}
