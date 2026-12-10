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

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

// Spec: docs/specs/rostgarten-sprites.md (32-Pixel-Felder, Gitter 32×18:
// größer als das Bild, die Kamera folgt dem Bau-Cursor).
const CELL: f32 = 32.0;

/// Name der Level-Datei unter `assets/levels/` (ADR-003; Spec:
/// docs/specs/rostgarten-level-daten.md).
pub const LEVEL_NAME: &str = "rostgarten";
/// Die Level-Datei, eingebettet für Tests und als Rückfall ohne Platte.
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/rostgarten.amigo");
const LAYER_GROUND: &str = "boden";
const LAYER_PATH: &str = "pfad";
/// Der Weg der Creeps: nur seine Eckpunkte, der letzte ist der Kern.
const PATH_CREEPS: &str = "creeps";
const ENTITY_CURSOR: &str = "cursor_start";
/// Start des Bau-Cursors, wenn das Level keinen nennt.
const DEFAULT_CURSOR: (usize, usize) = (5, 5);

/// Kachelblatt für Spiel und Editor: ein Bild je Feld, Kachel-Nummer im
/// Level = Bild + 1. Bilder 0–3: Boden, 4–5: Pfad.
const TILESET: &str = "rostgarten/tiles";
const FRAME_PATH: usize = 4;

/// Bild einer Kachel innerhalb ihrer Gruppe; Unbekanntes wird das erste.
fn variant(id: u16, first: u16, count: u16) -> usize {
    if (first..first + count).contains(&id) {
        (id - first) as usize
    } else {
        0
    }
}

/// Sprites des Rostgartens mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 6] = [
    ("amigo", 64, 64),
    (TILESET, 192, 32),
    ("rostgarten/kern", 32, 48),
    ("rostgarten/turm", 32, 40),
    ("rostgarten/turm_verbunden", 32, 40),
    ("rostgarten/creep", 24, 24),
];
/// Ein Turm ragt 8 Pixel ins Feld darüber, der Kern 16.
const TOWER_HEIGHT: f32 = 40.0;
const CORE_HEIGHT: f32 = 48.0;
const CREEP_SIZE: f32 = 24.0;
/// Ticks je Bild des Creeps (zwei Bilder).
const CREEP_FRAME_TICKS: u32 = 8;

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar). Alle Felder
/// bedeuten „in diesem Tick neu gedrückt“.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RostInput {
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

#[derive(Clone, Debug)]
struct Tower {
    col: usize,
    row: usize,
    cooldown: f32,
    /// Indizes verbundener Türme.
    links: Vec<usize>,
    beam: Option<(f32, f32)>,
    beam_timer: f32,
}

