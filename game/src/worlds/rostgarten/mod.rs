// Welt 3: Rostgarten – Der letzte lebende Garten (Tower Defense)
//
// Kern-Mechanik: Klassisches TD. Maschinen-Creeps laufen einen festen Pfad zum
// lebenden Garten (dem Kern). Amigo platziert Türme auf Bau-Feldern und
// verteidigt den Kern über mehrere Wellen.
//
// Arm-Mechanik (Thread-Grip): Zwei benachbarte Türme lassen sich per Faden
// VERBINDEN – verbundene Türme erhalten einen Synergie-Schadensbonus.
//
// Story: Hier trifft Amigo zum ersten Mal auf Bessi (setzt `bessi_found`).
// Belohnung: Lebend-Samen (schaltet das Kabinett frei).

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction};

// Spec: docs/specs/rostgarten-sprites.md (32-Pixel-Felder, Gitter 32×18:
// größer als das Bild, die Kamera folgt dem Bau-Cursor).
const CELL: f32 = 32.0;
const GW: usize = 32;
const GH: usize = 18;

/// Sprites des Rostgartens mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 11] = [
    ("amigo", 64, 64),
    ("rostgarten/boden_0", 32, 32),
    ("rostgarten/boden_1", 32, 32),
    ("rostgarten/boden_2", 32, 32),
    ("rostgarten/boden_3", 32, 32),
    ("rostgarten/pfad_0", 32, 32),
    ("rostgarten/pfad_1", 32, 32),
    ("rostgarten/kern", 32, 48),
    ("rostgarten/turm", 32, 40),
    ("rostgarten/turm_verbunden", 32, 40),
    ("rostgarten/creep", 24, 24),
];
const BODEN: [&str; 4] = [
    "rostgarten/boden_0",
    "rostgarten/boden_1",
    "rostgarten/boden_2",
    "rostgarten/boden_3",
];
const PFAD: [&str; 2] = ["rostgarten/pfad_0", "rostgarten/pfad_1"];
/// Ein Turm ragt 8 Pixel ins Feld darüber, der Kern 16.
const TOWER_HEIGHT: f32 = 40.0;
const CORE_HEIGHT: f32 = 48.0;
const CREEP_SIZE: f32 = 24.0;
/// Ticks je Bild des Creeps (zwei Bilder).
const CREEP_FRAME_TICKS: u32 = 8;

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar). Alle Felder
/// bedeuten „in diesem Tick neu gedrückt“.
#[derive(Debug, Clone, Copy, Default)]
struct RostInput {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    build: bool,
    link: bool,
    /// Intro bestätigen.
    confirm: bool,
    /// Nach der Niederlage neu starten.
    retry: bool,
}

const TOWER_COST: u32 = 20;
const TOWER_RANGE: f32 = 3.125 * CELL;
const TOWER_COOLDOWN: f32 = 0.7;
const TOWER_DAMAGE: f32 = 9.0;
const LINK_DAMAGE_MULT: f32 = 1.5;
const KILL_REWARD: u32 = 6;
const START_ENERGY: u32 = 70;
const CORE_HP_START: i32 = 10;

#[derive(Clone)]
struct Tower {
    col: usize,
    row: usize,
    cooldown: f32,
    /// Indizes verbundener Türme.
    links: Vec<usize>,
    beam: Option<(f32, f32)>,
    beam_timer: f32,
}

#[derive(Clone)]
struct Enemy {
    x: f32,
    y: f32,
    hp: f32,
    max_hp: f32,
    speed: f32,
    wp: usize,
    alive: bool,
}

#[derive(Clone)]
struct Wave {
    count: u32,
    hp: f32,
    speed: f32,
    interval: f32,
    reward: u32,
}

#[derive(Debug, PartialEq)]
enum Phase {
    Intro,
    Spawning,
    Interlude(f32),
    Won,
    Lost,
}

pub struct RostgartenWorld {
    /// true = Bau-Feld, false = Pfad/Kern (nicht bebaubar).
    buildable: Vec<bool>,
    path: Vec<(f32, f32)>,
    core_cell: (usize, usize),

    towers: Vec<Tower>,
    enemies: Vec<Enemy>,
    waves: Vec<Wave>,

    cursor: (usize, usize),
    link_from: Option<usize>,

    energy: u32,
    core_hp: i32,

    phase: Phase,
    wave_index: usize,
    spawned: u32,
    spawn_timer: f32,
    intro_timer: f32,
    completed: bool,
    /// Tick-Zähler für die Bilder der Creeps (nur Darstellung).
    ticks: u32,
    /// Kamera-Mitte in Weltpixeln; folgt dem Bau-Cursor.
    camera_x: f32,
    camera_y: f32,
}

