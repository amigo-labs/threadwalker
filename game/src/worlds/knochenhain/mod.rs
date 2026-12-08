// Welt 9: Knochenhain – Wo die Bäume sich erinnern (Survival mit Tag und Nacht)
//
// Kern-Mechanik: Tagsüber hackt Amigo Knochenholz und baut Barrikaden auf die
// Wurzelwege, nachts kriechen wilde Wurzeln zum Lagerfeuer. Erlischt das
// Feuer, beginnt die Nacht von vorn. Nach drei Nächten weichen die Dornen vor
// dem Ur-Baum.
//
// Cross-World: verriegelt durch den Rhythmus-Splitter aus der Frequenz.
// Belohnung: Knochenmark (schaltet das Parlament frei).
//
// Spec: docs/specs/knochenhain.md

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{
    draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER,
};
use amigo_engine::amigo_core::level_loader::{load_level_from_str, TileLayerData};

/// Feldgröße in Pixeln (ADR-002).
const TILE: f32 = 32.0;
/// Ticks pro Sekunde (`crate::TICK_DT`); alle Zeiten zählen in Ticks.
const TPS: u32 = 60;

/// 4 Felder pro Sekunde (AC-02).
const PLAYER_SPEED: f32 = 4.0 * TILE;
const PLAYER_HALF: f32 = 10.0;
/// Höhe und Breite der Figuren-Sprites.
const FIGURE: f32 = 64.0;

/// Länge eines Tages und einer Nacht in Ticks (AC-05, AC-11).
pub const DAY_TICKS: u32 = 45 * TPS;
pub const NIGHT_TICKS: u32 = 40 * TPS;
/// In den ersten 30 Sekunden einer Nacht erscheinen Wurzeln (AC-06).
pub const SPAWN_WINDOW_TICKS: u32 = 30 * TPS;
/// Abstand zwischen zwei Wurzeln eines Wegs, je Nacht (AC-06).
pub const SPAWN_INTERVAL_TICKS: [u32; 3] = [6 * TPS, 9 * TPS / 2, 3 * TPS];
/// Drei Nächte, dann öffnet sich die Sperre (AC-11).
pub const NIGHTS: u32 = 3;

/// 10 Glut, als Ticks gezählt: eine Wurzel am Feuer kostet 1 pro Tick (AC-08).
pub const FIRE_MAX: u32 = 10 * TPS;
/// 8 Haltbarkeit, als Ticks gezählt (AC-04, AC-07).
pub const BARRICADE_HP: u32 = 8 * TPS;
pub const BARRICADE_COST: u32 = 3;
const BUILD_REACH: f32 = 1.5 * TILE;

const CHOP_COOLDOWN: u32 = 18;
const STRIKE_COOLDOWN: u32 = 24;
/// Reichweite eines Schlags in Pixeln, Mitte zu Mitte (AC-09).
pub const STRIKE_REACH: f32 = 36.0;
/// 1,25 Felder pro Sekunde (AC-07).
const ROOT_SPEED: f32 = 1.25 * TILE;

const NOTICE_TICKS: u32 = 150;

/// Name der Level-Datei unter `assets/levels/` (ADR-003).
pub const LEVEL_NAME: &str = "knochenhain";
/// Die Level-Datei, eingebettet für Tests und als Rückfall ohne Platte.
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/knochenhain.amigo");
const LAYER_GROUND: &str = "boden";
const LAYER_PATH: &str = "pfad";
const LAYER_BONES: &str = "knochen";
const LAYER_GATE: &str = "sperre";
const ENTITY_START: &str = "player_spawn";
const ENTITY_CAMP: &str = "lager";
const ENTITY_TREE: &str = "urbaum";
/// Jeder Pfad, dessen Name so beginnt, ist ein Wurzelweg.
const PATH_ROOTS: &str = "wurzel";

/// Kachelblatt für Spiel und Editor: Bilder 0–2 Boden, 3 Knochenbaum,
/// 4 Dornensperre, 5 Wurzelpfad.
const TILESET: &str = "knochenhain/tiles";
const FRAME_TREE: usize = 3;
const FRAME_GATE: usize = 4;
const FRAME_PATH: usize = 5;

/// Sprites des Knochenhains mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 6] = [
    ("amigo", 64, 64),
    (TILESET, 192, 32),
    ("knochenhain/feuer", 32, 48),
    ("knochenhain/barrikade", 32, 32),
    ("knochenhain/wurzel", 32, 32),
    ("knochenhain/urbaum", 64, 96),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";
const ANIM_FIRE: &str = "knochenhain/feuer/brennt";
const ANIM_ROOT: &str = "knochenhain/wurzel/kriecht";

/// Tag oder Nacht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Day,
    Night,
}

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar). `action`,
/// `build` und `call_night` bedeuten „in diesem Tick gedrückt“.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct KnochenInput {
    dx: f32,
    dy: f32,
    action: bool,
    build: bool,
    call_night: bool,
}

/// Eine Wurzel auf ihrem Weg.
#[derive(Debug, Clone)]
struct Root {
    path: usize,
    /// Index des Wegpunkts, auf den sie zukriecht.
    target: usize,
    x: f32,
    y: f32,
    at_end: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Barricade {
    cell: (i32, i32),
    hp: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    FireOut,
    Dawn,
    GateOpen,
}

pub struct KnochenhainWorld {
    width: usize,
    height: usize,
    /// Pro Feld: fest laut Level (Knochenbäume).
    solid: Vec<bool>,
    /// Pro Feld: Dornensperre vor dem Ur-Baum.
    gate: Vec<bool>,
    /// Pro Feld: Bodenbild im Kachelblatt.
    ground: Vec<usize>,
    /// Pro Feld: Wurzelpfad als Zierde.
    decor: Vec<bool>,
    /// Ebenen, die diese Welt nicht kennt (Spec weitere-ebenen).
    extra: Vec<TileLayerData>,
    /// Wurzelwege in Weltpixeln.
    paths: Vec<Vec<(f32, f32)>>,
    /// Die Felder jedes Wegs der Reihe nach, Anfang und Ende eingeschlossen.
    path_cells: Vec<Vec<(i32, i32)>>,
    fire: (i32, i32),
    tree: (i32, i32),

    px: f32,
    py: f32,
    camera_x: f32,
    camera_y: f32,
    facing_left: bool,

    phase: Phase,
    /// Nummer der laufenden bzw. nächsten Nacht (1–3).
    night: u32,
    phase_ticks: u32,
    gate_open: bool,

    wood: u32,
    fire_glut: u32,
    barricades: Vec<Barricade>,
    roots: Vec<Root>,
    /// Pro Weg: Tick der nächsten Wurzel in dieser Nacht.
    next_spawn: Vec<u32>,
    chop_cd: u32,
    strike_cd: u32,
    fires_out: u32,
    /// Aktion wirkt erst nach einem Loslassen (Space betritt die Welt).
    action_armed: bool,
    notice: Option<(Notice, u32)>,

    anim: AnimPlayer,
    fire_anim: AnimPlayer,
    root_anim: AnimPlayer,
}

impl Default for KnochenhainWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Mittelpunkt eines Feldes in Weltpixeln.
fn center((c, r): (i32, i32)) -> (f32, f32) {
    (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0)
}

fn cell_of(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

/// Die Felder einer Folge aus waagerechten und senkrechten Abschnitten.
fn cells_along(points: &[(f32, f32)]) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::new();
    for pair in points.windows(2) {
        let (mut c, mut r) = cell_of(pair[0].0, pair[0].1);
        let (tc, tr) = cell_of(pair[1].0, pair[1].1);
        loop {
            if out.last() != Some(&(c, r)) {
                out.push((c, r));
            }
            if (c, r) == (tc, tr) {
                break;
            }
            c += (tc - c).signum();
            r += (tr - r).signum();
        }
    }
    out
}

/// Zeichnet ein Bild des Kachelblatts, sonst den Rückfall.
fn tile_or(
    ctx: &mut DrawContext,
    frame: usize,
    x: f32,
    y: f32,
    fallback: impl FnOnce(&mut DrawContext),
) {
    let before = ctx.sprites.len();
    ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |_| {});
    if ctx.sprites.len() == before {
        fallback(ctx);
    }
}