#[derive(Clone, Debug)]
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
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    /// Gittergröße in Feldern.
    width: usize,
    height: usize,
    /// Pro Feld: Bild im Kachelblatt (Boden oder Pfad).
    ground: Vec<usize>,
    /// Feld, auf dem der Bau-Cursor beginnt.
    cursor_start: (usize, usize),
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
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht ein Garten mit einer einzigen Bahn statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Rostgarten: eingebettetes Level unbrauchbar ({e}), eine Bahn");
                Self::single_lane()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbarer Rostgarten bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != CELL {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, CELL as u32
            ));
        }
        let (width, height) = (level.width as usize, level.height as usize);
        if width == 0 || height == 0 {
            return Err("Gitter ohne Felder".into());
        }
        let cells = width * height;
        let layer = |name: &str| {
            level
                .find_layer(name)
                .filter(|l| l.tiles.len() == cells)
                .map(|l| l.tiles.as_slice())
        };
        let Some(ground_ids) = layer(LAYER_GROUND) else {
            return Err(format!(
                "Ebene `{LAYER_GROUND}` fehlt oder hat die falsche Größe"
            ));
        };
        let path_ids = layer(LAYER_PATH);
        let cell = |(x, y): (f32, f32)| {
            (
                ((x / CELL).floor().max(0.0) as usize).min(width - 1),
                ((y / CELL).floor().max(0.0) as usize).min(height - 1),
            )
        };

        let Some(route) = level.find_path(PATH_CREEPS) else {
            return Err(format!("Pfad `{PATH_CREEPS}` fehlt"));
        };
        if route.points.len() < 2 {
            return Err(format!(
                "Pfad `{PATH_CREEPS}` braucht mindestens zwei Punkte"
            ));
        }
        // Die Felder zwischen den Eckpunkten auffüllen.
        let mut path_cells: Vec<(usize, usize)> = vec![cell(route.points[0])];
        for &point in &route.points[1..] {
            let (tc, tr) = cell(point);
            let (mut c, mut r) = path_cells[path_cells.len() - 1];
            if c != tc && r != tr {
                return Err(format!(
                    "Pfad `{PATH_CREEPS}`: Abschnitt von ({c},{r}) nach ({tc},{tr}) ist schräg"
                ));
            }
            while (c, r) != (tc, tr) {
                c = if c < tc {
                    c + 1
                } else {
                    c - usize::from(c > tc)
                };
                r = if r < tr {
                    r + 1
                } else {
                    r - usize::from(r > tr)
                };
                path_cells.push((c, r));
            }
        }
        if path_cells.len() < 2 {
            return Err(format!("Pfad `{PATH_CREEPS}` hat keine Länge"));
        }

        let mut buildable: Vec<bool> = (0..cells)
            .map(|i| path_ids.is_none_or(|l| l[i] == 0))
            .collect();
        for &(c, r) in &path_cells {
            buildable[r * width + c] = false;
        }
        let ground = (0..cells)
            .map(|i| match path_ids.map_or(0, |l| l[i]) {
                0 => variant(ground_ids[i], 1, FRAME_PATH as u16),
                id => FRAME_PATH + variant(id, FRAME_PATH as u16 + 1, 2),
            })
            .collect();
        let cursor_start = match level.spawn_points(ENTITY_CURSOR).first() {
            Some(&point) => cell(point),
            None => (
                DEFAULT_CURSOR.0.min(width - 1),
                DEFAULT_CURSOR.1.min(height - 1),
            ),
        };
        let mut world = Self::assemble(
            (width, height),
            buildable,
            ground,
            &path_cells,
            cursor_start,
        );
        world.extra = extra_layers(level, &["boden", "pfad"]);
        Ok(world)
    }

    /// Eine einzige Bahn quer durch ein kleines Gitter: nur der Rückfall von `new`.
    fn single_lane() -> Self {
        let (width, height) = (20usize, 12usize);
        let path_cells: Vec<(usize, usize)> = (0..width - 2).map(|c| (c, 6)).collect();
        let on_path = |i: usize| i / width == 6 && i % width < width - 2;
        Self::assemble(
            (width, height),
            (0..width * height).map(|i| !on_path(i)).collect(),
            (0..width * height)
                .map(|i| if on_path(i) { FRAME_PATH } else { 0 })
                .collect(),
            &path_cells,
            DEFAULT_CURSOR,
        )
    }

    /// Setzt eine frische Partie auf diesem Gitter auf. `path_cells` hat
    /// mindestens ein Feld; das letzte ist der Kern.
    fn assemble(
        (width, height): (usize, usize),
        buildable: Vec<bool>,
        ground: Vec<usize>,
        path_cells: &[(usize, usize)],
        cursor_start: (usize, usize),
    ) -> Self {
        let core_cell = path_cells.last().copied().unwrap_or((0, 0));

        // Pixel-Wegpunkte (Zellzentren).
        let path: Vec<(f32, f32)> = path_cells
            .iter()
            .map(|&(c, r)| Self::cell_center(c, r))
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

        let (camera_x, camera_y) = Self::cell_center(cursor_start.0, cursor_start.1);
        Self {
            extra: Vec::new(),
            width,
            height,
            ground,
            cursor_start,
            buildable,
            path,
            core_cell,
            towers: Vec::new(),
            enemies: Vec::new(),
            waves,
            cursor: cursor_start,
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
            camera_x,
            camera_y,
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
        let (mw, mh) = (self.width as f32 * CELL, self.height as f32 * CELL);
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
        // Dasselbe Gitter noch einmal, auch wenn es von der Platte kam.
        let path_cells: Vec<(usize, usize)> = self
            .path
            .iter()
            .map(|&(x, y)| ((x / CELL) as usize, (y / CELL) as usize))
            .collect();
        let extra = std::mem::take(&mut self.extra);
        *self = Self::assemble(
            (self.width, self.height),
            std::mem::take(&mut self.buildable),
            std::mem::take(&mut self.ground),
            &path_cells,
            self.cursor_start,
        );
        self.extra = extra;
        if skip_intro {
            self.phase = Phase::Spawning;
        }
    }

    /// Baut die Welt aus der Level-Datei auf der Platte neu und meldet, ob
    /// das gelang. Schlägt das Laden oder Bauen fehl, bleibt die bisherige
    /// Welt.
    fn reload_from_disk(&mut self, ctx: &GameContext) -> bool {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|level| Self::from_level(&level))
        {
            Ok(world) => {
                *self = world;
                true
            }
            Err(e) => {
                eprintln!("Rostgarten: Level nicht übernommen ({e})");
                false
            }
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
        // Das Intro gehört zum allerersten Besuch. Eine frisch aufgebaute
        // Welt kennt den Spieler noch nicht und startet deshalb im Intro;
        // ist Bessi schon gefunden, geht es direkt in die erste Welle.
        if matches!(self.phase, Phase::Intro) && player.has_flag("bessi_found") {
            self.phase = Phase::Spawning;
        }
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
        if input.right && self.cursor.0 < self.width - 1 {
            self.cursor.0 += 1;
        }
        if input.up && self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        }
        if input.down && self.cursor.1 < self.height - 1 {
            self.cursor.1 += 1;
        }

        // --- Turm bauen ---
        if input.build {
            let (c, r) = self.cursor;
            let idx = r * self.width + c;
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
    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        // Alles, was sich im Spielverlauf ändert; Karte und Wellenplan
        // stehen im Level. `ticks` zählt nur die Bilder der Creeps.
        h.dbg(&self.towers)
            .dbg(&self.enemies)
            .dbg(&self.cursor)
            .dbg(&self.link_from)
            .u(u64::from(self.energy))
            .i(i64::from(self.core_hp))
            .dbg(&self.phase)
            .u(self.wave_index as u64)
            .u(u64::from(self.spawned))
            .f(self.spawn_timer)
            .f(self.intro_timer)
            .b(self.completed)
            .f(self.camera_x)
            .f(self.camera_y);
        Some(h.finish())
    }

    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[ENTITY_CURSOR]);
        // Liegt die Level-Datei auf der Platte, gilt sie (so wirken Änderungen
        // aus dem Editor); sonst bleibt die eingebettete Fassung aus `new`.
        if ctx
            .assets
            .base_path()
            .join("levels")
            .join(format!("{LEVEL_NAME}.amigo"))
            .is_file()
        {
            self.reload_from_disk(ctx);
        }
    }

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Ein geändertes Level beginnt die Partie von vorn; das Bessi-Intro
        // läuft dabei nicht noch einmal.
        if ctx.level_reloaded(LEVEL_NAME)
            && self.reload_from_disk(ctx)
            && player.has_flag("bessi_found")
        {
            self.phase = Phase::Spawning;
        }
        player.worlds_visited.insert("rostgarten".into());

        if let Some(action) = self.try_finish(player) {
            return action;
        }

        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let input = RostInput {
            left: input::pressed(ctx, act::LEFT),
            right: input::pressed(ctx, act::RIGHT),
            up: input::pressed(ctx, act::UP),
            down: input::pressed(ctx, act::DOWN),
            build: input::pressed(ctx, act::ACTION),
            link: input::pressed(ctx, act::LINK),
            confirm: input::pressed(ctx, act::CONFIRM),
            retry: input::pressed(ctx, act::RESPAWN),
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
        for r in 0..self.height {
            for c in 0..self.width {
                let x = ox + c as f32 * CELL;
                let y = oy + r as f32 * CELL;
                if !(crate::VIEW_LEFT - CELL..=crate::VIEW_RIGHT).contains(&x)
                    || !(crate::VIEW_TOP - CELL..=crate::VIEW_BOTTOM).contains(&y)
                {
                    continue;
                }
                let frame = self.ground[r * self.width + c];
                let before = ctx.sprites.len();
                ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |_| {});
                if ctx.sprites.len() == before {
                    let col = if self.buildable[r * self.width + c] {
                        Color::new(0.16, 0.14, 0.12, 1.0)
                    } else {
                        Color::new(0.20, 0.16, 0.10, 1.0)
                    };
                    ctx.draw_rect(Rect::new(x, y, CELL - 1.0, CELL - 1.0), col);
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, CELL, TILESET, (cam_x, cam_y));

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
        let valid = self.buildable[cr * self.width + cc] && self.tower_at(cc, cr).is_none();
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
        draw_hud(ctx, player, "rostgarten", &Genre::TowerDefense, locale);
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

    /// Auch ein erneuter Besuch (frisch aufgebaute Welt) wiederholt den
    /// Erstkontakt nicht: Vorher startete jede neue Welt im Intro, zeigte
    /// „Bessi gesellt sich zu dir“ erneut und blendete Bessi dafür aus.
    #[test]
    fn revisit_skips_intro_once_bessi_is_found() {
        let mut w = RostgartenWorld::new();
        let mut player = PlayerData::default();
        player.set_flag("bessi_found");

        w.step(RostInput::default(), &mut player);

        assert_ne!(w.phase, Phase::Intro, "Wiederbesuch: kein Intro");
        assert!(w.companion_pos(&player).is_some(), "Bessi ist sofort da");

        // Der Erstbesuch behält sein Intro.
        let mut first = RostgartenWorld::new();
        let mut newcomer = PlayerData::default();
        first.step(RostInput::default(), &mut newcomer);
        assert_eq!(first.phase, Phase::Intro);
        assert!(!newcomer.has_flag("bessi_found"));
    }

    // --- ADR-002 Schritt 3 (docs/specs/rostgarten-sprites.md) ---

    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const TEX0: u32 = 800;
    /// Bilder im Kachelblatt.
    const TILE_FRAMES: usize = 6;

    // Das frühere Gitter, nur noch als Vergleich für die Level-Datei.
    const GW: usize = 32;
    const GH: usize = 18;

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

    /// Bild des Kachelblatts, das dieser Eintrag zeichnet.
    fn frame_of(s: &SpriteInstance) -> Option<usize> {
        (s.texture_id == tex(TILESET)).then(|| (s.uv_x * TILE_FRAMES as f32).round() as usize)
    }

    fn tiles_of(list: &[SpriteInstance], frames: std::ops::Range<usize>) -> usize {
        list.iter()
            .filter(|s| frame_of(s).is_some_and(|f| frames.contains(&f)))
            .count()
    }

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
            if name != TILESET {
                ctx.register_sprite_texture(name.to_string(), tex(name), w, h);
                continue;
            }
            let n = TILE_FRAMES as f32;
            let frames = (0..TILE_FRAMES as u32)
                .map(|i| SpriteFrame {
                    x: i * 32,
                    y: 0,
                    w: 32,
                    h: 32,
                    uv: Rect::new(i as f32 / n, 0.0, 1.0 / n, 1.0),
                    origin: [0.0, 0.0],
                })
                .collect();
            ctx.register_sprite(
                name.to_string(),
                SpriteEntry {
                    texture: tex(name),
                    size: (w, h),
                    frames,
                    atlas: false,
                },
            );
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

    impl crate::replay::ReplayWorld for RostgartenWorld {
        type Input = RostInput;

        fn replay_step(&mut self, input: RostInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    type RostTape = crate::replay::Tape<RostInput>;

    /// Wie `cursor_to`, aber über das Band.
    fn taped_cursor_to(
        tape: &mut RostTape,
        w: &mut RostgartenWorld,
        p: &mut PlayerData,
        col: usize,
        row: usize,
    ) {
        while w.cursor != (col, row) {
            let input = RostInput {
                left: w.cursor.0 > col,
                right: w.cursor.0 < col,
                up: w.cursor.1 > row,
                down: w.cursor.1 < row,
                ..idle()
            };
            tape.step(w, input, p);
        }
    }

    /// AC-04: Referenzspieler – baut nach festem Plan, verbindet Nachbarn.
    /// Seine Eingaben laufen über das Band (Spec replays).
    fn reference_run() -> crate::replay::Recording<RostInput> {
        let mut w = RostgartenWorld::new();
        let mut p = PlayerData::default();
        let mut tape = RostTape::new(&p);
        tape.step(
            &mut w,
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
                taped_cursor_to(&mut tape, &mut w, &mut p, c, r);
                tape.step(
                    &mut w,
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
                    tape.step(&mut w, link, &mut p);
                    taped_cursor_to(&mut tape, &mut w, &mut p, c - 1, r);
                    tape.step(&mut w, link, &mut p);
                }
            } else {
                tape.step(&mut w, idle(), &mut p);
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
        tape.finish()
    }

    #[test]
    fn ac04_reference_player_survives_all_three_waves() {
        reference_run();
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_rostgarten_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("rostgarten", &fresh, RostgartenWorld::new);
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
        let ground = tiles_of(&list, 0..FRAME_PATH);
        let path = tiles_of(&list, FRAME_PATH..TILE_FRAMES);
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

    // --- Level aus der .amigo-Datei (Spec rostgarten-level-daten) -------------

    fn level() -> LoadedLevel {
        load_level_from_str(LEVEL_SOURCE).expect("eingebettetes Level")
    }

    /// Das Level mit einer Änderung am RON-Text, neu geladen.
    fn changed(from: &str, to: &str) -> Result<LoadedLevel, String> {
        assert!(LEVEL_SOURCE.contains(from), "{from} nicht in der Datei");
        load_level_from_str(&LEVEL_SOURCE.replacen(from, to, 1))
    }

    /// Die Felder, über die die Creeps laufen.
    fn route(w: &RostgartenWorld) -> Vec<(usize, usize)> {
        w.path
            .iter()
            .map(|&(x, y)| ((x / CELL) as usize, (y / CELL) as usize))
            .collect()
    }

    #[test]
    fn level_ac01_file_is_a_valid_engine_level_with_the_expected_parts() {
        let l = level();
        assert_eq!((l.width, l.height, l.tile_size), (32, 18, 32));
        for layer in [LAYER_GROUND, LAYER_PATH] {
            assert!(l.find_layer(layer).is_some(), "Ebene {layer}");
        }
        let creeps = l.find_path(PATH_CREEPS).expect("Pfad creeps");
        assert_eq!(creeps.points.len(), 8, "nur die Eckpunkte");
        assert!(!creeps.closed);
        assert_eq!(l.spawn_points(ENTITY_CURSOR).len(), 1);
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_garden() {
        let w = RostgartenWorld::new();
        let former = build_path();
        assert_eq!((w.width, w.height), (GW, GH));
        assert_eq!(route(&w), former);
        assert_eq!(w.core_cell, (4, 14));
        assert_eq!(w.buildable.len(), GW * GH);
        for (i, &buildable) in w.buildable.iter().enumerate() {
            let on_path = former.contains(&(i % GW, i / GW));
            assert_eq!(buildable, !on_path, "Feld ({},{})", i % GW, i / GW);
        }
        assert_eq!((w.cursor, w.cursor_start), ((5, 5), (5, 5)));
        assert_eq!((w.camera_x, w.camera_y), (5.5 * CELL, 5.5 * CELL));
    }

    #[test]
    fn level_ac03_frames_come_from_the_layers() {
        let l = level();
        let ctx = ctx_with_sprites();
        let mut w = RostgartenWorld::new();
        let (mut ground, mut path) = (0, 0);
        for cursor in [(5, 5), (26, 12)] {
            w.cursor = cursor;
            (w.camera_x, w.camera_y) = RostgartenWorld::cell_center(cursor.0, cursor.1);
            let list = draw_list(&w, &ctx);
            let (ox, oy) = w.camera_origin();
            for s in &list {
                let Some(frame) = frame_of(s) else { continue };
                let c = ((s.x + ox) / CELL).round() as u32;
                let r = ((s.y + oy) / CELL).round() as u32;
                if frame < FRAME_PATH {
                    assert_eq!(l.tile_at_layer(LAYER_PATH, c, r), 0, "Boden ({c},{r})");
                    assert_eq!(l.tile_at_layer(LAYER_GROUND, c, r) as usize, frame + 1);
                    ground += 1;
                } else {
                    assert_eq!(
                        l.tile_at_layer(LAYER_PATH, c, r) as usize,
                        frame + 1,
                        "Pfad ({c},{r})"
                    );
                    path += 1;
                }
            }
        }
        assert!(ground > 300 && path > 60, "{ground} Boden, {path} Pfad");
    }

    #[test]
    fn level_ac04_unusable_levels_are_rejected_with_a_reason() {
        let reason = |l: Result<LoadedLevel, String>| match l
            .and_then(|l| RostgartenWorld::from_level(&l))
        {
            Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
            Err(e) => e,
        };
        assert!(reason(changed("name: \"creeps\"", "name: \"wind\"")).contains("creeps"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        assert!(reason(changed("name: \"boden\"", "name: \"sand\"")).contains("boden"));
        // Schräg: der zweite Eckpunkt rutscht eine Reihe tiefer.
        let slanted = reason(changed("(912.0, 80.0)", "(912.0, 112.0)"));
        assert!(slanted.contains("schräg"), "{slanted}");
        let mut short = level();
        short.paths[0].points.truncate(1);
        let short = reason(Ok(short));
        assert!(short.contains("zwei Punkte"), "{short}");
    }

    #[test]
    fn level_ac06_retry_keeps_a_changed_level() {
        // Ein Level mit kürzerem Weg: nur die erste Bahn.
        let mut l = level();
        l.paths[0].points.truncate(2);
        let mut w = RostgartenWorld::from_level(&l).expect("kurzer Weg ist gültig");
        assert_eq!(route(&w).len(), 29);
        assert_eq!(w.core_cell, (28, 2));
        let before = (route(&w), w.buildable.clone(), w.ground.clone());
        w.energy = 0;
        w.phase = Phase::Lost;
        w.reset(true);
        assert_eq!((route(&w), w.buildable.clone(), w.ground.clone()), before);
        assert_eq!(w.core_cell, (28, 2));
        assert_eq!((w.energy, w.core_hp), (START_ENERGY, CORE_HP_START));
        assert_eq!(w.phase, Phase::Spawning);
    }

    #[test]
    fn level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("rostgarten-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("rostgarten.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = RostgartenWorld::new();
        w.init(&mut ctx);
        assert_eq!(w.cursor, (5, 5));

        // Mit Datei (der Cursor beginnt woanders): die Datei gilt.
        let moved = LEVEL_SOURCE.replace(
            "x: 176.0,\n            y: 176.0,",
            "x: 304.0,\n            y: 112.0,",
        );
        assert_ne!(moved, LEVEL_SOURCE);
        std::fs::write(&file, moved).expect("Level schreiben");
        w.init(&mut ctx);
        assert_eq!(w.cursor, (9, 3));

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        assert!(!w.reload_from_disk(&ctx));
        assert_eq!(w.cursor, (9, 3));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --- Weitere Ebenen (Spec weitere-ebenen) ---------------------------------

    /// Das Level mit einer Ebene `zaun`, die die Welt nicht kennt: eine
    /// Kachel 2 auf dem Feld (c, r).
    fn level_with_fence(c: usize, r: usize, visible: bool) -> LoadedLevel {
        let mut l = level();
        let mut tiles = vec![0u16; (l.width * l.height) as usize];
        tiles[r * l.width as usize + c] = 2;
        l.layers
            .push(amigo_engine::amigo_core::level_loader::TileLayerData {
                name: "zaun".into(),
                tiles,
                width: l.width,
                height: l.height,
                visible,
                solid: false,
            });
        l
    }

    #[test]
    fn weitere_ebenen_an_unknown_layer_is_drawn_above_the_ground_below_the_figures() {
        let ctx = ctx_with_sprites();
        let plain = RostgartenWorld::from_level(&level()).expect("gültiges Level");
        let (ox, oy) = plain.camera_origin();
        let base = draw_list(&plain, &ctx);
        // Ein Bodenfeld, das im Bild liegt.
        let ground = base
            .iter()
            .find(|s| {
                frame_of(s).is_some() && s.x > 64.0 && s.x < 400.0 && s.y > 64.0 && s.y < 200.0
            })
            .expect("ein Feld des Kachelblatts im Bild");
        let (x, y) = (ground.x, ground.y);
        let (c, r) = (
            ((x + ox) / CELL).round() as usize,
            ((y + oy) / CELL).round() as usize,
        );
        let at = |list: &[SpriteInstance]| -> Vec<usize> {
            (0..list.len())
                .filter(|&i| frame_of(&list[i]).is_some() && (list[i].x, list[i].y) == (x, y))
                .collect()
        };

        let w = RostgartenWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
        let list = draw_list(&w, &ctx);
        let hits = at(&list);
        assert_eq!(
            hits.len(),
            at(&base).len() + 1,
            "eine Kachel mehr auf ({c},{r})"
        );
        let fence = hits[hits.len() - 1];
        assert_eq!(
            frame_of(&list[fence]),
            Some(1),
            "Kachel 2 ist das zweite Bild"
        );
        assert_eq!((list[fence].width, list[fence].height), (CELL, CELL));
        // AC-02: nach dem Boden, vor allem, was kein Kachelblatt ist und danach kommt.
        assert!(fence > hits[0]);
        assert_eq!(list.len(), base.len() + 1);
        let figures = list.len() - 1 - fence;
        assert!(
            figures > 0,
            "nach der Ebene folgen Figuren, Gegenstände oder HUD"
        );

        // AC-04: ausgeblendet wird nichts gezeichnet.
        let hidden =
            RostgartenWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }

    #[test]
    fn weitere_ebenen_ac05_a_retry_keeps_the_extra_layers() {
        let mut w = RostgartenWorld::from_level(&level_with_fence(6, 6, true)).expect("gültig");
        assert_eq!(w.extra.len(), 1);
        w.phase = Phase::Lost;
        w.reset(true);
        assert_eq!(w.extra.len(), 1);
        assert_eq!(w.extra[0].name, "zaun");
    }
}