impl Default for RostgartenWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RostgartenWorld {
    pub fn new() -> Self {
        let path_cells = build_path();
        let core_cell = *path_cells.last().unwrap();

        let mut buildable = vec![true; GW * GH];
        for (c, r) in &path_cells {
            buildable[r * GW + c] = false;
        }

        // Pixel-Wegpunkte (Zellzentren).
        let path: Vec<(f32, f32)> = path_cells
            .iter()
            .map(|(c, r)| (*c as f32 * CELL + CELL / 2.0, *r as f32 * CELL + CELL / 2.0))
            .collect();

        let waves = vec![
            Wave {
                count: 8,
                hp: 20.0,
                speed: 1.625 * CELL,
                interval: 0.9,
                reward: KILL_REWARD,
            },
            Wave {
                count: 10,
                hp: 34.0,
                speed: 1.875 * CELL,
                interval: 0.8,
                reward: KILL_REWARD,
            },
            Wave {
                count: 12,
                hp: 48.0,
                speed: 2.125 * CELL,
                interval: 0.7,
                reward: KILL_REWARD + 2,
            },
        ];

        Self {
            buildable,
            path,
            core_cell,
            towers: Vec::new(),
            enemies: Vec::new(),
            waves,
            cursor: (5, 5),
            link_from: None,
            energy: START_ENERGY,
            core_hp: CORE_HP_START,
            phase: Phase::Intro,
            wave_index: 0,
            spawned: 0,
            spawn_timer: 0.0,
            intro_timer: 0.0,
            completed: false,
            ticks: 0,
            camera_x: 5.5 * CELL,
            camera_y: 5.5 * CELL,
        }
    }

    /// Mittelpunkt eines Feldes in Weltpixeln (Gitter-Ecke = Ursprung).
    fn cell_center(col: usize, row: usize) -> (f32, f32) {
        (
            col as f32 * CELL + CELL / 2.0,
            row as f32 * CELL + CELL / 2.0,
        )
    }