/// Was nach der Fußlinie sortiert über dem Boden gezeichnet wird.
enum Object {
    Fire,
    Tree,
    Barricade(usize),
    Root(usize),
    Amigo,
}

impl KnochenhainWorld {
    /// Die Welt aus der eingebetteten Level-Datei; ist sie unbrauchbar,
    /// entsteht ein kleines Lager statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Knochenhain: eingebettetes Level unbrauchbar ({e}), kleines Lager");
                Self::small_camp()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbarer Knochenhain bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE as u32
            ));
        }
        let (width, height) = (level.width as usize, level.height as usize);
        if width < 3 || height < 3 {
            return Err(format!("Karte {width}×{height} ist zu klein"));
        }
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let cells = width * height;
        let layer = |name: &str| {
            level
                .find_layer(name)
                .filter(|l| l.tiles.len() == cells)
                .map(|l| l.tiles.as_slice())
        };
        let at = |ids: Option<&[u16]>, i: usize| ids.map_or(0, |l| l[i]);
        let (ground_ids, decor_ids, gate_ids) =
            (layer(LAYER_GROUND), layer(LAYER_PATH), layer(LAYER_GATE));

        let cell_of_one = |kind: &str| -> Result<(i32, i32), String> {
            match level.spawn_points(kind).as_slice() {
                [(x, y)] => {
                    let (c, r) = cell_of(*x, *y);
                    Ok((c.clamp(0, width as i32 - 1), r.clamp(0, height as i32 - 1)))
                }
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let start = cell_of_one(ENTITY_START)?;
        let fire = cell_of_one(ENTITY_CAMP)?;
        let tree = cell_of_one(ENTITY_TREE)?;

        let mut named: Vec<_> = level
            .paths
            .iter()
            .filter(|p| p.name.starts_with(PATH_ROOTS))
            .collect();
        named.sort_by(|a, b| a.name.cmp(&b.name));
        if named.is_empty() {
            return Err(format!("kein Wurzelweg (Pfad `{PATH_ROOTS}_…`)"));
        }
        let mut paths = Vec::with_capacity(named.len());
        for path in named {
            if path.points.len() < 2 {
                return Err(format!(
                    "Pfad `{}` braucht mindestens zwei Punkte",
                    path.name
                ));
            }
            paths.push(path.points.clone());
        }

        let solid = level.solid_grid();
        let gate = (0..cells).map(|i| at(gate_ids, i) != 0).collect();
        let ground = (0..cells)
            .map(|i| match at(ground_ids, i) {
                id @ 1..=3 => id as usize - 1,
                _ => 0,
            })
            .collect();
        let decor = (0..cells).map(|i| at(decor_ids, i) != 0).collect();
        let extra = extra_layers(level, &[LAYER_GROUND, LAYER_PATH, LAYER_BONES, LAYER_GATE]);
        Ok(Self::assemble(
            (width, height),
            (solid, gate, ground, decor),
            extra,
            paths,
            (start, fire, tree),
        ))
    }

    /// Ein kleines Lager mit einem Weg: nur der Rückfall von `new`.
    fn small_camp() -> Self {
        let (width, height) = (12usize, 8usize);
        let cells = width * height;
        let border = |i: usize| {
            let (c, r) = (i % width, i / width);
            c == 0 || r == 0 || c == width - 1 || r == height - 1
        };
        let solid = (0..cells).map(border).collect();
        let path = vec![center((1, 3)), center((5, 3))];
        Self::assemble(
            (width, height),
            (
                solid,
                vec![false; cells],
                vec![0; cells],
                vec![false; cells],
            ),
            Vec::new(),
            vec![path],
            ((4, 5), (6, 3), (10, 5)),
        )
    }

    fn assemble(
        (width, height): (usize, usize),
        (solid, gate, ground, decor): (Vec<bool>, Vec<bool>, Vec<usize>, Vec<bool>),
        extra: Vec<TileLayerData>,
        paths: Vec<Vec<(f32, f32)>>,
        (start, fire, tree): ((i32, i32), (i32, i32), (i32, i32)),
    ) -> Self {
        let path_cells = paths.iter().map(|p| cells_along(p)).collect();
        let next_spawn = vec![0; paths.len()];
        let (px, py) = center(start);
        Self {
            width,
            height,
            solid,
            gate,
            ground,
            decor,
            extra,
            paths,
            path_cells,
            fire,
            tree,
            px,
            py,
            camera_x: px,
            camera_y: py,
            facing_left: false,
            phase: Phase::Day,
            night: 1,
            phase_ticks: 0,
            gate_open: false,
            wood: 0,
            fire_glut: FIRE_MAX,
            barricades: Vec::new(),
            roots: Vec::new(),
            next_spawn,
            chop_cd: 0,
            strike_cd: 0,
            fires_out: 0,
            action_armed: false,
            notice: None,
            anim: AnimPlayer::new(ANIM_STAND),
            fire_anim: AnimPlayer::new(ANIM_FIRE),
            root_anim: AnimPlayer::new(ANIM_ROOT),
        }
    }

    /// Baut die Welt aus der Level-Datei auf der Platte neu. Schlägt das
    /// Laden oder Bauen fehl, bleibt die bisherige Welt.
    fn reload_from_disk(&mut self, ctx: &GameContext) {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|level| Self::from_level(&level))
        {
            Ok(world) => *self = world,
            Err(e) => eprintln!("Knochenhain: Level nicht übernommen ({e})"),
        }
    }

    fn index(&self, (c, r): (i32, i32)) -> Option<usize> {
        (c >= 0 && r >= 0 && (c as usize) < self.width && (r as usize) < self.height)
            .then(|| r as usize * self.width + c as usize)
    }

    /// Ein Knochenbaum: fest laut Level und keine Sperre.
    fn is_tree(&self, cell: (i32, i32)) -> bool {
        self.index(cell)
            .is_some_and(|i| self.solid[i] && !self.gate[i])
    }

    /// Hält Amigo auf: Bäume, das Feuer, die geschlossene Sperre, der Rand.
    fn blocks_amigo(&self, cell: (i32, i32)) -> bool {
        match self.index(cell) {
            None => true,
            Some(i) => self.solid[i] || cell == self.fire || (self.gate[i] && !self.gate_open),
        }
    }

    fn player_cell(&self) -> (i32, i32) {
        cell_of(self.px, self.py)
    }

    /// Felder, auf denen Barrikaden stehen dürfen: Wege ohne Anfang und Ende.
    #[cfg(test)]
    fn buildable(&self, cell: (i32, i32)) -> bool {
        self.path_cells
            .iter()
            .any(|cells| cells.len() > 2 && cells[1..cells.len() - 1].contains(&cell))
    }

    fn barricade_at(&self, cell: (i32, i32)) -> Option<usize> {
        self.barricades.iter().position(|b| b.cell == cell)
    }

    fn start_night(&mut self) {
        self.phase = Phase::Night;
        self.phase_ticks = 0;
        self.fire_glut = FIRE_MAX;
        self.roots.clear();
        self.next_spawn.iter_mut().for_each(|t| *t = 0);
    }

    /// Das Feuer ist aus: dieselbe Nacht von vorn (AC-10).
    fn fire_out(&mut self) {
        self.fires_out += 1;
        self.start_night();
        self.notice = Some((Notice::FireOut, NOTICE_TICKS));
    }

    fn dawn(&mut self) {
        self.roots.clear();
        self.phase = Phase::Day;
        self.phase_ticks = 0;
        if self.night >= NIGHTS {
            self.gate_open = true;
            self.notice = Some((Notice::GateOpen, NOTICE_TICKS));
        } else {
            self.night += 1;
            self.notice = Some((Notice::Dawn, NOTICE_TICKS));
        }
    }

    fn try_chop(&mut self, iron_bloom: bool) {
        if self.chop_cd > 0 {
            return;
        }
        let (pc, pr) = self.player_cell();
        let near_tree = (-1..=1)
            .flat_map(|dr| (-1..=1).map(move |dc| (pc + dc, pr + dr)))
            .any(|cell| cell != (pc, pr) && self.is_tree(cell));
        if near_tree {
            self.wood += if iron_bloom { 2 } else { 1 };
            self.chop_cd = CHOP_COOLDOWN;
        }
    }

    fn try_strike(&mut self) {
        if self.strike_cd > 0 {
            return;
        }
        self.strike_cd = STRIKE_COOLDOWN;
        let nearest = self
            .roots
            .iter()
            .enumerate()
            .map(|(i, r)| (i, (r.x - self.px).hypot(r.y - self.py)))
            .filter(|(_, d)| *d <= STRIKE_REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = nearest {
            self.roots.remove(i);
        }
    }

    fn try_build(&mut self) {
        if self.wood < BARRICADE_COST {
            return;
        }
        let mut best: Option<((i32, i32), f32)> = None;
        for cells in &self.path_cells {
            if cells.len() <= 2 {
                continue;
            }
            for &cell in &cells[1..cells.len() - 1] {
                if self.barricade_at(cell).is_some() {
                    continue;
                }
                let (cx, cy) = center(cell);
                let d = (cx - self.px).hypot(cy - self.py);
                if d <= BUILD_REACH && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((cell, d));
                }
            }
        }
        if let Some((cell, _)) = best {
            self.wood -= BARRICADE_COST;
            self.barricades.push(Barricade {
                cell,
                hp: BARRICADE_HP,
            });
        }
    }

    /// Wurzeln erscheinen, kriechen, nagen und brennen das Feuer an.
    fn night_tick(&mut self) {
        let interval = SPAWN_INTERVAL_TICKS[(self.night.clamp(1, NIGHTS) - 1) as usize];
        if self.phase_ticks < SPAWN_WINDOW_TICKS {
            for p in 0..self.paths.len() {
                if self.phase_ticks >= self.next_spawn[p] {
                    let (x, y) = self.paths[p][0];
                    self.roots.push(Root {
                        path: p,
                        target: 1,
                        x,
                        y,
                        at_end: false,
                    });
                    self.next_spawn[p] += interval;
                }
            }
        }

        let step = ROOT_SPEED * crate::TICK_DT;
        let mut chewed: Vec<usize> = Vec::new();
        for i in 0..self.roots.len() {
            let r = &self.roots[i];
            if r.at_end {
                continue;
            }
            let (tx, ty) = self.paths[r.path][r.target];
            let (dx, dy) = (tx - r.x, ty - r.y);
            let d = dx.hypot(dy).max(0.0001);
            // Das Feld eine halbe Kachel voraus: steht dort eine Barrikade,
            // nagt die Wurzel statt zu kriechen (AC-07).
            let ahead = cell_of(r.x + dx / d * TILE / 2.0, r.y + dy / d * TILE / 2.0);
            let blocking = if ahead != cell_of(r.x, r.y) {
                self.barricade_at(ahead)
            } else {
                None
            };
            if let Some(b) = blocking {
                if !chewed.contains(&b) {
                    chewed.push(b);
                }
                continue;
            }
            let r = &mut self.roots[i];
            if d <= step {
                r.x = tx;
                r.y = ty;
                if r.target + 1 < self.paths[r.path].len() {
                    r.target += 1;
                } else {
                    r.at_end = true;
                }
            } else {
                r.x += dx / d * step;
                r.y += dy / d * step;
            }
        }
        for &b in &chewed {
            self.barricades[b].hp = self.barricades[b].hp.saturating_sub(1);
        }
        self.barricades.retain(|b| b.hp > 0);

        let burning = self.roots.iter().filter(|r| r.at_end).count() as u32;
        self.fire_glut = self.fire_glut.saturating_sub(burning);
    }

    /// Ein Simulationsschritt ohne Tastatur.
    fn step(&mut self, input: KnochenInput, player: &mut PlayerData) -> WorldAction {
        if let Some((_, t)) = &mut self.notice {
            *t = t.saturating_sub(1);
            if *t == 0 {
                self.notice = None;
            }
        }
        self.chop_cd = self.chop_cd.saturating_sub(1);
        self.strike_cd = self.strike_cd.saturating_sub(1);
        if !input.action {
            self.action_armed = true;
        }

        // --- Bewegung (AC-02) ---
        let len = input.dx.hypot(input.dy);
        if input.dx != 0.0 {
            self.facing_left = input.dx < 0.0;
        }
        let want = if len > 0.0 { ANIM_LAUF } else { ANIM_STAND };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
        if len > 0.0 {
            let dt = crate::TICK_DT;
            let delta = (
                input.dx / len * PLAYER_SPEED * dt,
                input.dy / len * PLAYER_SPEED * dt,
            );
            let half = (PLAYER_HALF, PLAYER_HALF);
            let moved = move_box((self.px, self.py), delta, half, TILE as u32, |c, r| {
                self.blocks_amigo((c, r))
            });
            (self.px, self.py) = (moved.x, moved.y);
        }

        // --- Aktion, Bauen, Nacht rufen ---
        if input.action && self.action_armed {
            match self.phase {
                Phase::Day => self.try_chop(player.inventory.has("iron_bloom")),
                Phase::Night => self.try_strike(),
            }
        }
        if input.build {
            self.try_build();
        }
        if input.call_night && self.phase == Phase::Day && !self.gate_open {
            self.start_night();
        }

        // --- Ur-Baum: Abschluss gewinnt (AC-12, AC-13) ---
        if self.gate_open && self.player_cell() == self.tree {
            if !player.worlds_completed.contains("knochenhain") {
                player.inventory.add("bone_marrow", 1);
            }
            player.set_flag("vela_question_3");
            return WorldAction::Complete {
                stars: self.stars(),
            };
        }

        // --- Tag und Nacht ---
        self.phase_ticks += 1;
        match self.phase {
            Phase::Day => {
                if !self.gate_open && self.phase_ticks >= DAY_TICKS {
                    self.start_night();
                }
            }
            Phase::Night => {
                self.night_tick();
                if self.fire_glut == 0 {
                    self.fire_out();
                } else if self.phase_ticks >= NIGHT_TICKS {
                    self.dawn();
                }
            }
        }

        // Kamera folgt, auf die Karte begrenzt.
        let lerp = 6.0 * crate::TICK_DT;
        self.camera_x += (self.px - self.camera_x) * lerp;
        self.camera_y += (self.py - self.camera_y) * lerp;
        let (mw, mh) = (self.width as f32 * TILE, self.height as f32 * TILE);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        self.camera_x = self.camera_x.clamp(hw, (mw - hw).max(hw));
        self.camera_y = self.camera_y.clamp(hh, (mh - hh).max(hh));

        WorldAction::Continue
    }

    /// Linke obere Ecke des Bildausschnitts in Weltpixeln.
    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (self.width as f32 * TILE, self.height as f32 * TILE);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }

    /// Sterne nach erloschenen Feuern: 0 → 3, 1–2 → 2, mehr → 1.
    fn stars(&self) -> u8 {
        match self.fires_out {
            0 => 3,
            1 | 2 => 2,
            _ => 1,
        }
    }

    /// Restzeit der laufenden Phase in ganzen Sekunden.
    fn seconds_left(&self) -> u32 {
        let total = match self.phase {
            Phase::Day => DAY_TICKS,
            Phase::Night => NIGHT_TICKS,
        };
        total.saturating_sub(self.phase_ticks).div_ceil(TPS)
    }
}