    /// Linke obere Ecke des Bildausschnitts in Weltpixeln. Der Bildrand
    /// bleibt im Gitter; der Kamerapunkt liegt an der Bildmitte.
    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (GW as f32 * CELL, GH as f32 * CELL);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }

    /// Auf welcher Seite des Kerns Amigo steht: gegenüber der Seite, von der
    /// der Pfad kommt (+1 rechts, −1 links).
    fn amigo_side(&self) -> f32 {
        let n = self.path.len();
        if n >= 2 && self.path[n - 2].0 > self.path[n - 1].0 {
            -1.0
        } else {
            1.0
        }
    }

    fn tower_at(&self, col: usize, row: usize) -> Option<usize> {
        self.towers
            .iter()
            .position(|t| t.col == col && t.row == row)
    }

    /// Neustart nach Game Over. Das Bessi-Intro läuft nur beim allerersten
    /// Besuch – ist `bessi_found` schon gesetzt, geht es direkt in die erste
    /// Welle (sonst wiederholt sich der Erstkontakt-Text bei jedem Retry).
    fn reset(&mut self, skip_intro: bool) {
        *self = RostgartenWorld::new();
        if skip_intro {
            self.phase = Phase::Spawning;
        }
    }

    /// Schließt die Welt ab, sobald die letzte Welle überstanden ist. Läuft
    /// als Erstes im Update – vor dem ESC-Check –, damit kein Tastendruck im
    /// Frame zwischen `Phase::Won` und `Complete` die Belohnung verschluckt.
    fn try_finish(&mut self, player: &mut PlayerData) -> Option<WorldAction> {
        if self.phase != Phase::Won || self.completed {
            return None;
        }
        self.completed = true;
        // Belohnung nur beim Erstabschluss (kein Item-Farming).
        if !player.inventory.has("living_seed") {
            player.inventory.add("living_seed", 1);
        }
        let stars = if self.core_hp >= CORE_HP_START {
            3
        } else if self.core_hp >= CORE_HP_START / 2 {
            2
        } else {
            1
        };
        Some(WorldAction::Complete { stars })
    }

    /// Ein Simulationsschritt ohne Tastatur. Der Abschluss läuft davor über
    /// `try_finish`.
    fn step(&mut self, input: RostInput, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        self.ticks = self.ticks.wrapping_add(1);

        // Kamera folgt dem Bau-Cursor (auch im Intro und nach dem Ende).
        let (tx, ty) = Self::cell_center(self.cursor.0, self.cursor.1);
        let lerp = (6.0 * dt).min(1.0);
        self.camera_x += (tx - self.camera_x) * lerp;
        self.camera_y += (ty - self.camera_y) * lerp;

        // --- Bessi-Erstkontakt ---
        // Flag erst setzen, wenn die Intro-Einblendung bestätigt/vorbei ist,
        // damit Bessi nicht schon im ersten Frame neben Amigo schwebt.
        if !matches!(self.phase, Phase::Intro) && !player.has_flag("bessi_found") {
            player.set_flag("bessi_found");
        }

        match self.phase {
            Phase::Intro => {
                self.intro_timer += dt;
                if self.intro_timer > 2.5 || input.confirm {
                    self.phase = Phase::Spawning;
                }
                return WorldAction::Continue;
            }
            Phase::Won => {
                // Abschluss ist bereits über try_finish gelaufen.
                return WorldAction::Continue;
            }
            Phase::Lost => {
                if input.retry {
                    self.reset(player.has_flag("bessi_found"));
                }
                return WorldAction::Continue;
            }
            _ => {}
        }

        // --- Bau-Cursor ---
        if input.left && self.cursor.0 > 0 {
            self.cursor.0 -= 1;
        }
        if input.right && self.cursor.0 < GW - 1 {
            self.cursor.0 += 1;
        }
        if input.up && self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        }
        if input.down && self.cursor.1 < GH - 1 {
            self.cursor.1 += 1;
        }

        // --- Turm bauen ---
        if input.build {
            let (c, r) = self.cursor;
            let idx = r * GW + c;
            if self.buildable[idx] && self.tower_at(c, r).is_none() && self.energy >= TOWER_COST {
                self.energy -= TOWER_COST;
                self.towers.push(Tower {
                    col: c,
                    row: r,
                    cooldown: 0.0,
                    links: Vec::new(),
                    beam: None,
                    beam_timer: 0.0,
                });
            }
        }

        // --- Arm: Türme verbinden (Thread-Grip) ---
        if input.link {
            let (c, r) = self.cursor;
            if let Some(t) = self.tower_at(c, r) {
                match self.link_from {
                    None => self.link_from = Some(t),
                    Some(s) if s != t => {
                        // Nur benachbarte Türme (Chebyshev-Distanz 1) verbinden.
                        let a = &self.towers[s];
                        let dc = (a.col as i32 - c as i32).abs();
                        let dr = (a.row as i32 - r as i32).abs();
                        if dc <= 1 && dr <= 1 && !self.towers[s].links.contains(&t) {
                            self.towers[s].links.push(t);
                            self.towers[t].links.push(s);
                        }
                        self.link_from = None;
                    }
                    _ => self.link_from = None,
                }
            } else {
                self.link_from = None;
            }
        }

        // --- Wellen-Spawning ---
        if self.phase == Phase::Spawning {
            let wave = &self.waves[self.wave_index];
            if self.spawned < wave.count {
                self.spawn_timer -= dt;
                if self.spawn_timer <= 0.0 {
                    self.spawn_timer = wave.interval;
                    self.spawned += 1;
                    self.spawn_enemy();
                }
            } else if self.enemies.iter().all(|e| !e.alive) {
                // Welle geschafft.
                if self.wave_index + 1 < self.waves.len() {
                    self.phase = Phase::Interlude(2.0);
                } else {
                    self.phase = Phase::Won;
                }
            }
        } else if let Phase::Interlude(ref mut t) = self.phase {
            *t -= dt;
            if *t <= 0.0 {
                self.wave_index += 1;
                self.spawned = 0;
                self.spawn_timer = 0.0;
                self.phase = Phase::Spawning;
            }
        }

        // --- Creeps bewegen ---
        let mut leaked = 0i32;
        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            if e.wp >= self.path.len() {
                e.alive = false;
                leaked += 1;
                continue;
            }
            let (tx, ty) = self.path[e.wp];
            let dx = tx - e.x;
            let dy = ty - e.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let step = e.speed * dt;
            if dist <= step {
                e.x = tx;
                e.y = ty;
                e.wp += 1;
            } else {
                e.x += dx / dist * step;
                e.y += dy / dist * step;
            }
        }
        if leaked > 0 {
            self.core_hp -= leaked;
            if self.core_hp <= 0 {
                self.core_hp = 0;
                self.phase = Phase::Lost;
            }
        }

        // --- Türme feuern ---
        let tower_count = self.towers.len();
        for i in 0..tower_count {
            self.towers[i].cooldown -= dt;
            if self.towers[i].beam_timer > 0.0 {
                self.towers[i].beam_timer -= dt;
                if self.towers[i].beam_timer <= 0.0 {
                    self.towers[i].beam = None;
                }
            }
            if self.towers[i].cooldown > 0.0 {
                continue;
            }
            let (cx, cy) = Self::cell_center(self.towers[i].col, self.towers[i].row);
            // Nächsten lebenden Creep in Reichweite finden.
            let mut target: Option<usize> = None;
            let mut best_d = TOWER_RANGE;
            for (ei, e) in self.enemies.iter().enumerate() {
                if !e.alive {
                    continue;
                }
                let d = ((e.x - cx).powi(2) + (e.y - cy).powi(2)).sqrt();
                if d <= best_d {
                    best_d = d;
                    target = Some(ei);
                }
            }
            if let Some(ei) = target {
                let dmg = if self.towers[i].links.is_empty() {
                    TOWER_DAMAGE
                } else {
                    TOWER_DAMAGE * LINK_DAMAGE_MULT
                };
                let e = &mut self.enemies[ei];
                e.hp -= dmg;
                self.towers[i].beam = Some((e.x, e.y));
                self.towers[i].beam_timer = 0.08;
                self.towers[i].cooldown = TOWER_COOLDOWN;
                if e.hp <= 0.0 && e.alive {
                    e.alive = false;
                    self.energy += self.waves[self.wave_index].reward;
                }
            }
        }

        // Tote Creeps periodisch entfernen.
        self.enemies.retain(|e| e.alive);

        WorldAction::Continue
    }

    fn spawn_enemy(&mut self) {
        let wave = &self.waves[self.wave_index];
        let (sx, sy) = self.path[0];
        self.enemies.push(Enemy {
            x: sx,
            y: sy,
            hp: wave.hp,
            max_hp: wave.hp,
            speed: wave.speed,
            wp: 1,
            alive: true,
        });
    }
}

impl World for RostgartenWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        player.worlds_visited.insert("rostgarten".into());

        if let Some(action) = self.try_finish(player) {
            return action;
        }

        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let space = ctx.input.pressed(KeyCode::Space);
        let input = RostInput {
            left: ctx.input.pressed(KeyCode::ArrowLeft),
            right: ctx.input.pressed(KeyCode::ArrowRight),
            up: ctx.input.pressed(KeyCode::ArrowUp),
            down: ctx.input.pressed(KeyCode::ArrowDown),
            build: space,
            link: ctx.input.pressed(KeyCode::KeyL),
            confirm: space || ctx.input.pressed(KeyCode::Enter),
            retry: ctx.input.pressed(KeyCode::KeyR),
        };
        self.step(input, player)
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        // Hintergrund: warmes Kupfer über kaltem Stahl.
        ctx.draw_rect(crate::view_rect(), Color::new(0.10, 0.08, 0.07, 1.0));
        // Alles Folgende rechnet in Bildkoordinaten: Welt minus Kamera.
        let (cam_x, cam_y) = self.camera_origin();
        let (ox, oy) = (-cam_x, -cam_y);
        let center = |c: usize, r: usize| {
            let (x, y) = Self::cell_center(c, r);
            (x + ox, y + oy)
        };

        // Gitter
        for r in 0..GH {
            for c in 0..GW {
                let x = ox + c as f32 * CELL;
                let y = oy + r as f32 * CELL;
                if !(crate::VIEW_LEFT - CELL..=crate::VIEW_RIGHT).contains(&x)
                    || !(crate::VIEW_TOP - CELL..=crate::VIEW_BOTTOM).contains(&y)
                {
                    continue;
                }
                let build = self.buildable[r * GW + c];
                let variant = c * 7 + r * 13;
                let (name, col) = if build {
                    (
                        BODEN[variant % BODEN.len()],
                        Color::new(0.16, 0.14, 0.12, 1.0),
                    )
                } else {
                    (
                        PFAD[variant % PFAD.len()],
                        Color::new(0.20, 0.16, 0.10, 1.0),
                    )
                };
                sprite_or(ctx, name, x, y, false, |ctx| {
                    ctx.draw_rect(Rect::new(x, y, CELL - 1.0, CELL - 1.0), col);
                });
            }
        }

        // Kern (lebender Garten): steht auf seinem Feld, ragt nach oben.
        let (ccx, ccy) = center(self.core_cell.0, self.core_cell.1);
        sprite_or(
            ctx,
            "rostgarten/kern",
            ccx - CELL / 2.0,
            ccy + CELL / 2.0 - CORE_HEIGHT,
            false,
            |ctx| {
                let pulse = 0.6 + 0.4 * (player.playtime as f32 * 3.0).sin();
                ctx.draw_rect(
                    Rect::new(ccx - 14.0, ccy - 14.0, 28.0, 28.0),
                    Color::new(0.3, 0.8, 0.4, pulse),
                );
            },
        );

        // Creeps (auf dem Boden, unter Türmen und Fäden)
        for e in &self.enemies {
            if !e.alive {
                continue;
            }
            let half = CREEP_SIZE / 2.0;
            let (ex, ey) = (e.x + ox, e.y + oy);
            let before = ctx.sprites.len();
            let frame = (self.ticks / CREEP_FRAME_TICKS % 2) as usize;
            ctx.draw_frame_ex(
                "rostgarten/creep",
                frame,
                RenderVec2::new(ex - half, ey - half),
                |_| {},
            );
            if ctx.sprites.len() == before {
                ctx.draw_rect(
                    Rect::new(ex - 8.0, ey - 8.0, 16.0, 16.0),
                    Color::new(0.7, 0.3, 0.25, 1.0),
                );
            }
            // HP-Balken
            let frac = (e.hp / e.max_hp).clamp(0.0, 1.0);
            ctx.draw_rect(
                Rect::new(ex - 10.0, ey - 16.0, 20.0, 3.0),
                Color::new(0.2, 0.05, 0.05, 0.9),
            );
            ctx.draw_rect(
                Rect::new(ex - 10.0, ey - 16.0, 20.0 * frac, 3.0),
                Color::new(0.4, 0.9, 0.3, 0.9),
            );
        }

        // Türme, von oben nach unten: untere verdecken die Köpfe der oberen.
        let mut order: Vec<usize> = (0..self.towers.len()).collect();
        order.sort_by_key(|&i| self.towers[i].row);
        for i in order {
            let t = &self.towers[i];
            let (cx, cy) = center(t.col, t.row);
            let linked = !t.links.is_empty();
            let name = if linked {
                "rostgarten/turm_verbunden"
            } else {
                "rostgarten/turm"
            };
            sprite_or(
                ctx,
                name,
                cx - CELL / 2.0,
                cy + CELL / 2.0 - TOWER_HEIGHT,
                false,
                |ctx| {
                    let body = if linked {
                        Color::new(0.85, 0.6, 0.3, 1.0) // verbunden = Kupferglühen
                    } else {
                        Color::new(0.55, 0.55, 0.62, 1.0)
                    };
                    ctx.draw_rect(Rect::new(cx - 10.0, cy - 10.0, 20.0, 20.0), body);
                    ctx.draw_rect(
                        Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0),
                        Color::new(0.2, 0.2, 0.25, 1.0),
                    );
                },
            );
        }

        // Link-Fäden zwischen Türmen und Feuer-Strahlen, über den Türmen.
        // Beide gehen von der Linse aus (16 Pixel über der Feldmitte).
        let dotted = |ctx: &mut DrawContext, a: (f32, f32), b: (f32, f32), col: Color| {
            let steps = (((b.0 - a.0).abs().max((b.1 - a.1).abs())) / 2.0).max(1.0) as i32;
            for s in 0..=steps {
                let f = s as f32 / steps as f32;
                ctx.draw_rect(
                    Rect::new(
                        a.0 + (b.0 - a.0) * f - 1.0,
                        a.1 + (b.1 - a.1) * f - 1.0,
                        2.0,
                        2.0,
                    ),
                    col,
                );
            }
        };
        let lens = |t: &Tower| {
            let (cx, cy) = center(t.col, t.row);
            (cx, cy - 14.0)
        };
        for (i, t) in self.towers.iter().enumerate() {
            for &j in &t.links {
                if j > i {
                    dotted(
                        ctx,
                        lens(t),
                        lens(&self.towers[j]),
                        Color::new(0.9, 0.6, 0.25, 0.8),
                    );
                }
            }
            if let Some(target) = t.beam {
                let target = (target.0 + ox, target.1 + oy);
                dotted(ctx, lens(t), target, Color::new(1.0, 0.9, 0.5, 0.9));
            }
        }

        // Bau-Cursor
        let (cc, cr) = self.cursor;
        let cx = ox + cc as f32 * CELL;
        let cy = oy + cr as f32 * CELL;
        let valid = self.buildable[cr * GW + cc] && self.tower_at(cc, cr).is_none();
        let cur_col = if self.link_from.is_some() {
            Color::new(0.9, 0.6, 0.25, 0.9)
        } else if valid {
            Color::new(0.5, 0.9, 0.5, 0.9)
        } else {
            Color::new(0.9, 0.4, 0.4, 0.9)
        };
        ctx.draw_rect(Rect::new(cx, cy, CELL, 2.0), cur_col);
        ctx.draw_rect(Rect::new(cx, cy + CELL - 2.0, CELL, 2.0), cur_col);
        ctx.draw_rect(Rect::new(cx, cy, 2.0, CELL), cur_col);
        ctx.draw_rect(Rect::new(cx + CELL - 2.0, cy, 2.0, CELL), cur_col);

        // Amigo neben dem Kern (er verteidigt den Garten), dem Pfad zugewandt.
        let side = self.amigo_side();
        let amigo = RenderVec2::new(ccx + side * CELL - 32.0, ccy + CELL / 2.0 - 64.0);
        let before = ctx.sprites.len();
        ctx.draw_frame_ex("amigo", 0, amigo, |s| s.flip_x = side > 0.0);
        if ctx.sprites.len() == before {
            ctx.draw_rect(
                Rect::new(ccx + side * CELL - 8.0, ccy - 10.0, 16.0, 20.0),
                Color::new(0.9, 0.85, 0.7, 1.0),
            );
        }

        // Das Gitter füllt das ganze Bild: dunkle Streifen halten die Schrift
        // oben und unten lesbar.
        let strip = Color::new(0.0, 0.0, 0.0, 0.6);
        ctx.draw_rect(
            Rect::new(crate::VIEW_LEFT, crate::VIEW_TOP, crate::SCREEN_W, 32.0),
            strip,
        );
        ctx.draw_rect(
            Rect::new(
                crate::VIEW_LEFT,
                crate::VIEW_BOTTOM - 20.0,
                crate::SCREEN_W,
                20.0,
            ),
            strip,
        );

        // HUD
        draw_hud(ctx, player, "Rostgarten", &Genre::TowerDefense, locale);
        ctx.draw_text(
            &locale.get_fmt("rostgarten_energy", &[("count", &self.energy.to_string())]),
            100.0,
            crate::HUD_ROW2,
            Color::new(0.9, 0.8, 0.4, 1.0),
        );
        ctx.draw_text(
            &locale.get_fmt("rostgarten_core", &[("count", &self.core_hp.to_string())]),
            180.0,
            crate::HUD_ROW2,
            Color::new(0.4, 0.9, 0.4, 1.0),
        );
        let wave_label = match self.phase {
            Phase::Won => locale.get("rostgarten_won"),
            Phase::Lost => locale.get("rostgarten_lost"),
            _ => locale.get_fmt(
                "rostgarten_wave",
                &[
                    ("current", &(self.wave_index + 1).to_string()),
                    ("total", &self.waves.len().to_string()),
                ],
            ),
        };
        ctx.draw_text(
            &wave_label,
            100.0,
            crate::HUD_ROW1,
            Color::new(0.8, 0.8, 0.8, 0.9),
        );

        match self.phase {
            Phase::Intro => {
                ctx.draw_rect(
                    Rect::new(40.0, 100.0, 400.0, 70.0),
                    Color::new(0.0, 0.0, 0.0, 0.8),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_1"),
                    60.0,
                    116.0,
                    Color::new(0.9, 0.7, 1.0, 1.0),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_2"),
                    60.0,
                    132.0,
                    Color::new(0.8, 0.8, 0.85, 1.0),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_3"),
                    60.0,
                    152.0,
                    Color::new(0.6, 0.6, 0.7, 1.0),
                );
            }
            Phase::Lost => {
                ctx.draw_text(
                    &locale.get("rostgarten_retry"),
                    crate::HINT_X,
                    crate::HINT_Y,
                    Color::new(0.9, 0.5, 0.5, 0.9),
                );
            }
            _ => {
                ctx.draw_text(
                    &locale.get("rostgarten_controls"),
                    crate::HINT_X,
                    crate::HINT_Y,
                    Color::new(0.45, 0.45, 0.5, 0.7),
                );
            }
        }
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        // Während des Erstkontakt-Intros ist Bessi noch nicht "da".
        if self.phase == Phase::Intro {
            return None;
        }
        // Bessi schwebt neben Amigo am Kern.
        let (ccx, ccy) = Self::cell_center(self.core_cell.0, self.core_cell.1);
        let (cam_x, cam_y) = self.camera_origin();
        Some((
            ccx - cam_x + self.amigo_side() * (CELL + 22.0),
            ccy - cam_y - 44.0,
        ))
    }
}