impl World for KnochenhainWorld {
    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        h.f(self.px)
            .f(self.py)
            .f(self.camera_x)
            .f(self.camera_y)
            .b(self.facing_left)
            .dbg(&self.phase)
            .u(u64::from(self.night))
            .u(u64::from(self.phase_ticks))
            .b(self.gate_open)
            .u(u64::from(self.wood))
            .u(u64::from(self.fire_glut))
            .dbg(&self.barricades)
            .dbg(&self.roots)
            .dbg(&self.next_spawn)
            .u(u64::from(self.chop_cd))
            .u(u64::from(self.strike_cd))
            .u(u64::from(self.fires_out))
            .b(self.action_armed)
            .dbg(&self.notice);
        Some(h.finish())
    }

    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt liest.
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[ENTITY_START, ENTITY_CAMP, ENTITY_TREE]);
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
        if ctx.level_reloaded(LEVEL_NAME) {
            self.reload_from_disk(ctx);
        }
        player.worlds_visited.insert("knochenhain".into());
        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let mut input = KnochenInput::default();
        if ctx.input.held(KeyCode::ArrowLeft) || ctx.input.held(KeyCode::KeyA) {
            input.dx -= 1.0;
        }
        if ctx.input.held(KeyCode::ArrowRight) || ctx.input.held(KeyCode::KeyD) {
            input.dx += 1.0;
        }
        if ctx.input.held(KeyCode::ArrowUp) || ctx.input.held(KeyCode::KeyW) {
            input.dy -= 1.0;
        }
        if ctx.input.held(KeyCode::ArrowDown) || ctx.input.held(KeyCode::KeyS) {
            input.dy += 1.0;
        }
        // Gedrückt halten zählt nicht: nur der Tick des Drückens.
        input.action = ctx.input.pressed(KeyCode::Space) || ctx.input.pressed(KeyCode::KeyE);
        if !(ctx.input.held(KeyCode::Space) || ctx.input.held(KeyCode::KeyE)) {
            self.action_armed = true;
        }
        input.build = ctx.input.pressed(KeyCode::KeyB);
        input.call_night = ctx.input.pressed(KeyCode::KeyN);
        let action = self.step(input, player);
        let animations = ctx.assets.animations();
        self.anim.advance(animations);
        self.fire_anim.advance(animations);
        self.root_anim.advance(animations);
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();
        ctx.draw_rect(crate::view_rect(), Color::new(0.05, 0.04, 0.03, 1.0));
        let visible = |x: f32, y: f32| {
            (crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x)
                && (crate::VIEW_TOP - TILE..=crate::VIEW_BOTTOM).contains(&y)
        };

        // --- Boden, Pfade, Bäume, Sperre ---
        for r in 0..self.height as i32 {
            for c in 0..self.width as i32 {
                let x = c as f32 * TILE - cam_x;
                let y = r as f32 * TILE - cam_y;
                if !visible(x, y) {
                    continue;
                }
                let i = r as usize * self.width + c as usize;
                let rect = Rect::new(x, y, TILE, TILE);
                tile_or(ctx, self.ground[i], x, y, |ctx| {
                    ctx.draw_rect(rect, Color::new(0.20, 0.16, 0.11, 1.0));
                });
                if self.decor[i] {
                    tile_or(ctx, FRAME_PATH, x, y, |ctx| {
                        ctx.draw_rect(rect, Color::new(0.14, 0.10, 0.08, 1.0));
                    });
                }
                if self.gate[i] {
                    if !self.gate_open {
                        tile_or(ctx, FRAME_GATE, x, y, |ctx| {
                            ctx.draw_rect(rect, Color::new(0.75, 0.72, 0.62, 1.0));
                        });
                    }
                } else if self.solid[i] {
                    tile_or(ctx, FRAME_TREE, x, y, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x + 12.0, y + 6.0, 8.0, 26.0),
                            Color::new(0.85, 0.83, 0.75, 1.0),
                        );
                    });
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE, TILESET, (cam_x, cam_y));

        // Nachts liegt ein dunkler Schleier über dem Boden (AC-17); Feuer,
        // Wurzeln und Barrikaden bleiben darüber gut zu sehen.
        if self.phase == Phase::Night {
            ctx.draw_rect(crate::view_rect(), Color::new(0.01, 0.02, 0.08, 0.5));
        }

        // --- Figuren und Gegenstände nach der Fußlinie ---
        let feet = |cell: (i32, i32)| (cell.1 + 1) as f32 * TILE - cam_y;
        let mut objects: Vec<(f32, Object)> = vec![
            (feet(self.fire), Object::Fire),
            (feet(self.tree), Object::Tree),
            (self.py - cam_y + PLAYER_HALF, Object::Amigo),
        ];
        for (i, b) in self.barricades.iter().enumerate() {
            objects.push((feet(b.cell), Object::Barricade(i)));
        }
        for (i, r) in self.roots.iter().enumerate() {
            objects.push((r.y - cam_y + TILE / 2.0, Object::Root(i)));
        }
        objects.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (foot, object) in objects {
            match object {
                Object::Fire => {
                    let (x, y) = (self.fire.0 as f32 * TILE - cam_x, foot - 48.0);
                    let pos = RenderVec2::new(x, y);
                    // Je weniger Glut, desto kleiner und röter die Flamme
                    // (AC-19: das Feuer wirkt bedroht).
                    let k = 0.45 + 0.55 * self.fire_glut as f32 / FIRE_MAX as f32;
                    let shrink = |s: &mut SpriteInstance| {
                        let (w, h) = (s.width, s.height);
                        s.width = w * k;
                        s.height = h * k;
                        s.x += w * (1.0 - k) / 2.0;
                        s.y += h * (1.0 - k);
                        s.tint = Color::new(1.0, 0.55 + 0.45 * k, 0.4 + 0.6 * k, 1.0);
                    };
                    let before = ctx.sprites.len();
                    ctx.draw_animated_ex("knochenhain/feuer", &self.fire_anim, pos, shrink);
                    if ctx.sprites.len() == before {
                        ctx.draw_frame_ex("knochenhain/feuer", 0, pos, shrink);
                    }
                    if ctx.sprites.len() == before {
                        ctx.draw_rect(
                            Rect::new(x + 8.0, y + 20.0, 16.0, 24.0),
                            Color::new(0.95, 0.55, 0.15, 1.0),
                        );
                    }
                }
                Object::Tree => {
                    let x = self.tree.0 as f32 * TILE - cam_x - 16.0;
                    sprite_or(ctx, "knochenhain/urbaum", x, foot - 96.0, false, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x + 24.0, foot - 80.0, 16.0, 80.0),
                            Color::new(0.92, 0.9, 0.82, 1.0),
                        );
                    });
                }
                Object::Barricade(i) => {
                    let b = self.barricades[i];
                    let (x, y) = (b.cell.0 as f32 * TILE - cam_x, foot - TILE);
                    sprite_or(ctx, "knochenhain/barrikade", x, y, false, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x + 2.0, y + 6.0, TILE - 4.0, TILE - 8.0),
                            Color::new(0.8, 0.76, 0.66, 1.0),
                        );
                    });
                    // Haltbarkeit als dünner Balken.
                    let frac = b.hp as f32 / BARRICADE_HP as f32;
                    ctx.draw_rect(
                        Rect::new(x + 4.0, y + 1.0, (TILE - 8.0) * frac, 2.0),
                        Color::new(0.85, 0.75, 0.4, 1.0),
                    );
                }
                Object::Root(i) => {
                    let r = &self.roots[i];
                    let (x, y) = (r.x - cam_x - TILE / 2.0, r.y - cam_y - TILE / 2.0);
                    let pos = RenderVec2::new(x, y);
                    let flip =
                        self.paths[r.path][r.target.min(self.paths[r.path].len() - 1)].0 < r.x;
                    let before = ctx.sprites.len();
                    ctx.draw_animated_ex("knochenhain/wurzel", &self.root_anim, pos, |s| {
                        s.flip_x = flip;
                    });
                    if ctx.sprites.len() == before {
                        ctx.draw_frame_ex("knochenhain/wurzel", 0, pos, |s| s.flip_x = flip);
                    }
                    if ctx.sprites.len() == before {
                        ctx.draw_rect(
                            Rect::new(x + 6.0, y + 10.0, 20.0, 14.0),
                            Color::new(0.35, 0.2, 0.15, 1.0),
                        );
                    }
                }
                Object::Amigo => {
                    let x = self.px - cam_x;
                    let pos = RenderVec2::new(x - FIGURE / 2.0, foot - FIGURE);
                    let flip = self.facing_left;
                    let before = ctx.sprites.len();
                    ctx.draw_animated_ex("amigo", &self.anim, pos, |s| s.flip_x = flip);
                    if ctx.sprites.len() == before {
                        ctx.draw_frame_ex("amigo", 0, pos, |s| s.flip_x = flip);
                    }
                    if ctx.sprites.len() == before {
                        ctx.draw_rect(
                            Rect::new(
                                x - PLAYER_HALF,
                                foot - PLAYER_HALF * 2.0,
                                PLAYER_HALF * 2.0,
                                PLAYER_HALF * 2.0,
                            ),
                            Color::new(0.9, 0.85, 0.7, 1.0),
                        );
                    }
                }
            }
        }

        // --- HUD im Rand ---
        let strip = Color::new(0.02, 0.02, 0.03, 0.6);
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
        draw_hud(ctx, player, "Knochenhain", &Genre::Survival, locale);
        let n = self.night.to_string();
        let s = self.seconds_left().to_string();
        let phase = if self.gate_open {
            locale.get("knochenhain_path_free")
        } else if self.phase == Phase::Day {
            locale.get_fmt("knochenhain_day", &[("n", &n), ("s", &s)])
        } else {
            locale.get_fmt("knochenhain_night", &[("n", &n), ("s", &s)])
        };
        let warm = Color::new(0.95, 0.85, 0.6, 0.95);
        ctx.draw_text(&phase, 120.0, crate::HUD_ROW1, warm);
        ctx.draw_text(
            &locale.get_fmt("knochenhain_wood", &[("count", &self.wood.to_string())]),
            120.0,
            crate::HUD_ROW2,
            Color::new(0.85, 0.82, 0.72, 0.9),
        );
        ctx.draw_text(
            &locale.get("knochenhain_fire"),
            290.0,
            crate::HUD_ROW1,
            warm,
        );
        let frac = self.fire_glut as f32 / FIRE_MAX as f32;
        ctx.draw_rect(
            Rect::new(290.0, crate::HUD_ROW2, 80.0, 5.0),
            Color::new(0.15, 0.08, 0.05, 0.9),
        );
        ctx.draw_rect(
            Rect::new(290.0, crate::HUD_ROW2, 80.0 * frac, 5.0),
            Color::new(0.95, 0.5, 0.15, 1.0),
        );
        if let Some((notice, _)) = self.notice {
            let text = match notice {
                Notice::FireOut => locale.get("knochenhain_fire_out"),
                Notice::Dawn => locale.get("knochenhain_dawn"),
                Notice::GateOpen => locale.get("knochenhain_gate_open"),
            };
            ctx.draw_text(&text, 90.0, 120.0, Color::new(1.0, 0.92, 0.75, 1.0));
        }
        ctx.draw_text(
            &locale.get("knochenhain_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.5, 0.48, 0.44, 0.75),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        let (cx, cy) = self.camera_origin();
        let side = if self.facing_left { 22.0 } else { -22.0 };
        Some((self.px - cx + side, self.py - cy - 40.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;
    use std::collections::VecDeque;

    fn secs(s: f32) -> usize {
        (s * TPS as f32).round() as usize
    }

    fn idle() -> KnochenInput {
        KnochenInput::default()
    }

    fn press_action() -> KnochenInput {
        KnochenInput {
            action: true,
            ..idle()
        }
    }

    fn run(w: &mut KnochenhainWorld, p: &mut PlayerData, ticks: usize) {
        for _ in 0..ticks {
            assert_eq!(w.step(idle(), p), WorldAction::Continue);
        }
    }

    fn place(w: &mut KnochenhainWorld, cell: (i32, i32)) {
        (w.px, w.py) = center(cell);
    }

    fn level() -> LoadedLevel {
        load_level_from_str(LEVEL_SOURCE).expect("eingebettetes Level")
    }

    fn changed(from: &str, to: &str) -> Result<LoadedLevel, String> {
        assert!(LEVEL_SOURCE.contains(from), "{from} nicht in der Datei");
        load_level_from_str(&LEVEL_SOURCE.replacen(from, to, 1))
    }

    /// Ein Wurzelweg nach Namen, für Tests in Feldern.
    fn path_index(w: &KnochenhainWorld, end: (i32, i32)) -> usize {
        w.path_cells
            .iter()
            .position(|c| c.last() == Some(&end))
            .expect("Weg mit diesem Ende")
    }

    #[test]
    fn tick_is_a_sixtieth_second() {
        assert!((crate::TICK_DT - 1.0 / TPS as f32).abs() < 1e-6);
    }

    #[test]
    fn ac01_day_one_starts_at_the_spawn_with_no_wood_and_full_fire() {
        let w = KnochenhainWorld::new();
        assert_eq!((w.width, w.height), (30, 17));
        assert_eq!(w.player_cell(), (13, 10));
        assert_eq!(
            (w.phase, w.night, w.wood, w.fire_glut),
            (Phase::Day, 1, 0, FIRE_MAX)
        );
        assert_eq!(w.paths.len(), 3);
        assert!(!w.gate_open);
    }

    #[test]
    fn ac02_amigo_walks_four_fields_a_second_and_trees_stop_him() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        let x0 = w.px;
        let right = KnochenInput { dx: 1.0, ..idle() };
        for _ in 0..secs(0.5) {
            w.step(right, &mut p);
        }
        assert!((w.px - x0 - 2.0 * TILE).abs() < 0.5, "{}", w.px - x0);
        // Der Baum auf (11,10) hält ihn links auf.
        place(&mut w, (12, 10));
        let left = KnochenInput { dx: -1.0, ..idle() };
        for _ in 0..secs(1.0) {
            w.step(left, &mut p);
        }
        assert!(w.px - PLAYER_HALF >= 12.0 * TILE - 0.01, "{}", w.px);
        // Das Feuer ist fest, die Sperre auch, solange sie zu ist.
        assert!(w.blocks_amigo(w.fire));
        assert!(w.blocks_amigo((15, 12)));
        w.gate_open = true;
        assert!(!w.blocks_amigo((15, 12)));
    }

    #[test]
    fn ac03_chopping_needs_a_tree_nearby_and_rests_afterwards() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p); // Aktion freischalten
        place(&mut w, (12, 10)); // Baum auf (11,10)
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 1);
        w.step(idle(), &mut p);
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 1, "Hacken ruht 0,3 s");
        run(&mut w, &mut p, CHOP_COOLDOWN as usize);
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 2);
        // Mit der Eisenblüte doppelt.
        p.inventory.add("iron_bloom", 1);
        run(&mut w, &mut p, CHOP_COOLDOWN as usize);
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 4);
        // Kein Baum in der Nähe: nichts.
        place(&mut w, (15, 9));
        run(&mut w, &mut p, CHOP_COOLDOWN as usize);
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 4);
    }

    #[test]
    fn held_action_from_the_loom_does_nothing_until_released() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        place(&mut w, (12, 10));
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 0);
        w.step(idle(), &mut p);
        w.step(press_action(), &mut p);
        assert_eq!(w.wood, 1);
    }

    #[test]
    fn ac04_barricades_go_on_the_nearest_inner_path_field_for_three_wood() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        let build = KnochenInput {
            build: true,
            ..idle()
        };
        place(&mut w, (15, 4));
        w.step(build, &mut p);
        assert!(w.barricades.is_empty(), "ohne Holz nichts");
        w.wood = 7;
        w.step(build, &mut p);
        assert_eq!(
            w.barricades,
            [Barricade {
                cell: (15, 4),
                hp: BARRICADE_HP
            }]
        );
        assert_eq!(w.wood, 4);
        w.step(build, &mut p);
        assert_eq!(w.barricades.len(), 2, "das nächste freie Feld");
        assert!(w.barricades[1].cell == (15, 3) || w.barricades[1].cell == (15, 5));
        // Weit weg vom Weg: nichts.
        w.wood = 9;
        place(&mut w, (5, 12));
        w.step(build, &mut p);
        assert_eq!(w.barricades.len(), 2);
        // Anfang und Ende eines Wegs sind tabu.
        assert!(!w.buildable((15, 1)) && !w.buildable((15, 7)) && w.buildable((15, 2)));
    }

    #[test]
    fn ac05_the_night_comes_after_45_seconds_or_when_called() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        run(&mut w, &mut p, DAY_TICKS as usize - 1);
        assert_eq!(w.phase, Phase::Day);
        run(&mut w, &mut p, 1);
        assert_eq!((w.phase, w.fire_glut), (Phase::Night, FIRE_MAX));

        let mut w = KnochenhainWorld::new();
        let call = KnochenInput {
            call_night: true,
            ..idle()
        };
        w.step(call, &mut p);
        assert_eq!(w.phase, Phase::Night);
        w.phase_ticks = 100;
        w.step(call, &mut p);
        assert_eq!(w.phase_ticks, 101, "in der Nacht geschieht nichts");
    }

    fn spawned_by(night: u32, ticks: usize) -> usize {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.night = night;
        w.start_night();
        w.fire_glut = u32::MAX; // das Feuer soll hier nicht ausgehen
        let mut seen = 0;
        for _ in 0..ticks {
            let before = w.roots.len();
            w.step(idle(), &mut p);
            // Die erste Wurzel erscheint sofort; gezählt wird, was dazukam.
            seen += w.roots.len().saturating_sub(before);
            w.roots.clear();
        }
        seen
    }

    #[test]
    fn ac06_roots_spawn_on_every_path_at_the_night_interval() {
        // Je Weg im ersten Tick eine, dann alle 6 / 4,5 / 3 Sekunden.
        assert_eq!(spawned_by(1, 1), 3);
        assert_eq!(spawned_by(1, secs(6.0) - 1), 3);
        assert_eq!(spawned_by(1, secs(6.0)), 6);
        assert_eq!(spawned_by(2, secs(4.5) - 1), 3);
        assert_eq!(spawned_by(2, secs(4.5)), 6);
        assert_eq!(spawned_by(3, secs(3.0)), 6);
        // Nur in den ersten 30 Sekunden: Nacht 3 hat 10 je Weg.
        assert_eq!(spawned_by(3, secs(40.0) - 1), 30);
        assert_eq!(spawned_by(1, secs(40.0) - 1), 15);
    }

    #[test]
    fn ac07_roots_crawl_and_chew_barricades_once_per_second_however_many() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        let north = path_index(&w, (15, 7));
        w.start_night();
        w.next_spawn = vec![u32::MAX; w.paths.len()];
        w.fire_glut = u32::MAX;
        let (x, y) = w.paths[north][0];
        w.roots.push(Root {
            path: north,
            target: 1,
            x,
            y,
            at_end: false,
        });
        w.step(idle(), &mut p);
        let moved = w.roots[0].y - y;
        assert!((moved - ROOT_SPEED / TPS as f32).abs() < 1e-3, "{moved}");

        // Barrikade auf (15,4): drei Wurzeln warten, sie hält 8 Sekunden.
        w.barricades.push(Barricade {
            cell: (15, 4),
            hp: BARRICADE_HP,
        });
        w.roots.clear();
        for _ in 0..3 {
            w.roots.push(Root {
                path: north,
                target: 1,
                x,
                y,
                at_end: false,
            });
        }
        run(&mut w, &mut p, secs(3.0));
        let waiting_y = w.roots[0].y;
        assert!(waiting_y < 4.0 * TILE, "vor der Barrikade: {waiting_y}");
        let hp = w.barricades[0].hp;
        run(&mut w, &mut p, secs(1.0));
        assert_eq!(
            hp - w.barricades[0].hp,
            TPS,
            "1 pro Sekunde, egal wie viele"
        );
        run(&mut w, &mut p, secs(8.0));
        assert!(w.barricades.is_empty(), "nach 8 Sekunden Nagen weg");
        run(&mut w, &mut p, secs(4.0));
        assert!(
            w.roots.iter().all(|r| r.at_end),
            "danach kriechen sie weiter"
        );
    }

    #[test]
    fn ac08_each_root_at_the_end_burns_one_ember_a_second() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.start_night();
        w.next_spawn = vec![u32::MAX; w.paths.len()];
        for path in 0..2 {
            let (x, y) = *w.paths[path].last().unwrap();
            let target = w.paths[path].len() - 1;
            w.roots.push(Root {
                path,
                target,
                x,
                y,
                at_end: true,
            });
        }
        run(&mut w, &mut p, secs(1.0));
        assert_eq!(w.fire_glut, FIRE_MAX - 2 * TPS);
    }

    #[test]
    fn ac09_strikes_reach_36_pixels_and_rest_afterwards_and_never_chop() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        place(&mut w, (12, 10)); // neben einem Baum
        w.start_night();
        w.next_spawn = vec![u32::MAX; w.paths.len()];
        let (px, py) = (w.px, w.py);
        w.roots.push(Root {
            path: 0,
            target: 1,
            x: px + 35.0,
            y: py,
            at_end: true,
        });
        w.roots.push(Root {
            path: 0,
            target: 1,
            x: px + 37.0,
            y: py,
            at_end: true,
        });
        w.step(press_action(), &mut p);
        assert_eq!(w.roots.len(), 1, "nur die nahe");
        assert_eq!(w.wood, 0, "nachts kein Holz");
        w.roots[0].x = px + 10.0;
        w.step(idle(), &mut p);
        w.step(press_action(), &mut p);
        assert_eq!(w.roots.len(), 1, "der Schlag ruht 0,4 s");
        run(&mut w, &mut p, STRIKE_COOLDOWN as usize);
        w.step(press_action(), &mut p);
        assert!(w.roots.is_empty());
    }

    #[test]
    fn ac10_a_dead_fire_restarts_the_same_night_keeping_wood_and_barricades() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.night = 2;
        w.wood = 5;
        w.barricades.push(Barricade {
            cell: (15, 4),
            hp: 100,
        });
        w.start_night();
        w.next_spawn = vec![u32::MAX; w.paths.len()];
        w.phase_ticks = 500;
        w.fire_glut = 1;
        let (x, y) = *w.paths[0].last().unwrap();
        let target = w.paths[0].len() - 1;
        w.roots.push(Root {
            path: 0,
            target,
            x,
            y,
            at_end: true,
        });
        w.step(idle(), &mut p);
        assert_eq!((w.phase, w.night, w.phase_ticks), (Phase::Night, 2, 0));
        assert_eq!((w.fire_glut, w.fires_out, w.wood), (FIRE_MAX, 1, 5));
        assert_eq!(w.barricades.len(), 1);
        assert!(w.roots.is_empty());
        assert!(matches!(w.notice, Some((Notice::FireOut, _))));
    }

    #[test]
    fn ac11_dawn_withers_the_roots_and_the_third_opens_the_gate() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        w.start_night();
        w.fire_glut = u32::MAX;
        run(&mut w, &mut p, NIGHT_TICKS as usize);
        assert_eq!((w.phase, w.night), (Phase::Day, 2));
        assert!(w.roots.is_empty() && !w.gate_open);
        w.night = 3;
        w.start_night();
        w.fire_glut = u32::MAX;
        run(&mut w, &mut p, NIGHT_TICKS as usize);
        assert!(w.gate_open);
        assert_eq!(w.phase, Phase::Day);
        // Danach kommt keine Nacht mehr.
        run(&mut w, &mut p, DAY_TICKS as usize + 10);
        assert_eq!(w.phase, Phase::Day);
    }

    #[test]
    fn ac12_ac13_the_first_tree_completes_with_stars_and_marrow_once() {
        let mut p = PlayerData::default();
        for (fires, stars) in [(0, 3), (1, 2), (2, 2), (3, 1)] {
            let mut w = KnochenhainWorld::new();
            w.gate_open = true;
            w.fires_out = fires;
            let tree = w.tree;
            place(&mut w, tree);
            assert_eq!(w.step(idle(), &mut p), WorldAction::Complete { stars });
        }
        assert!(p.inventory.has("bone_marrow") && p.has_flag("vela_question_3"));
        // Bei geschlossener Sperre zählt der Baum nicht.
        let mut w = KnochenhainWorld::new();
        let tree = w.tree;
        place(&mut w, tree);
        assert_eq!(w.step(idle(), &mut p), WorldAction::Continue);
        // Nach dem ersten Abschluss kein zweites Mark.
        p.record_world_completion("knochenhain", 3);
        let marrow = p.inventory.count("bone_marrow");
        p.inventory.remove("bone_marrow", marrow);
        let mut w = KnochenhainWorld::new();
        w.gate_open = true;
        let tree = w.tree;
        place(&mut w, tree);
        w.step(idle(), &mut p);
        assert_eq!(p.inventory.count("bone_marrow"), 0);
    }

    // --- AC-14: Referenzspieler -------------------------------------------

    /// Nächstes Feld auf dem kürzesten Weg von `from` zu einem Feld, für das
    /// `goal` gilt (Breitensuche über die Felder, die Amigo betreten kann).
    fn next_step(
        w: &KnochenhainWorld,
        from: (i32, i32),
        goal: impl Fn((i32, i32)) -> bool,
    ) -> Option<(i32, i32)> {
        if goal(from) {
            return Some(from);
        }
        let mut prev = std::collections::HashMap::new();
        let mut queue = VecDeque::from([from]);
        prev.insert(from, from);
        while let Some(cell) = queue.pop_front() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cell.0 + dc, cell.1 + dr);
                if prev.contains_key(&n) || w.blocks_amigo(n) {
                    continue;
                }
                prev.insert(n, cell);
                if goal(n) {
                    let mut step = n;
                    while prev[&step] != from {
                        step = prev[&step];
                    }
                    return Some(step);
                }
                queue.push_back(n);
            }
        }
        None
    }

    /// Richtung zur Mitte des nächsten Felds auf dem Weg zum Ziel.
    fn steer(w: &KnochenhainWorld, goal: impl Fn((i32, i32)) -> bool) -> (f32, f32) {
        let here = w.player_cell();
        let Some(next) = next_step(w, here, goal) else {
            return (0.0, 0.0);
        };
        let (tx, ty) = center(next);
        let (dx, dy) = (tx - w.px, ty - w.py);
        if dx.abs() < 2.5 && dy.abs() < 2.5 {
            return (0.0, 0.0);
        }
        (
            if dx.abs() >= 2.5 { dx.signum() } else { 0.0 },
            if dy.abs() >= 2.5 { dy.signum() } else { 0.0 },
        )
    }

    /// Ein Tick des Referenzspielers: nur Eingaben, keine Eingriffe.
    fn reference_input(w: &KnochenhainWorld, tick: usize) -> KnochenInput {
        const WALLS: [(i32, i32); 4] = [(15, 3), (15, 4), (20, 8), (21, 8)];
        let pulse = tick.is_multiple_of(2);
        if w.gate_open {
            let (dx, dy) = steer(w, |c| c == w.tree);
            return KnochenInput { dx, dy, ..idle() };
        }
        match w.phase {
            Phase::Day => {
                let missing: Vec<_> = WALLS
                    .iter()
                    .copied()
                    .filter(|c| w.barricade_at(*c).is_none())
                    .collect();
                if missing.is_empty() {
                    return KnochenInput {
                        call_night: true,
                        ..idle()
                    };
                }
                if w.wood < BARRICADE_COST * missing.len() as u32 {
                    let near_tree = |c: (i32, i32)| {
                        (-1..=1).any(|dr| (-1..=1).any(|dc| w.is_tree((c.0 + dc, c.1 + dr))))
                    };
                    let (dx, dy) = steer(w, near_tree);
                    let arrived = (dx, dy) == (0.0, 0.0) && near_tree(w.player_cell());
                    return KnochenInput {
                        dx,
                        dy,
                        action: arrived && pulse,
                        ..idle()
                    };
                }
                let target = missing[0];
                let (dx, dy) = steer(w, |c| c == target);
                KnochenInput {
                    dx,
                    dy,
                    build: (dx, dy) == (0.0, 0.0) && w.player_cell() == target,
                    ..idle()
                }
            }
            Phase::Night => {
                let (fx, fy) = center(w.fire);
                let threat = w
                    .roots
                    .iter()
                    .filter(|r| (r.x - fx).hypot(r.y - fy) <= 4.0 * TILE)
                    .min_by(|a, b| {
                        let da = (a.x - fx).hypot(a.y - fy);
                        let db = (b.x - fx).hypot(b.y - fy);
                        da.total_cmp(&db)
                    });
                match threat {
                    Some(r) => {
                        let target = cell_of(r.x, r.y);
                        let close = (r.x - w.px).hypot(r.y - w.py) <= STRIKE_REACH - 4.0;
                        let (dx, dy) = if close {
                            (0.0, 0.0)
                        } else {
                            steer(w, |c| c == target)
                        };
                        KnochenInput {
                            dx,
                            dy,
                            action: close && pulse,
                            ..idle()
                        }
                    }
                    None => {
                        let (dx, dy) = steer(w, |c| c == (14, 7));
                        KnochenInput { dx, dy, ..idle() }
                    }
                }
            }
        }
    }

    impl crate::replay::ReplayWorld for KnochenhainWorld {
        type Input = KnochenInput;

        fn replay_step(&mut self, input: KnochenInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    /// AC-14: Der Referenzspieler; seine Eingaben laufen über das Band
    /// (Spec replays).
    fn reference_run() -> crate::replay::Recording<KnochenInput> {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        let mut tape = crate::replay::Tape::new(&p);
        let mut min_glut = FIRE_MAX;
        for tick in 0..secs(600.0) {
            let input = reference_input(&w, tick);
            if let WorldAction::Complete { stars } = tape.step(&mut w, input, &mut p) {
                assert_eq!(stars, 3);
                assert_eq!(w.fires_out, 0);
                assert!(p.inventory.has("bone_marrow"));
                assert!(min_glut > 0);
                return tape.finish();
            }
            if w.phase == Phase::Night {
                min_glut = min_glut.min(w.fire_glut);
            }
            assert_eq!(
                w.fires_out, 0,
                "Feuer erloschen in Nacht {} (Tick {tick})",
                w.night
            );
        }
        panic!(
            "nicht fertig: Phase {:?}, Nacht {}, Holz {}, offen {}",
            w.phase, w.night, w.wood, w.gate_open
        );
    }

    #[test]
    fn ac14_a_reference_player_holds_three_nights_and_reaches_the_tree() {
        reference_run();
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_knochenhain_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("knochenhain", &fresh, KnochenhainWorld::new);
    }

    #[test]
    fn ac14_doing_nothing_loses_the_fire_in_night_one() {
        let mut w = KnochenhainWorld::new();
        let mut p = PlayerData::default();
        run(&mut w, &mut p, (DAY_TICKS + NIGHT_TICKS) as usize);
        assert!(w.fires_out >= 1);
        assert_eq!(w.night, 1);
    }

    // --- AC-16: Level-Datei -----------------------------------------------

    #[test]
    fn ac16_the_level_file_is_valid_for_editor_and_game() {
        let l = level();
        assert_eq!((l.width, l.height, l.tile_size), (30, 17, 32));
        for kind in [ENTITY_START, ENTITY_CAMP, ENTITY_TREE] {
            assert_eq!(l.spawn_points(kind).len(), 1, "{kind}");
        }
        let solid: Vec<&str> = l
            .layers
            .iter()
            .filter(|x| x.solid)
            .map(|x| x.name.as_str())
            .collect();
        assert_eq!(solid, [LAYER_BONES]);
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        amigo_engine::amigo_core::level::level_from_str(LEVEL_SOURCE).expect("Editor liest sie");
        // Die Wege enden neben dem Feuer.
        let w = KnochenhainWorld::new();
        for cells in &w.path_cells {
            let end = *cells.last().unwrap();
            assert_eq!((end.0 - w.fire.0).abs() + (end.1 - w.fire.1).abs(), 1);
            assert!(
                cells.iter().all(|c| !w.blocks_amigo(*c)),
                "Wege sind begehbar"
            );
        }
    }

    #[test]
    fn ac16_unusable_levels_are_rejected_with_a_reason() {
        let reason = |l: Result<LoadedLevel, String>| match l
            .and_then(|l| KnochenhainWorld::from_level(&l))
        {
            Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
            Err(e) => e,
        };
        for kind in ["player_spawn", "lager", "urbaum"] {
            let quoted = format!("\"{kind}\"");
            assert!(
                reason(changed(&quoted, "\"niemand\"")).contains(kind),
                "{kind}"
            );
        }
        assert!(reason(changed("solid: true", "solid: false")).contains("feste Ebene"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        let no_paths = LEVEL_SOURCE.replace("\"wurzel_", "\"weg_");
        assert!(reason(load_level_from_str(&no_paths)).contains("Wurzelweg"));
    }

    #[test]
    fn ac16_disk_file_wins_and_editor_hints_are_set() {
        let dir = std::env::temp_dir().join(format!("knochen-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);
        let mut w = KnochenhainWorld::new();
        w.init(&mut ctx);
        assert_eq!(ctx.editor_hints().level.as_deref(), Some(LEVEL_NAME));
        assert_eq!(
            ctx.editor_hints().entity_types,
            ["player_spawn", "lager", "urbaum"]
        );
        let moved = LEVEL_SOURCE.replace(
            "x: 432.0,\n            y: 336.0,",
            "x: 400.0,\n            y: 336.0,",
        );
        assert_ne!(moved, LEVEL_SOURCE, "Startpunkt (13,10) in der Datei");
        std::fs::write(dir.join("levels").join("knochenhain.amigo"), moved).unwrap();
        w.init(&mut ctx);
        assert_eq!(w.player_cell(), (12, 10));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --- AC-17: Zeichnen ----------------------------------------------------

    const TEX0: u32 = 900;
    const TILE_FRAMES: usize = 6;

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

    fn draw_list(w: &KnochenhainWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn frame_of(s: &SpriteInstance) -> Option<usize> {
        (s.texture_id == tex(TILESET)).then(|| (s.uv_x * TILE_FRAMES as f32).round() as usize)
    }

    #[test]
    fn ac17_sprites_when_loaded_and_rectangles_otherwise_darker_at_night() {
        let ctx = ctx_with_sprites();
        let mut w = KnochenhainWorld::new();
        place(&mut w, (15, 10));
        (w.camera_x, w.camera_y) = (w.px, w.py);
        w.barricades.push(Barricade {
            cell: (14, 8),
            hp: BARRICADE_HP,
        });
        let day = draw_list(&w, &ctx);
        let count = |list: &[SpriteInstance], name: &str| {
            list.iter().filter(|s| s.texture_id == tex(name)).count()
        };
        assert_eq!(count(&day, "amigo"), 1);
        assert_eq!(count(&day, "knochenhain/feuer"), 1);
        // Mit wenig Glut brennt die Flamme kleiner, am selben Boden.
        let flame = |list: &[SpriteInstance]| {
            list.iter()
                .find(|s| s.texture_id == tex("knochenhain/feuer"))
                .map(|s| (s.height, s.y + s.height))
                .expect("Feuer")
        };
        let mut low = KnochenhainWorld::new();
        place(&mut low, (15, 10));
        (low.camera_x, low.camera_y) = (low.px, low.py);
        low.fire_glut = FIRE_MAX / 5;
        let (full_h, full_foot) = flame(&day);
        let (low_h, low_foot) = flame(&draw_list(&low, &ctx));
        assert!(low_h < full_h * 0.7, "kleiner: {low_h} gegen {full_h}");
        assert!((low_foot - full_foot).abs() < 0.5, "steht auf dem Boden");
        assert_eq!(count(&day, "knochenhain/barrikade"), 1);
        assert_eq!(count(&day, "knochenhain/urbaum"), 1);
        let frames: Vec<usize> = day.iter().filter_map(frame_of).collect();
        assert!(
            frames.iter().filter(|f| **f < FRAME_TREE).count() > 150,
            "Boden"
        );
        assert!(frames.contains(&FRAME_TREE) && frames.contains(&FRAME_GATE));
        assert!(frames.contains(&FRAME_PATH));

        w.start_night();
        w.roots.push(Root {
            path: 0,
            target: 1,
            x: w.px + 40.0,
            y: w.py,
            at_end: false,
        });
        let night = draw_list(&w, &ctx);
        assert_eq!(count(&night, "knochenhain/wurzel"), 1);
        let veil = |list: &[SpriteInstance]| {
            list.iter().any(|s| {
                s.width == crate::SCREEN_W
                    && s.height == crate::SCREEN_H
                    && s.texture_id == TextureId(0)
                    && s.tint.a < 0.6
            })
        };
        assert!(!veil(&day) && veil(&night));

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 200);
    }

    #[test]
    fn ac18_bessi_floats_next_to_amigo() {
        let w = KnochenhainWorld::new();
        let (bx, by) = w.companion_pos(&PlayerData::default()).expect("Bessi");
        let (ox, oy) = w.camera_origin();
        assert!((bx - (w.px - ox)).abs() <= 30.0 && by < w.py - oy);
    }
}