/// Baut den gewundenen Creep-Pfad als Liste von Gitterzellen (col, row).
/// Letzte Zelle ist der Kern.
fn build_path() -> Vec<(usize, usize)> {
    let mut p = Vec::new();
    let push = |c: usize, r: usize, p: &mut Vec<(usize, usize)>| {
        if p.last() != Some(&(c, r)) {
            p.push((c, r));
        }
    };

    // Vier Bahnen (Reihen 2, 6, 10, 14), abwechselnd nach rechts und links,
    // verbunden über die Spalten 28 und 3.
    for c in 0..=28 {
        push(c, 2, &mut p);
    }
    for r in 2..=6 {
        push(28, r, &mut p);
    }
    for c in (3..=28).rev() {
        push(c, 6, &mut p);
    }
    for r in 6..=10 {
        push(3, r, &mut p);
    }
    for c in 3..=28 {
        push(c, 10, &mut p);
    }
    for r in 10..=14 {
        push(28, r, &mut p);
    }
    // Letzte Bahn nach links bis zum Kern.
    for c in (4..=28).rev() {
        push(c, 14, &mut p);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Der Abschluss darf nicht von einem Frame-Fenster abhängen: Sobald
    /// Won gesetzt ist, liefert try_finish genau einmal Complete + Belohnung.
    #[test]
    fn won_phase_completes_exactly_once_with_reward() {
        let mut w = RostgartenWorld::new();
        let mut player = PlayerData::default();
        assert!(w.try_finish(&mut player).is_none(), "vor dem Sieg nichts");

        w.phase = Phase::Won;
        match w.try_finish(&mut player) {
            Some(WorldAction::Complete { stars }) => assert!((1..=3).contains(&stars)),
            other => panic!("erwartet Complete, bekam {:?}", other),
        }
        assert!(player.inventory.has("living_seed"));
        assert!(
            w.try_finish(&mut player).is_none(),
            "nur einmal abschließen"
        );
        assert_eq!(player.inventory.count("living_seed"), 1);
    }

    /// Retry nach Game Over wiederholt den Bessi-Erstkontakt nicht, wenn
    /// Bessi schon gefunden wurde; Bessi wird im Intro nicht gezeichnet.
    #[test]
    fn reset_skips_intro_once_bessi_is_found() {
        let mut w = RostgartenWorld::new();
        let player = PlayerData::default();
        assert_eq!(w.phase, Phase::Intro);
        assert!(w.companion_pos(&player).is_none(), "im Intro keine Bessi");

        w.phase = Phase::Lost;
        w.reset(false);
        assert_eq!(w.phase, Phase::Intro, "Erstbesuch: Intro bleibt");

        w.phase = Phase::Lost;
        w.reset(true);
        assert_eq!(w.phase, Phase::Spawning, "Retry: direkt in die Welle");
        assert!(w.companion_pos(&player).is_some());
    }

    // --- ADR-002 Schritt 3 (docs/specs/rostgarten-sprites.md) ---

    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    const TEX0: u32 = 800;

    fn tex(name: &str) -> TextureId {
        let i = SPRITES
            .iter()
            .position(|s| s.0 == name)
            .unwrap_or(SPRITES.len());
        TextureId(TEX0 + i as u32)
    }

    fn ctx_with_sprites() -> GameContext {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        for (name, w, h) in SPRITES {
            ctx.register_sprite_texture(name.to_string(), tex(name), w, h);
        }
        ctx
    }

    fn draw_list(w: &RostgartenWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
        let mut sprites = Vec::new();
        {
            let mut d = DrawContext::new(
                &mut sprites,
                ctx,
                RenderVec2::new(crate::DESIGN_CX, crate::DESIGN_CY),
                crate::SCREEN_W,
                crate::SCREEN_H,
                1.0,
                TextureId(0),
            );
            w.draw(&mut d, &PlayerData::default(), &GameLocale::load_embedded());
        }
        sprites
    }

    fn all<'a>(list: &'a [SpriteInstance], name: &str) -> Vec<&'a SpriteInstance> {
        list.iter().filter(|s| s.texture_id == tex(name)).collect()
    }

    fn idle() -> RostInput {
        RostInput::default()
    }

    /// Bewegt den Cursor Schritt für Schritt auf ein Feld.
    fn cursor_to(w: &mut RostgartenWorld, p: &mut PlayerData, col: usize, row: usize) {
        while w.cursor != (col, row) {
            let input = RostInput {
                left: w.cursor.0 > col,
                right: w.cursor.0 < col,
                up: w.cursor.1 > row,
                down: w.cursor.1 < row,
                ..idle()
            };
            w.step(input, p);
        }
    }

    #[test]
    fn ac01_grid_is_larger_than_the_view_and_the_camera_follows_the_cursor() {
        assert_eq!((CELL, GW, GH), (32.0, 32, 18));
        let (mw, mh) = (GW as f32 * CELL, GH as f32 * CELL);
        assert!(mw > crate::SCREEN_W * 1.5 && mh > crate::SCREEN_H * 1.5);
        let mut p = PlayerData::default();
        for target in [(0, 0), (GW - 1, 0), (0, GH - 1), (GW - 1, GH - 1), (16, 9)] {
            let mut w = RostgartenWorld::new();
            w.phase = Phase::Spawning;
            cursor_to(&mut w, &mut p, target.0, target.1);
            for _ in 0..180 {
                w.step(idle(), &mut p);
            }
            let (ox, oy) = w.camera_origin();
            assert!(ox + crate::VIEW_LEFT >= 0.0 && ox + crate::VIEW_RIGHT <= mw);
            assert!(oy + crate::VIEW_TOP >= 0.0 && oy + crate::VIEW_BOTTOM <= mh);
            // Das Cursor-Feld liegt ganz im Bild.
            let (cx, cy) = RostgartenWorld::cell_center(target.0, target.1);
            let (sx, sy) = (cx - ox, cy - oy);
            assert!(
                (crate::VIEW_LEFT + CELL / 2.0..=crate::VIEW_RIGHT - CELL / 2.0).contains(&sx),
                "{target:?}"
            );
            assert!(
                (crate::VIEW_TOP + CELL / 2.0..=crate::VIEW_BOTTOM - CELL / 2.0).contains(&sy),
                "{target:?}"
            );
        }
        // In der Kartenmitte steht der Cursor in der Bildmitte.
        let mut w = RostgartenWorld::new();
        w.phase = Phase::Spawning;
        cursor_to(&mut w, &mut p, 16, 9);
        for _ in 0..240 {
            w.step(idle(), &mut p);
        }
        let (ox, oy) = w.camera_origin();
        let (cx, cy) = RostgartenWorld::cell_center(16, 9);
        assert!((cx - ox - crate::DESIGN_CX).abs() < 0.5);
        assert!((cy - oy - crate::DESIGN_CY).abs() < 0.5);
    }

    #[test]
    fn ac02_path_is_connected_from_the_left_edge_to_the_core() {
        let cells = build_path();
        assert_eq!(cells[0].0, 0, "beginnt am linken Rand");
        for pair in cells.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let d = a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
            assert_eq!(d, 1, "{a:?} -> {b:?}");
        }
        assert!(cells.iter().all(|&(c, r)| c < GW && r < GH));
        let w = RostgartenWorld::new();
        assert_eq!(w.core_cell, *cells.last().unwrap());
        assert!(cells.iter().all(|&(c, r)| !w.buildable[r * GW + c]));
        // Vier waagerechte Bahnen: Reihen, in denen mindestens 20 Pfadfelder liegen.
        let lanes = (0..GH)
            .filter(|&r| cells.iter().filter(|c| c.1 == r).count() >= 20)
            .count();
        assert_eq!(lanes, 4);
        assert_eq!(cells.len(), 115, "vier Bahnen und drei Verbindungen");
        let mut unique = cells.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), cells.len(), "kein Feld doppelt");
    }

    #[test]
    fn ac03_range_and_speeds_keep_their_field_values() {
        assert_eq!(TOWER_RANGE / CELL, 3.125);
        let w = RostgartenWorld::new();
        let speeds: Vec<f32> = w.waves.iter().map(|v| v.speed / CELL).collect();
        assert_eq!(speeds, [1.625, 1.875, 2.125]);
    }

    /// AC-04: Referenzspieler – baut nach festem Plan, verbindet Nachbarn.
    #[test]
    fn ac04_reference_player_survives_all_three_waves() {
        let mut w = RostgartenWorld::new();
        let mut p = PlayerData::default();
        w.step(
            RostInput {
                confirm: true,
                ..idle()
            },
            &mut p,
        );
        assert_eq!(w.phase, Phase::Spawning);
        // Paare zwischen den Bahnen; jedes Paar wird verbunden.
        let plan = [
            (14, 4),
            (15, 4),
            (14, 8),
            (15, 8),
            (14, 12),
            (15, 12),
            (20, 4),
            (21, 4),
        ];
        let mut built = 0;
        for _ in 0..60 * 240 {
            if built < plan.len() && w.energy >= TOWER_COST {
                let (c, r) = plan[built];
                cursor_to(&mut w, &mut p, c, r);
                w.step(
                    RostInput {
                        build: true,
                        ..idle()
                    },
                    &mut p,
                );
                built += 1;
                if built % 2 == 0 {
                    // Mit dem linken Nachbarn verbinden.
                    let link = RostInput {
                        link: true,
                        ..idle()
                    };
                    w.step(link, &mut p);
                    cursor_to(&mut w, &mut p, c - 1, r);
                    w.step(link, &mut p);
                }
            } else {
                w.step(idle(), &mut p);
            }
            if matches!(w.phase, Phase::Won | Phase::Lost) {
                break;
            }
        }
        assert_eq!(
            w.phase,
            Phase::Won,
            "Kern {} nach Welle {}",
            w.core_hp,
            w.wave_index + 1
        );
        assert!(
            w.towers.iter().any(|t| !t.links.is_empty()),
            "Türme verbunden"
        );
        match w.try_finish(&mut p) {
            Some(WorldAction::Complete { stars }) => assert!(stars >= 2, "{stars} Sterne"),
            other => panic!("erwartet Complete, bekam {other:?}"),
        }
    }

    #[test]
    fn ac05_without_towers_the_core_falls() {
        let mut w = RostgartenWorld::new();
        let mut p = PlayerData::default();
        for _ in 0..60 * 240 {
            w.step(idle(), &mut p);
            if w.phase == Phase::Lost {
                break;
            }
        }
        assert_eq!(w.phase, Phase::Lost);
        assert_eq!(w.core_hp, 0);
        assert!(w.try_finish(&mut p).is_none());
    }

    #[test]
    fn ac06_ac07_sprites_when_loaded_rectangles_otherwise() {
        let mut w = RostgartenWorld::new();
        let mut p = PlayerData::default();
        w.phase = Phase::Spawning;
        w.energy = 60;
        for (c, r) in [(8, 4), (9, 4), (5, 8)] {
            cursor_to(&mut w, &mut p, c, r);
            w.step(
                RostInput {
                    build: true,
                    ..idle()
                },
                &mut p,
            );
        }
        let link = RostInput {
            link: true,
            ..idle()
        };
        cursor_to(&mut w, &mut p, 8, 4);
        w.step(link, &mut p);
        cursor_to(&mut w, &mut p, 9, 4);
        w.step(link, &mut p);
        // Kamera zur Ruhe kommen lassen; Kern und Amigo liegen links unten.
        cursor_to(&mut w, &mut p, 6, 9);
        for _ in 0..120 {
            w.step(idle(), &mut p);
        }
        assert!(!w.enemies.is_empty(), "die erste Welle läuft");

        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let ground: usize = BODEN.iter().map(|n| all(&list, n).len()).sum();
        let path: usize = PFAD.iter().map(|n| all(&list, n).len()).sum();
        // Sichtbar sind 20 Spalten und 12 angeschnittene Reihen, nicht das ganze Gitter.
        assert!(
            ground > 150 && path > 30,
            "{ground} Baufelder, {path} Pfadfelder"
        );
        assert!(ground + path < GW * GH / 2);
        let (ox, oy) = w.camera_origin();
        assert_eq!(all(&list, "rostgarten/turm_verbunden").len(), 2);
        let plain = all(&list, "rostgarten/turm");
        assert_eq!(plain.len(), 1);
        // AC-07: Fuß auf dem Feld (5, 8), 8 Pixel ins Feld darüber.
        assert_eq!((plain[0].width, plain[0].height), (32.0, 40.0));
        assert!((plain[0].x - (5.0 * CELL - ox)).abs() < 0.01);
        assert!((plain[0].y + plain[0].height - (9.0 * CELL - oy)).abs() < 0.01);
        assert_eq!(all(&list, "rostgarten/kern").len(), 1);
        assert_eq!(all(&list, "rostgarten/creep").len(), w.enemies.len());
        let amigo = all(&list, "amigo");
        assert_eq!(amigo.len(), 1);
        assert_eq!((amigo[0].width, amigo[0].height), (64.0, 64.0));
        let (core_x, core_y) = RostgartenWorld::cell_center(w.core_cell.0, w.core_cell.1);
        assert!((amigo[0].y + amigo[0].height - (core_y + CELL / 2.0 - oy)).abs() < 0.01);
        // Der Pfad kommt von rechts, also steht Amigo links vom Kern.
        assert!(amigo[0].x + amigo[0].width / 2.0 < core_x - ox);

        // Der Creep wechselt alle 8 Ticks das Bild (uv verschiebt sich nicht bei
        // einem Ein-Bild-Testsprite, darum prüfen wir den Zähler).
        let t0 = w.ticks;
        w.step(idle(), &mut p);
        assert_eq!(w.ticks, t0 + 1);
        assert_eq!(CREEP_FRAME_TICKS, 8);

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 200, "nur {} Rechtecke", rects.len());
    }
}
