// Welt 7: Die Sporenwolke (Sammeln mit Ködern)
//
// Kern-Mechanik: Symbionten werden nicht bekämpft, sondern angelockt. Amigo
// legt die passende Pilzsorte als Köder, weicht zurück und wartet. Kommt der
// Symbiont und frisst, schleicht Amigo heran und bindet ihn mit dem Arm.
//
// Verkettung: Der Leuchter macht dunkle Felder begehbar, der Gräber räumt
// Geröll, das Echo trägt das Sporenecho.
//
// Cross-World: verriegelt durch die Eisenblüte vom Amboss.
// Belohnung: Sporenecho (schaltet die Frequenz frei).
//
// Spec: docs/specs/sporenwolke.md

use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{
    draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER,
};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

/// Feldgröße in Pixeln (AC-21, ADR-002).
const TILE: f32 = 32.0;

const PLAYER_SPEED: f32 = 3.75 * TILE;
const PLAYER_HALF: f32 = 10.0;
/// Höhe und Breite von Amigos Sprite.
const FIGURE: f32 = 64.0;
/// Höhe eines Riesenpilzes; er ragt ins Feld darüber.
const CAP_HEIGHT: f32 = 48.0;
/// Kantenlänge eines Symbionten-Sprites.
const SYM_SIZE: f32 = 24.0;
/// Kantenlänge eines Köder-Sprites.
const BAIT_SIZE: f32 = 16.0;

/// Ein Köder lockt bis zu dieser Entfernung vom Nest (AC-05).
pub const LURE_RANGE: f32 = 6.0 * TILE;
/// So weit muss Amigo vom Köder weg sein, damit ein Symbiont aufbricht.
pub const SHY_RANGE: f32 = 4.0 * TILE;
/// Näher als das an einem anfliegenden Symbionten: verscheucht (AC-07).
pub const SCARE_RANGE: f32 = 3.0 * TILE;
/// Bindereichweite zu einem fressenden Symbionten (AC-09).
pub const BIND_RANGE: f32 = 1.5 * TILE;
/// Fresszeit in Sekunden (AC-08).
pub const EAT_SECONDS: f32 = 5.0;
/// Ruhezeit im Nest nach der Heimkehr.
pub const REST_SECONDS: f32 = 2.0;
const APPROACH_SPEED: f32 = 2.5 * TILE;
const RETURN_SPEED: f32 = 5.0 * TILE;

const NOTICE_TIME: f32 = 2.5;

/// Anzahl Symbionten bzw. Ködersorten.
const SPECIES: usize = 3;
const LEUCHTER: usize = 0;
const GRAEBER: usize = 1;
const ECHO: usize = 2;

/// Locale-Keys der Ködersorten (Glutkappe, Blauling, Goldröhrling).
const BAIT_KEYS: [&str; SPECIES] = ["sporen_bait_1", "sporen_bait_2", "sporen_bait_3"];
/// Locale-Keys der Binde-Meldungen (Leuchter, Gräber, Echo).
const BOUND_KEYS: [&str; SPECIES] = ["sporen_bound_1", "sporen_bound_2", "sporen_bound_3"];
/// Farbe je Ködersorte; das Nest des passenden Symbionten trägt dieselbe.
const BAIT_COLORS: [(f32, f32, f32); SPECIES] =
    [(0.95, 0.35, 0.25), (0.35, 0.55, 1.0), (0.95, 0.8, 0.25)];

/// Name der Level-Datei unter `assets/levels/` (ADR-003; Spec:
/// docs/specs/sporenwolke-level-daten.md).
pub const LEVEL_NAME: &str = "sporenwolke";
/// Eingebettete Fassung derselben Datei: Rückfall, wenn sie nicht auf der
/// Platte liegt, und Quelle für Tests ohne Dateisystem-Kontext.
pub const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/sporenwolke.amigo");
/// Ebenen und Entity-Typen der Level-Datei.
const LAYER_FLOOR: &str = "boden";
const LAYER_BLOCKS: &str = "sperren";
const ENTITY_START: &str = "player_spawn";
/// Nest je Art (Leuchter, Gräber, Echo).
const ENTITY_NESTS: [&str; SPECIES] = ["nest_leuchter", "nest_graeber", "nest_echo"];
/// Kachelblatt für Spiel und Editor: Bilder 0–3 Boden, 4 Dickicht, 5 dunkel,
/// 6 dunkel erhellt, 7 Geröll (Kachel-Nummer in der Datei = Bild + 1).
const TILESET: &str = "sporenwolke/tiles";
const FRAME_THICKET: usize = 4;
const FRAME_DARK: usize = 5;
const FRAME_DARK_LIT: usize = 6;
const FRAME_RUBBLE: usize = 7;
/// Kachel-Nummern der Ebene `sperren`.
const TILE_DARK: u16 = FRAME_DARK as u16 + 1;
const TILE_RUBBLE: u16 = FRAME_RUBBLE as u16 + 1;

/// Sprites der Sporenwolke mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 14] = [
    ("amigo", 64, 64),
    ("sporenwolke/tiles", 256, 32),
    ("sporenwolke/pilz_0", 32, 48),
    ("sporenwolke/pilz_1", 32, 48),
    ("sporenwolke/pilz_2", 32, 48),
    ("sporenwolke/nest_0", 32, 32),
    ("sporenwolke/nest_1", 32, 32),
    ("sporenwolke/nest_2", 32, 32),
    ("sporenwolke/koeder_0", 16, 16),
    ("sporenwolke/koeder_1", 16, 16),
    ("sporenwolke/koeder_2", 16, 16),
    ("sporenwolke/symbiont_0", 24, 24),
    ("sporenwolke/symbiont_1", 24, 24),
    ("sporenwolke/symbiont_2", 24, 24),
];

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

const PILZ: [&str; 3] = [
    "sporenwolke/pilz_0",
    "sporenwolke/pilz_1",
    "sporenwolke/pilz_2",
];
const NEST: [&str; SPECIES] = [
    "sporenwolke/nest_0",
    "sporenwolke/nest_1",
    "sporenwolke/nest_2",
];
const KOEDER: [&str; SPECIES] = [
    "sporenwolke/koeder_0",
    "sporenwolke/koeder_1",
    "sporenwolke/koeder_2",
];
const SYMBIONT: [&str; SPECIES] = [
    "sporenwolke/symbiont_0",
    "sporenwolke/symbiont_1",
    "sporenwolke/symbiont_2",
];
const SYMBIONT_ANIM: [&str; SPECIES] = [
    "sporenwolke/symbiont_0/huepf",
    "sporenwolke/symbiont_1/huepf",
    "sporenwolke/symbiont_2/huepf",
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

/// Was nach der Fußlinie sortiert über dem Boden gezeichnet wird (AC-25).
enum Object {
    Cap { x: f32, y: f32, variant: usize },
    Rubble { x: f32, y: f32 },
    Bait,
    Symbiont(usize),
    Amigo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Wall,
    Floor,
    Dark,
    Rubble,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SymState {
    /// Im Nest; `rest` = verbleibende Ruhezeit.
    Home {
        rest: f32,
    },
    /// Unterwegs zum Köder.
    Approaching,
    /// Frisst; verbleibende Sekunden.
    Eating(f32),
    /// Auf dem Heimweg (verscheucht oder ruhig) – reagiert auf nichts.
    Returning,
    Bound,
}

#[derive(Debug, Clone)]
struct Symbiont {
    nest: (usize, usize),
    x: f32,
    y: f32,
    state: SymState,
}

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar).
#[derive(Debug, Clone, Copy, Default)]
struct SporenInput {
    dx: f32,
    dy: f32,
    /// Köderwahl 0..SPECIES (Tasten 1–3).
    select: Option<usize>,
    /// Aktions-Taste in diesem Tick neu gedrückt.
    action: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Scared,
    /// Aktions-Taste gedrückt, aber der fressende Symbiont ist zu weit weg.
    TooFar,
    Bound(usize),
}

pub struct SporenwolkeWorld {
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    /// Kachel-Nummern der Ebene `boden` (0 = keine).
    floor: Vec<u16>,
    symbionts: Vec<Symbiont>,
    /// Liegender Köder: (Sorte, Feld).
    bait: Option<(usize, (usize, usize))>,
    selected: usize,
    scared: u32,

    px: f32,
    py: f32,
    camera_x: f32,
    camera_y: f32,
    notice: Option<(Notice, f32)>,
    /// Amigos Animation und Blickrichtung (AC-24).
    anim: AnimPlayer,
    facing_left: bool,
    sym_anims: [AnimPlayer; SPECIES],
}

impl Default for SporenwolkeWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Mittelpunkt eines Feldes in Weltpixeln.
fn tile_center(c: usize, r: usize) -> (f32, f32) {
    (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0)
}

/// Bewegt den Symbionten höchstens `step` Pixel auf `to` zu. `true`, wenn er
/// angekommen ist.
fn move_towards(s: &mut Symbiont, to: (f32, f32), step: f32) -> bool {
    let d = dist((s.x, s.y), to);
    if d <= step {
        s.x = to.0;
        s.y = to.1;
        return true;
    }
    s.x += (to.0 - s.x) / d * step;
    s.y += (to.1 - s.y) / d * step;
    false
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

impl SporenwolkeWorld {
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht eine leere Lichtung statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Sporenwolke: eingebettetes Level unbrauchbar ({e}), leere Lichtung");
                Self::empty_glade()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich keine spielbare Sporenwolke bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE as u32
            ));
        }
        let (width, height) = (level.width as usize, level.height as usize);
        let cells = width * height;
        // Dickicht ist, was das Level als fest kennzeichnet (Spec feste-ebenen).
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let walls = level.solid_grid();
        let blocks = level
            .find_layer(LAYER_BLOCKS)
            .filter(|layer| layer.tiles.len() == cells)
            .map(|layer| layer.tiles.as_slice());
        let tiles = (0..cells)
            .map(|i| {
                if walls[i] {
                    return Tile::Wall;
                }
                match blocks.map_or(0, |b| b[i]) {
                    TILE_DARK => Tile::Dark,
                    TILE_RUBBLE => Tile::Rubble,
                    _ => Tile::Floor,
                }
            })
            .collect();
        let floor = match level.find_layer(LAYER_FLOOR) {
            Some(layer) if layer.tiles.len() == cells => layer.tiles.clone(),
            _ => vec![1; cells],
        };

        let cell_of_one = |kind: &str| -> Result<(usize, usize), String> {
            match level.spawn_points(kind).as_slice() {
                [(x, y)] => Ok((
                    ((x / TILE).floor().max(0.0) as usize).min(width.saturating_sub(1)),
                    ((y / TILE).floor().max(0.0) as usize).min(height.saturating_sub(1)),
                )),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let start = cell_of_one(ENTITY_START)?;
        let mut nests = [(1, 1); SPECIES];
        for (nest, kind) in nests.iter_mut().zip(ENTITY_NESTS) {
            *nest = cell_of_one(kind)?;
        }
        let mut world = Self::assemble(width, height, tiles, floor, start, nests);
        world.extra = extra_layers(level, &["boden", "pilze", "sperren"]);
        Ok(world)
    }

    /// Leere, von Pilzen umstandene Lichtung: nur der Rückfall von `new`.
    fn empty_glade() -> Self {
        let (width, height) = (20usize, 12usize);
        let tiles = (0..width * height)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                if c == 0 || r == 0 || c == width - 1 || r == height - 1 {
                    Tile::Wall
                } else {
                    Tile::Floor
                }
            })
            .collect();
        let nests = [(4, 3), (10, 3), (15, 3)];
        Self::assemble(width, height, tiles, vec![1; width * height], (2, 9), nests)
    }

    fn assemble(
        width: usize,
        height: usize,
        tiles: Vec<Tile>,
        floor: Vec<u16>,
        start: (usize, usize),
        nests: [(usize, usize); SPECIES],
    ) -> Self {
        let symbionts = nests
            .iter()
            .map(|&nest| {
                let (x, y) = tile_center(nest.0, nest.1);
                Symbiont {
                    nest,
                    x,
                    y,
                    state: SymState::Home { rest: 0.0 },
                }
            })
            .collect();
        let (px, py) = tile_center(start.0, start.1);
        Self {
            extra: Vec::new(),
            width,
            height,
            tiles,
            floor,
            symbionts,
            bait: None,
            selected: 0,
            scared: 0,
            px,
            py,
            camera_x: px,
            camera_y: py,
            notice: None,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
            sym_anims: SYMBIONT_ANIM.map(AnimPlayer::new),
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
            Err(e) => eprintln!("Sporenwolke: Level nicht übernommen ({e})"),
        }
    }

    fn tile(&self, c: i32, r: i32) -> Tile {
        if c < 0 || r < 0 || c >= self.width as i32 || r >= self.height as i32 {
            return Tile::Wall;
        }
        self.tiles[r as usize * self.width + c as usize]
    }

    fn cell_of(x: f32, y: f32) -> (i32, i32) {
        ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
    }

    /// Amigos Feld (sein Mittelpunkt).
    fn player_cell(&self) -> (usize, usize) {
        let (c, r) = Self::cell_of(self.px, self.py);
        (c.max(0) as usize, r.max(0) as usize)
    }

    fn is_bound(&self, species: usize) -> bool {
        self.symbionts[species].state == SymState::Bound
    }

    /// Begehbar: Boden; dunkle Felder mit Leuchter, Geröll mit Gräber (AC-11).
    fn walkable(&self, c: i32, r: i32) -> bool {
        match self.tile(c, r) {
            Tile::Floor => true,
            Tile::Dark => self.is_bound(LEUCHTER),
            Tile::Rubble => self.is_bound(GRAEBER),
            Tile::Wall => false,
        }
    }

    #[cfg(test)]
    fn walkable_at(&self, x: f32, y: f32) -> bool {
        let (c, r) = Self::cell_of(x, y);
        self.walkable(c, r)
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        // Kachel-Kollision der Engine: erst x, dann y.
        let half = (PLAYER_HALF, PLAYER_HALF);
        let moved = move_box((x, y), (dx, dy), half, TILE as u32, |c, r| {
            !self.walkable(c, r)
        });
        (moved.x, moved.y)
    }

    /// Ein Simulationsschritt ohne Tastatur. Reihenfolge laut Spec:
    /// Köderwahl → Bewegung → Aktion (Binden vor Legen) → Symbionten.
    fn step(&mut self, input: SporenInput, player: &mut PlayerData) -> WorldAction {
        let dt = crate::TICK_DT;
        if let Some((_, t)) = &mut self.notice {
            *t -= dt;
            if *t <= 0.0 {
                self.notice = None;
            }
        }

        // --- Köderwahl (AC-03) ---
        if let Some(i) = input.select {
            if i < SPECIES {
                self.selected = i;
            }
        }

        // --- Bewegung ---
        let len = (input.dx * input.dx + input.dy * input.dy).sqrt();
        if input.dx != 0.0 {
            self.facing_left = input.dx < 0.0;
        }
        let want = if len > 0.0 { ANIM_LAUF } else { ANIM_STAND };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
        if len > 0.0 {
            let (nx, ny) = self.try_move(
                self.px,
                self.py,
                input.dx / len * PLAYER_SPEED * dt,
                input.dy / len * PLAYER_SPEED * dt,
            );
            self.px = nx;
            self.py = ny;
        }

        // --- Aktion: Binden hat Vorrang vor Köderlegen (AC-04, AC-09) ---
        if input.action {
            let amigo = (self.px, self.py);
            let target = self.symbionts.iter().position(|s| {
                matches!(s.state, SymState::Eating(_)) && dist(amigo, (s.x, s.y)) <= BIND_RANGE
            });
            if let Some(i) = target {
                self.symbionts[i].state = SymState::Bound;
                self.bait = None;
                self.notice = Some((Notice::Bound(i), NOTICE_TIME));
                if i == ECHO {
                    if !player.worlds_completed.contains("sporenwolke") {
                        player.inventory.add("spore_echo", 1);
                    }
                    return WorldAction::Complete {
                        stars: self.stars(),
                    };
                }
            } else if self
                .symbionts
                .iter()
                .any(|s| matches!(s.state, SymState::Eating(_)))
            {
                // Während des Fressens legt die Taste keinen Köder (AC-20):
                // ein Druck knapp außer Reichweite soll den Moment nicht
                // zerstören.
                self.notice = Some((Notice::TooFar, NOTICE_TIME));
            } else {
                self.bait = Some((self.selected, self.player_cell()));
                // Wer zum alten Köder unterwegs war, kehrt ruhig heim.
                for s in &mut self.symbionts {
                    if s.state == SymState::Approaching {
                        s.state = SymState::Returning;
                    }
                }
            }
        }

        self.update_symbionts(dt);

        // Kamera folgt, auf die Karte begrenzt.
        let lerp = 6.0 * dt;
        self.camera_x += (self.px - self.camera_x) * lerp;
        self.camera_y += (self.py - self.camera_y) * lerp;

        WorldAction::Continue
    }

    /// Zustandsautomat der Symbionten (AC-05 bis AC-10).
    fn update_symbionts(&mut self, dt: f32) {
        let amigo = (self.px, self.py);
        let bait = self.bait.map(|(kind, (c, r))| (kind, tile_center(c, r)));
        let mut eaten = false;
        for (i, s) in self.symbionts.iter_mut().enumerate() {
            let nest = tile_center(s.nest.0, s.nest.1);
            match s.state {
                SymState::Home { rest } => {
                    let rest = (rest - dt).max(0.0);
                    s.state = SymState::Home { rest };
                    if let Some((kind, pos)) = bait {
                        if rest <= 0.0
                            && kind == i
                            && dist(pos, nest) <= LURE_RANGE
                            && dist(amigo, pos) >= SHY_RANGE
                            // Steht Amigo am Nest, würde der Symbiont sofort
                            // wieder verscheucht – er wartet lieber.
                            && dist(amigo, nest) >= SCARE_RANGE
                        {
                            s.state = SymState::Approaching;
                        }
                    }
                }
                SymState::Approaching => match bait {
                    Some((kind, pos)) if kind == i => {
                        if dist(amigo, (s.x, s.y)) < SCARE_RANGE {
                            s.state = SymState::Returning;
                            self.scared += 1;
                            self.notice = Some((Notice::Scared, NOTICE_TIME));
                        } else if move_towards(s, pos, APPROACH_SPEED * dt) {
                            s.state = SymState::Eating(EAT_SECONDS);
                        }
                    }
                    _ => s.state = SymState::Returning,
                },
                SymState::Eating(left) => {
                    let left = left - dt;
                    if left <= 0.0 {
                        eaten = true;
                        s.state = SymState::Returning;
                    } else {
                        s.state = SymState::Eating(left);
                    }
                }
                SymState::Returning => {
                    if move_towards(s, nest, RETURN_SPEED * dt) {
                        s.state = SymState::Home { rest: REST_SECONDS };
                    }
                }
                SymState::Bound => {
                    // Gebundene schweben Amigo hinterher (nur Darstellung).
                    let slot = (amigo.0 - 26.0 - 18.0 * i as f32, amigo.1 - 14.0);
                    s.x += (slot.0 - s.x) * (4.0 * dt).min(1.0);
                    s.y += (slot.1 - s.y) * (4.0 * dt).min(1.0);
                }
            }
        }
        if eaten {
            self.bait = None;
        }
    }

    /// Gibt es einen ungebundenen Symbionten, den dieser Köder locken kann?
    fn bait_has_taker(&self, kind: usize, pos: (f32, f32)) -> bool {
        self.symbionts.get(kind).is_some_and(|s| {
            s.state != SymState::Bound && dist(pos, tile_center(s.nest.0, s.nest.1)) <= LURE_RANGE
        })
    }

    /// Linke obere Ecke des Bildausschnitts in Weltpixeln.
    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (self.width as f32 * TILE, self.height as f32 * TILE);
        // Der Bildrand bleibt in der Karte (AC-22). Der Kamerapunkt wird an
        // der Bildmitte gezeichnet, also bei (DESIGN_CX, DESIGN_CY).
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }

    /// Sterne nach Verscheucht-Zähler: 0 → 3, 1–2 → 2, mehr → 1.
    fn stars(&self) -> u8 {
        match self.scared {
            0 => 3,
            1 | 2 => 2,
            _ => 1,
        }
    }
}

impl World for SporenwolkeWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[
            ENTITY_START,
            ENTITY_NESTS[0],
            ENTITY_NESTS[1],
            ENTITY_NESTS[2],
        ]);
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
        if ctx.level_reloaded(LEVEL_NAME) {
            self.reload_from_disk(ctx);
        }
        player.worlds_visited.insert("sporenwolke".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = SporenInput::default();
        if input::held(ctx, act::LEFT) {
            input.dx -= 1.0;
        }
        if input::held(ctx, act::RIGHT) {
            input.dx += 1.0;
        }
        if input::held(ctx, act::UP) {
            input.dy -= 1.0;
        }
        if input::held(ctx, act::DOWN) {
            input.dy += 1.0;
        }
        for (i, slot) in [act::SLOT_1, act::SLOT_2, act::SLOT_3]
            .into_iter()
            .enumerate()
        {
            if input::pressed(ctx, slot) {
                input.select = Some(i);
            }
        }
        // „Weiter“ schaltet zum nächsten Köder: die Wahl ohne Zifferntasten
        // (Gamepad).
        if input.select.is_none() && input::pressed(ctx, act::NEXT) {
            input.select = Some((self.selected + 1) % SPECIES);
        }
        input.action = input::pressed(ctx, act::ACTION);
        self.anim.advance(ctx.assets.animations());
        for a in &mut self.sym_anims {
            a.advance(ctx.assets.animations());
        }
        self.step(input, player)
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();
        ctx.draw_rect(crate::view_rect(), Color::new(0.03, 0.07, 0.05, 1.0));
        let lit = self.is_bound(LEUCHTER);
        let dug = self.is_bound(GRAEBER);
        let mut objects: Vec<(f32, Object)> = Vec::new();

        // --- Boden ---
        for r in 0..self.height {
            for c in 0..self.width {
                let x = c as f32 * TILE - cam_x;
                let y = r as f32 * TILE - cam_y;
                // Pilzkappen ragen 16 Pixel nach oben, also unten etwas mehr.
                if !(crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x)
                    || !(crate::VIEW_TOP - TILE..=crate::VIEW_BOTTOM + TILE / 2.0).contains(&y)
                {
                    continue;
                }
                let rect = Rect::new(x, y, TILE, TILE);
                // Welches Bodenfeld hier liegt, sagt die Ebene `boden`.
                let variant =
                    (self.floor[r * self.width + c].max(1) as usize - 1).min(FRAME_THICKET - 1);
                let floor_color = Color::new(0.10, 0.20, 0.14, 1.0);
                let floor = |ctx: &mut DrawContext| {
                    tile_or(ctx, variant, x, y, |ctx| {
                        ctx.draw_rect(rect, floor_color);
                    });
                };
                match self.tiles[r * self.width + c] {
                    Tile::Floor => floor(ctx),
                    Tile::Wall => {
                        tile_or(ctx, FRAME_THICKET, x, y, |ctx| {
                            ctx.draw_rect(rect, Color::new(0.06, 0.10, 0.09, 1.0));
                        });
                        let variant = (c * 5 + r * 11) % PILZ.len();
                        objects.push((y + TILE, Object::Cap { x, y, variant }));
                    }
                    Tile::Dark if lit => {
                        tile_or(ctx, FRAME_DARK_LIT, x, y, |ctx| {
                            ctx.draw_rect(rect, floor_color);
                            ctx.draw_rect(rect, Color::new(1.0, 0.6, 0.3, 0.15));
                        });
                    }
                    Tile::Dark => {
                        tile_or(ctx, FRAME_DARK, x, y, |ctx| {
                            ctx.draw_rect(rect, Color::new(0.0, 0.0, 0.0, 1.0));
                        });
                    }
                    Tile::Rubble => {
                        floor(ctx);
                        if !dug {
                            objects.push((y + TILE, Object::Rubble { x, y }));
                        }
                    }
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE, TILESET, (cam_x, cam_y));

        // --- Nester in der Farbe ihres Köders (einziger Hinweis, AC-18) ---
        for (i, s) in self.symbionts.iter().enumerate() {
            let (r, g, b) = BAIT_COLORS[i];
            let x = s.nest.0 as f32 * TILE - cam_x;
            let y = s.nest.1 as f32 * TILE - cam_y;
            sprite_or(ctx, NEST[i], x, y, false, |ctx| {
                ctx.draw_rect(Rect::new(x, y, TILE, TILE), Color::new(r, g, b, 0.25));
                ctx.draw_rect(
                    Rect::new(x + 6.0, y + 6.0, 20.0, 20.0),
                    Color::new(r * 0.5, g * 0.5, b * 0.5, 1.0),
                );
                ctx.draw_rect(
                    Rect::new(x + 10.0, y + 10.0, 12.0, 12.0),
                    Color::new(0.03, 0.05, 0.04, 1.0),
                );
            });
        }

        // --- Abstandsring um den Köder: rot, solange Amigo zu nah ist ---
        if let Some((kind, (c, r))) = self.bait {
            let (bx, by) = tile_center(c, r);
            let far = dist((self.px, self.py), (bx, by)) >= SHY_RANGE;
            // Grau: kein Symbiont reagiert auf diesen Köder (falsche Sorte
            // für die Gegend oder zu weit vom Nest). Rot: Amigo steht zu nah.
            // Grün: jetzt kann einer kommen.
            let ring = if !self.bait_has_taker(kind, (bx, by)) {
                Color::new(0.6, 0.6, 0.6, 0.45)
            } else if far {
                Color::new(0.5, 0.9, 0.5, 0.7)
            } else {
                Color::new(0.95, 0.35, 0.3, 0.8)
            };
            for k in 0..48 {
                let a = k as f32 / 48.0 * std::f32::consts::TAU;
                ctx.draw_rect(
                    Rect::new(
                        bx + a.cos() * SHY_RANGE - cam_x - 1.0,
                        by + a.sin() * SHY_RANGE - cam_y - 1.0,
                        2.0,
                        2.0,
                    ),
                    ring,
                );
            }
            objects.push((by - cam_y + BAIT_SIZE / 2.0, Object::Bait));
        }

        // Im Nest sind Symbionten unsichtbar.
        for (i, s) in self.symbionts.iter().enumerate() {
            if !matches!(s.state, SymState::Home { .. }) {
                objects.push((s.y - cam_y + SYM_SIZE / 2.0, Object::Symbiont(i)));
            }
        }
        objects.push((self.py - cam_y + PLAYER_HALF, Object::Amigo));
        objects.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (feet, object) in objects {
            match object {
                Object::Cap { x, y, variant } => {
                    sprite_or(ctx, PILZ[variant], x, y + TILE - CAP_HEIGHT, false, |ctx| {
                        let cap = match variant {
                            0 => Color::new(0.45, 0.20, 0.55, 1.0),
                            1 => Color::new(0.20, 0.45, 0.50, 1.0),
                            _ => Color::new(0.50, 0.30, 0.40, 1.0),
                        };
                        ctx.draw_rect(Rect::new(x + 2.0, y - 12.0, 28.0, 18.0), cap);
                        ctx.draw_rect(
                            Rect::new(x + 12.0, y + 6.0, 8.0, 26.0),
                            Color::new(0.75, 0.75, 0.65, 1.0),
                        );
                    });
                }
                Object::Rubble { x, y } => {
                    tile_or(ctx, FRAME_RUBBLE, x, y, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x + 2.0, y + 10.0, 16.0, 20.0),
                            Color::new(0.42, 0.40, 0.38, 1.0),
                        );
                        ctx.draw_rect(
                            Rect::new(x + 14.0, y + 2.0, 16.0, 18.0),
                            Color::new(0.52, 0.50, 0.46, 1.0),
                        );
                    });
                }
                Object::Bait => {
                    let Some((kind, (c, r))) = self.bait else {
                        continue;
                    };
                    let (bx, by) = tile_center(c, r);
                    let (x, y) = (bx - cam_x, by - cam_y);
                    let (cr, cg, cb) = BAIT_COLORS[kind];
                    let half = BAIT_SIZE / 2.0;
                    sprite_or(ctx, KOEDER[kind], x - half, y - half, false, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x - 7.0, y - 8.0, 14.0, 7.0),
                            Color::new(cr, cg, cb, 1.0),
                        );
                        ctx.draw_rect(
                            Rect::new(x - 2.0, y - 1.0, 4.0, 8.0),
                            Color::new(0.85, 0.85, 0.75, 1.0),
                        );
                    });
                }
                Object::Symbiont(i) => {
                    let s = &self.symbionts[i];
                    let (r, g, b) = BAIT_COLORS[i];
                    let (x, y) = (s.x - cam_x, s.y - cam_y);
                    let eating = matches!(s.state, SymState::Eating(_));
                    let pos = RenderVec2::new(x - SYM_SIZE / 2.0, y - SYM_SIZE / 2.0);
                    // Hüpfend, beim Fressen still; sonst das erste Bild, sonst Rechtecke.
                    let before = ctx.sprites.len();
                    if !eating {
                        ctx.draw_animated_ex(SYMBIONT[i], &self.sym_anims[i], pos, |_| {});
                    }
                    if ctx.sprites.len() == before {
                        ctx.draw_frame_ex(SYMBIONT[i], 0, pos, |_| {});
                    }
                    if ctx.sprites.len() == before {
                        let bob = if eating {
                            0.0
                        } else {
                            ((s.x + s.y) * 0.15).sin() * 2.0
                        };
                        ctx.draw_rect(
                            Rect::new(x - 10.0, y - 10.0 + bob, 20.0, 20.0),
                            Color::new(r, g, b, 0.25),
                        );
                        ctx.draw_rect(
                            Rect::new(x - 6.0, y - 6.0 + bob, 12.0, 12.0),
                            Color::new(r, g, b, 1.0),
                        );
                        for ex in [-4.0, 1.0] {
                            ctx.draw_rect(
                                Rect::new(x + ex, y - 4.0 + bob, 3.0, 3.0),
                                Color::new(0.05, 0.05, 0.05, 1.0),
                            );
                        }
                    }
                    // Fresszeit als schrumpfender Balken über dem Symbionten.
                    if let SymState::Eating(left) = s.state {
                        let w = 24.0 * (left / EAT_SECONDS).clamp(0.0, 1.0);
                        ctx.draw_rect(
                            Rect::new(x - 12.0, y - 18.0, w, 3.0),
                            Color::new(0.9, 0.9, 0.9, 0.9),
                        );
                    }
                }
                Object::Amigo => {
                    let (x, y) = (self.px - cam_x, feet);
                    let pos = RenderVec2::new(x - FIGURE / 2.0, y - FIGURE);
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
                                y - PLAYER_HALF * 2.0,
                                PLAYER_HALF * 2.0,
                                PLAYER_HALF * 2.0,
                            ),
                            Color::new(0.9, 0.85, 0.7, 1.0),
                        );
                        ctx.draw_rect(
                            Rect::new(x + 8.0, y - 14.0, 6.0, 12.0),
                            Color::new(0.85, 0.5, 0.25, 1.0),
                        );
                    }
                }
            }
        }

        // --- HUD ---
        // Die Karte füllt das ganze Bild: dunkle Streifen halten die Schrift
        // oben und unten lesbar.
        let strip = Color::new(0.01, 0.03, 0.02, 0.6);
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
        draw_hud(ctx, player, "Sporenwolke", &Genre::Collection, locale);
        let (cr, cg, cb) = BAIT_COLORS[self.selected];
        ctx.draw_rect(
            Rect::new(150.0, crate::HUD_ROW1 + 1.0, 6.0, 6.0),
            Color::new(cr, cg, cb, 1.0),
        );
        ctx.draw_text(
            &locale.get_fmt(
                "sporen_selected",
                &[("name", &locale.get(BAIT_KEYS[self.selected]))],
            ),
            160.0,
            crate::HUD_ROW1,
            Color::new(0.8, 0.9, 0.8, 0.9),
        );
        ctx.draw_text(
            &locale.get_fmt("sporen_scared", &[("count", &self.scared.to_string())]),
            160.0,
            crate::HUD_ROW2,
            Color::new(0.6, 0.7, 0.6, 0.8),
        );
        if let Some((n, _)) = self.notice {
            let text = match n {
                Notice::Scared => locale.get("sporen_notice_scared"),
                Notice::TooFar => locale.get("sporen_notice_too_far"),
                Notice::Bound(i) => locale.get(BOUND_KEYS[i.min(SPECIES - 1)]),
            };
            ctx.draw_text(&text, 120.0, 120.0, Color::new(0.9, 1.0, 0.9, 1.0));
        }
        ctx.draw_text(
            &locale.get("sporen_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.5, 0.6, 0.5, 0.8),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        let (cx, cy) = self.camera_origin();
        Some((self.px - cx + 24.0, self.py - cy - 34.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn ticks(seconds: f32) -> usize {
        (seconds / crate::TICK_DT).round() as usize
    }

    fn idle() -> SporenInput {
        SporenInput::default()
    }

    fn action() -> SporenInput {
        SporenInput {
            action: true,
            ..idle()
        }
    }

    fn select(i: usize) -> SporenInput {
        SporenInput {
            select: Some(i),
            ..idle()
        }
    }

    fn place(w: &mut SporenwolkeWorld, c: usize, r: usize) {
        let (x, y) = tile_center(c, r);
        w.px = x;
        w.py = y;
    }

    fn run(w: &mut SporenwolkeWorld, p: &mut PlayerData, seconds: f32) {
        for _ in 0..ticks(seconds) {
            w.step(idle(), p);
        }
    }

    /// Legt Köder `kind` auf Feld (c, r) und stellt Amigo danach auf `away`.
    fn bait_at(
        w: &mut SporenwolkeWorld,
        p: &mut PlayerData,
        kind: usize,
        cell: (usize, usize),
        away: (usize, usize),
    ) {
        w.step(select(kind), p);
        place(w, cell.0, cell.1);
        w.step(action(), p);
        assert_eq!(w.bait, Some((kind, cell)));
        place(w, away.0, away.1);
    }

    fn state(w: &SporenwolkeWorld, s: usize) -> SymState {
        w.symbionts[s].state
    }

    // Felder für die Leuchter-Tests: Nest (4,3), Köder (4,8), Warteplatz (4,13).
    const NEST0_BAIT: (usize, usize) = (4, 8);
    const NEST0_WAIT: (usize, usize) = (4, 13);

    // --- AC-01 / AC-03 -------------------------------------------------------

    #[test]
    fn ac01_initial_state() {
        let w = SporenwolkeWorld::new();
        assert_eq!(w.player_cell(), start_cell());
        assert!(w
            .symbionts
            .iter()
            .all(|s| matches!(s.state, SymState::Home { .. })));
        assert_eq!(w.bait, None);
        assert_eq!(w.selected, 0);
        assert_eq!(w.scared, 0);
    }

    #[test]
    fn ac03_number_keys_select_bait_without_changing_lying_bait() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        w.step(action(), &mut p);
        let lying = w.bait;
        assert_eq!(lying.map(|b| b.0), Some(0));
        for i in [1, 2, 0] {
            w.step(select(i), &mut p);
            assert_eq!(w.selected, i);
            assert_eq!(w.bait, lying, "liegender Köder bleibt");
        }
    }

    // --- AC-02 / AC-11 -------------------------------------------------------

    #[test]
    fn ac02_ac11_dark_and_rubble_block_until_symbiont_is_bound() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        // Vor dem dunklen Durchgang (11,8).
        place(&mut w, 10, 8);
        for _ in 0..ticks(2.0) {
            w.step(SporenInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert_eq!(w.player_cell().0, 10, "dunkles Feld sperrt");
        assert!(
            w.px + PLAYER_HALF < 11.0 * TILE,
            "Kollisionsbox bleibt draußen"
        );
        w.symbionts[LEUCHTER].state = SymState::Bound;
        for _ in 0..ticks(1.0) {
            w.step(SporenInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert!(w.player_cell().0 >= 12, "mit Leuchter begehbar");

        // Vor dem Geröll (22,8).
        place(&mut w, 21, 8);
        for _ in 0..ticks(2.0) {
            w.step(SporenInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert_eq!(w.player_cell().0, 21, "Geröll sperrt");
        w.symbionts[GRAEBER].state = SymState::Bound;
        for _ in 0..ticks(1.0) {
            w.step(SporenInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert!(w.player_cell().0 >= 23, "mit Gräber begehbar");

        // Diagonal an einer Pilz-Ecke vorbei: (7,7) ist ein Riesenpilz. Von
        // links unten kommend darf keine Ecke der Kollisionsbox hinein.
        let mut c = SporenwolkeWorld::new();
        place(&mut c, 6, 9);
        c.px += 6.0;
        for _ in 0..ticks(2.0) {
            c.step(
                SporenInput {
                    dx: 1.0,
                    dy: -1.0,
                    ..idle()
                },
                &mut p,
            );
            for (ox, oy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                assert!(
                    c.walkable_at(c.px + ox * PLAYER_HALF, c.py + oy * PLAYER_HALF),
                    "Ecke der Kollisionsbox im Pilz"
                );
            }
        }

        // Riesenpilz (Wand) sperrt immer.
        place(&mut w, 1, 1);
        for _ in 0..ticks(1.0) {
            w.step(
                SporenInput {
                    dx: -1.0,
                    dy: -1.0,
                    ..idle()
                },
                &mut p,
            );
        }
        assert_eq!(w.player_cell(), (1, 1));
    }

    // --- AC-04 ---------------------------------------------------------------

    #[test]
    fn ac04_new_bait_replaces_old_and_sends_symbiont_home_unscared() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        bait_at(&mut w, &mut p, LEUCHTER, NEST0_BAIT, NEST0_WAIT);
        run(&mut w, &mut p, 0.5);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
        // Neuer Köder derselben Sorte am Warteplatz: Der Symbiont schwenkt
        // nicht im Flug um, sondern kehrt heim.
        w.step(action(), &mut p);
        assert_eq!(w.bait, Some((LEUCHTER, NEST0_WAIT)), "alter Köder ist weg");
        assert_eq!(state(&w, LEUCHTER), SymState::Returning);
        assert_eq!(w.scared, 0, "zählt nicht als verscheucht");
    }

    // --- AC-20 ---------------------------------------------------------------

    #[test]
    fn ac20_action_places_no_bait_while_a_symbiont_eats() {
        let mut p = PlayerData::default();
        let mut w = eating_leuchter(&mut p);
        // Am Warteplatz, weit außerhalb der Bindereichweite.
        w.step(select(GRAEBER), &mut p);
        w.step(action(), &mut p);
        assert_eq!(w.bait, Some((LEUCHTER, NEST0_BAIT)), "kein neuer Köder");
        assert!(matches!(state(&w, LEUCHTER), SymState::Eating(_)));
        assert_eq!(w.notice.map(|n| n.0), Some(Notice::TooFar));
        assert_eq!(w.scared, 0);
    }

    // --- AC-05 / AC-06 -------------------------------------------------------

    #[test]
    fn ac05_matching_bait_in_range_lures_at_fixed_speed_in_a_straight_line() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        bait_at(&mut w, &mut p, LEUCHTER, NEST0_BAIT, NEST0_WAIT);
        w.step(idle(), &mut p);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
        let nest = tile_center(4, 3);
        let before = (w.symbionts[0].x, w.symbionts[0].y);
        run(&mut w, &mut p, 1.0);
        let after = (w.symbionts[0].x, w.symbionts[0].y);
        assert!(
            (dist(before, after) - APPROACH_SPEED).abs() < 1.0,
            "40 px/s"
        );
        assert!((after.0 - nest.0).abs() < 0.01, "geradlinig nach unten");
        // Einmal unterwegs, stört Amigos Nähe zum Köder nicht (nur AC-07 zählt):
        // Amigo geht auf 3,5 Felder an den Köder, bleibt aber > 3 Felder vom
        // Symbionten weg.
        w.px = tile_center(4, 8).0 + 3.5 * TILE;
        w.py = tile_center(4, 8).1 + 0.5 * TILE;
        w.step(idle(), &mut p);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
    }

    #[test]
    fn ac06_wrong_bait_far_bait_near_amigo_or_rest_keeps_symbiont_home() {
        let mut p = PlayerData::default();
        let home = |w: &SporenwolkeWorld| matches!(state(w, LEUCHTER), SymState::Home { .. });

        // Falsche Sorte direkt neben dem Nest.
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, &mut p, GRAEBER, (4, 4), (4, 13));
        run(&mut w, &mut p, 3.0);
        assert!(home(&w), "falscher Köder");

        // Richtige Sorte, aber 7 Felder vom Nest.
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, &mut p, LEUCHTER, (4, 10), (4, 15));
        run(&mut w, &mut p, 3.0);
        assert!(home(&w), "zu weit vom Nest");

        // Richtige Sorte in Reichweite, Amigo bleibt 3 Felder daneben.
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, &mut p, LEUCHTER, NEST0_BAIT, (4, 11));
        run(&mut w, &mut p, 3.0);
        assert!(home(&w), "Amigo zu nah am Köder");

        // Ruhezeit läuft.
        let mut w = SporenwolkeWorld::new();
        w.symbionts[LEUCHTER].state = SymState::Home { rest: REST_SECONDS };
        bait_at(&mut w, &mut p, LEUCHTER, NEST0_BAIT, NEST0_WAIT);
        run(&mut w, &mut p, REST_SECONDS - 0.5);
        assert!(home(&w), "Ruhezeit");
        run(&mut w, &mut p, 1.0);
        assert_eq!(
            state(&w, LEUCHTER),
            SymState::Approaching,
            "danach bricht er auf"
        );
    }

    #[test]
    fn ac05_ac06_exact_boundaries_of_lure_and_shy_range() {
        let mut p = PlayerData::default();
        // Genau 6 Felder vom Nest, Amigo genau 4 Felder vom Köder: bricht auf.
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, &mut p, LEUCHTER, (4, 9), (8, 9));
        w.step(idle(), &mut p);
        assert_eq!(
            state(&w, LEUCHTER),
            SymState::Approaching,
            "6 und 4 genügen"
        );
        // Ein Pixel näher am Köder: bleibt im Nest.
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, &mut p, LEUCHTER, (4, 9), (8, 9));
        w.px -= 1.0;
        run(&mut w, &mut p, 1.0);
        assert!(matches!(state(&w, LEUCHTER), SymState::Home { .. }));
    }

    /// Regression: Wer geduldig neben dem Nest wartet (weit vom Köder, aber
    /// näher als die Scheu-Distanz am Nest), darf den Symbionten nicht im
    /// Zwei-Sekunden-Takt verscheuchen. Er bricht dann gar nicht erst auf.
    #[test]
    fn waiting_next_to_the_nest_does_not_scare_in_a_loop() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        // Köder 6 Felder unter dem Nest (4,3), Amigo 2 Felder über dem Nest.
        bait_at(&mut w, &mut p, LEUCHTER, (4, 9), (4, 1));
        run(&mut w, &mut p, 10.0);
        assert_eq!(w.scared, 0, "kein Verscheuchen ohne Zutun");
        assert!(matches!(state(&w, LEUCHTER), SymState::Home { .. }));
        // Geht Amigo vom Nest weg, bricht der Symbiont auf.
        place(&mut w, 9, 1);
        run(&mut w, &mut p, 0.5);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
    }

    #[test]
    fn bait_ring_hint_knows_whether_anyone_can_come() {
        let mut w = SporenwolkeWorld::new();
        let near = tile_center(4, 8);
        assert!(w.bait_has_taker(LEUCHTER, near));
        assert!(
            !w.bait_has_taker(GRAEBER, near),
            "falsche Sorte für diese Lichtung"
        );
        assert!(
            !w.bait_has_taker(LEUCHTER, tile_center(4, 10)),
            "zu weit vom Nest"
        );
        w.symbionts[LEUCHTER].state = SymState::Bound;
        assert!(!w.bait_has_taker(LEUCHTER, near), "schon gebunden");
    }

    // --- AC-07 ---------------------------------------------------------------

    #[test]
    fn ac07_approaching_symbiont_is_scared_by_amigo_and_can_return_later() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        bait_at(&mut w, &mut p, LEUCHTER, NEST0_BAIT, NEST0_WAIT);
        run(&mut w, &mut p, 0.5);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
        // Amigo stellt sich 2 Felder neben den Symbionten.
        w.px = w.symbionts[0].x + 2.0 * TILE;
        w.py = w.symbionts[0].y;
        w.step(idle(), &mut p);
        assert_eq!(state(&w, LEUCHTER), SymState::Returning);
        assert_eq!(w.scared, 1);
        assert_eq!(w.bait, Some((LEUCHTER, NEST0_BAIT)), "Köder bleibt liegen");
        // Auf dem Heimweg reagiert er auf nichts, auch nicht auf Amigo.
        w.step(idle(), &mut p);
        assert_eq!(w.scared, 1);

        // Amigo geht weg: Heimweg, Ruhezeit, dann erneut unterwegs.
        place(&mut w, NEST0_WAIT.0, NEST0_WAIT.1);
        run(&mut w, &mut p, 1.0);
        assert!(matches!(state(&w, LEUCHTER), SymState::Home { rest } if rest > 0.0));
        run(&mut w, &mut p, REST_SECONDS + 0.2);
        assert_eq!(state(&w, LEUCHTER), SymState::Approaching);
        assert_eq!(w.scared, 1);
    }

    // --- AC-08 / AC-09 / AC-10 -----------------------------------------------

    /// Lockt den Leuchter an und wartet, bis er frisst.
    fn eating_leuchter(p: &mut PlayerData) -> SporenwolkeWorld {
        let mut w = SporenwolkeWorld::new();
        bait_at(&mut w, p, LEUCHTER, NEST0_BAIT, NEST0_WAIT);
        for _ in 0..ticks(10.0) {
            w.step(idle(), p);
            if matches!(state(&w, LEUCHTER), SymState::Eating(_)) {
                return w;
            }
        }
        panic!("Leuchter hat den Köder nicht erreicht");
    }

    #[test]
    fn ac08_eating_symbiont_ignores_amigo_for_five_seconds() {
        let mut p = PlayerData::default();
        let mut w = eating_leuchter(&mut p);
        // Amigo stellt sich direkt daneben.
        place(&mut w, NEST0_BAIT.0 + 1, NEST0_BAIT.1);
        run(&mut w, &mut p, EAT_SECONDS - 0.5);
        assert!(matches!(state(&w, LEUCHTER), SymState::Eating(_)));
        assert_eq!(w.scared, 0);
    }

    #[test]
    fn ac09_action_in_range_binds_and_does_not_place_bait() {
        let mut p = PlayerData::default();
        let mut w = eating_leuchter(&mut p);
        // 2 Felder entfernt: außerhalb der Bindereichweite → bindet nicht.
        place(&mut w, NEST0_BAIT.0 + 2, NEST0_BAIT.1);
        w.step(action(), &mut p);
        assert!(matches!(state(&w, LEUCHTER), SymState::Eating(_)));

        let mut w = eating_leuchter(&mut p);
        place(&mut w, NEST0_BAIT.0 + 1, NEST0_BAIT.1);
        w.step(action(), &mut p);
        assert_eq!(state(&w, LEUCHTER), SymState::Bound);
        assert_eq!(w.bait, None, "Köder verbraucht, kein neuer gelegt");
    }

    #[test]
    fn ac10_unbound_symbiont_finishes_eating_and_goes_home_unscared() {
        let mut p = PlayerData::default();
        let mut w = eating_leuchter(&mut p);
        run(&mut w, &mut p, EAT_SECONDS + 0.1);
        assert_eq!(w.bait, None, "Köder verbraucht");
        assert_eq!(state(&w, LEUCHTER), SymState::Returning);
        assert_eq!(w.scared, 0);
        run(&mut w, &mut p, 3.0);
        assert!(matches!(state(&w, LEUCHTER), SymState::Home { .. }));
    }

    // --- AC-12 ---------------------------------------------------------------

    fn reachable(w: &SporenwolkeWorld) -> Vec<bool> {
        let mut seen = vec![false; w.tiles.len()];
        let start = start_cell();
        let mut q = VecDeque::from([start]);
        seen[start.1 * w.width + start.0] = true;
        while let Some((c, r)) = q.pop_front() {
            for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nc, nr) = (c as i32 + dc, r as i32 + dr);
                if w.walkable(nc, nr) {
                    let i = nr as usize * w.width + nc as usize;
                    if !seen[i] {
                        seen[i] = true;
                        q.push_back((nc as usize, nr as usize));
                    }
                }
            }
        }
        seen
    }

    /// Gibt es ein erreichbares Köder-Feld ≤ 6 Felder vom Nest und ein
    /// erreichbares Feld ≥ 4 Felder von diesem Köder-Feld?
    fn lurable(w: &SporenwolkeWorld, species: usize) -> bool {
        let seen = reachable(w);
        let cells: Vec<(usize, usize)> = (0..seen.len())
            .filter(|i| seen[*i])
            .map(|i| (i % w.width, i / w.width))
            .collect();
        let nest = w.symbionts[species].nest;
        let nest = tile_center(nest.0, nest.1);
        cells.iter().any(|&b| {
            let b = tile_center(b.0, b.1);
            dist(b, nest) <= LURE_RANGE
                && cells
                    .iter()
                    .any(|&a| dist(tile_center(a.0, a.1), b) >= SHY_RANGE)
        })
    }

    #[test]
    fn ac12_nests_open_up_one_after_another() {
        let mut w = SporenwolkeWorld::new();
        assert!(lurable(&w, LEUCHTER), "Leuchter vom Start aus anlockbar");
        assert!(!lurable(&w, GRAEBER), "Gräber erst mit Licht");
        assert!(!lurable(&w, ECHO));
        w.symbionts[LEUCHTER].state = SymState::Bound;
        assert!(lurable(&w, GRAEBER));
        assert!(!lurable(&w, ECHO), "Echo erst ohne Geröll");
        w.symbionts[GRAEBER].state = SymState::Bound;
        assert!(lurable(&w, ECHO));
    }

    // --- AC-13 / AC-14 -------------------------------------------------------

    /// Welt, in der das Echo am Köder frisst und Amigo daneben steht.
    fn echo_ready(p: &mut PlayerData) -> SporenwolkeWorld {
        let mut w = SporenwolkeWorld::new();
        w.symbionts[LEUCHTER].state = SymState::Bound;
        w.symbionts[GRAEBER].state = SymState::Bound;
        bait_at(&mut w, p, ECHO, (28, 8), (28, 13));
        for _ in 0..ticks(10.0) {
            w.step(idle(), p);
            if matches!(state(&w, ECHO), SymState::Eating(_)) {
                place(&mut w, 27, 8);
                return w;
            }
        }
        panic!("Echo hat den Köder nicht erreicht");
    }

    #[test]
    fn ac13_binding_the_echo_completes_with_stars_by_scared_count() {
        for (scared, stars) in [(0, 3), (1, 2), (2, 2), (3, 1), (8, 1)] {
            let mut p = PlayerData::default();
            let mut w = echo_ready(&mut p);
            w.scared = scared;
            assert_eq!(
                w.step(action(), &mut p),
                WorldAction::Complete { stars },
                "{scared}x verscheucht"
            );
        }
        // Leuchter oder Gräber zu binden schließt nicht ab.
        let mut p = PlayerData::default();
        let mut w = eating_leuchter(&mut p);
        place(&mut w, NEST0_BAIT.0 + 1, NEST0_BAIT.1);
        assert_eq!(w.step(action(), &mut p), WorldAction::Continue);
    }

    #[test]
    fn ac14_spore_echo_only_on_first_completion() {
        let mut p = PlayerData::default();
        let mut w = echo_ready(&mut p);
        w.step(action(), &mut p);
        assert_eq!(p.inventory.count("spore_echo"), 1);

        p.worlds_completed.insert("sporenwolke".into());
        p.inventory.remove("spore_echo", 1);
        let mut w = echo_ready(&mut p);
        w.step(action(), &mut p);
        assert_eq!(p.inventory.count("spore_echo"), 0);
    }

    // --- AC-16 ---------------------------------------------------------------

    #[test]
    fn ac16_bessi_has_a_position() {
        assert!(SporenwolkeWorld::new()
            .companion_pos(&PlayerData::default())
            .is_some());
    }

    /// Keys, die nicht als String-Literal im Locale-Aufruf stehen und deshalb
    /// der Scanner in tests/consistency.rs nicht findet.
    #[test]
    fn ac16_indirect_locale_keys_exist_in_both_languages() {
        let de = include_str!("../../../../assets/locale/de.ron");
        let en = include_str!("../../../../assets/locale/en.ron");
        for k in BAIT_KEYS.iter().chain(BOUND_KEYS.iter()) {
            let needle = format!("\"{k}\":");
            assert!(de.contains(&needle), "{k} fehlt in de.ron");
            assert!(en.contains(&needle), "{k} fehlt in en.ron");
        }
    }

    // --- AC-19: geskripteter Durchlauf ---------------------------------------

    /// Läuft über begehbare Felder zum Ziel-Feld (Breitensuche, dann Feld für
    /// Feld mit echten Bewegungs-Eingaben). `stop` bricht vorzeitig ab.
    fn walk_to(
        w: &mut SporenwolkeWorld,
        p: &mut PlayerData,
        goal: (usize, usize),
        stop: impl Fn(&SporenwolkeWorld) -> bool,
    ) {
        let start = w.player_cell();
        let n = w.tiles.len();
        let mut prev = vec![usize::MAX; n];
        let idx = |c: usize, r: usize| r * w.width + c;
        let mut q = VecDeque::from([start]);
        prev[idx(start.0, start.1)] = idx(start.0, start.1);
        while let Some((c, r)) = q.pop_front() {
            for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nc, nr) = (c as i32 + dc, r as i32 + dr);
                if w.walkable(nc, nr) {
                    let i = idx(nc as usize, nr as usize);
                    if prev[i] == usize::MAX {
                        prev[i] = idx(c, r);
                        q.push_back((nc as usize, nr as usize));
                    }
                }
            }
        }
        assert_ne!(
            prev[idx(goal.0, goal.1)],
            usize::MAX,
            "{goal:?} unerreichbar"
        );
        let mut path = vec![idx(goal.0, goal.1)];
        while *path.last().unwrap() != idx(start.0, start.1) {
            path.push(prev[*path.last().unwrap()]);
        }
        path.reverse();
        let width = w.width;
        for i in path {
            let (tx, ty) = tile_center(i % width, i / width);
            for _ in 0..ticks(2.0) {
                if stop(w) {
                    return;
                }
                let (dx, dy) = (tx - w.px, ty - w.py);
                if dx.abs() < 1.0 && dy.abs() < 1.0 {
                    break;
                }
                let input = SporenInput {
                    dx: if dx.abs() >= 1.0 { dx.signum() } else { 0.0 },
                    dy: if dy.abs() >= 1.0 { dy.signum() } else { 0.0 },
                    ..idle()
                };
                assert_eq!(w.step(input, p), WorldAction::Continue);
            }
        }
    }

    #[test]
    fn ac19_scripted_playthrough_binds_all_three_with_three_stars() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        // (Sorte, Köder-Feld, Warteplatz)
        let plan = [
            (LEUCHTER, (4, 8), (4, 13)),
            (GRAEBER, (17, 8), (17, 13)),
            (ECHO, (28, 8), (28, 13)),
        ];
        let mut result = WorldAction::Continue;
        for (species, bait, wait) in plan {
            w.step(select(species), &mut p);
            walk_to(&mut w, &mut p, bait, |_| false);
            w.step(action(), &mut p);
            walk_to(&mut w, &mut p, wait, |_| false);
            let mut eating = false;
            for _ in 0..ticks(15.0) {
                w.step(idle(), &mut p);
                if matches!(state(&w, species), SymState::Eating(_)) {
                    eating = true;
                    break;
                }
            }
            assert!(eating, "Symbiont {species} frisst nicht");
            // Heranschleichen, bis er in Bindereichweite ist.
            walk_to(&mut w, &mut p, bait, |w| {
                dist(
                    (w.px, w.py),
                    (w.symbionts[species].x, w.symbionts[species].y),
                ) <= BIND_RANGE
            });
            result = w.step(action(), &mut p);
            assert_eq!(state(&w, species), SymState::Bound, "Symbiont {species}");
        }
        assert_eq!(w.scared, 0);
        assert_eq!(result, WorldAction::Complete { stars: 3 });
        assert_eq!(p.inventory.count("spore_echo"), 1);
    }

    // --- ADR-002 Schritt 3: 32-Pixel-Felder und Sprites (AC-21 bis AC-25) ---

    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const TEX0: u32 = 300;

    fn tex(name: &str) -> TextureId {
        let i = SPRITES
            .iter()
            .position(|s| s.0 == name)
            .unwrap_or(SPRITES.len());
        TextureId(TEX0 + i as u32)
    }

    /// Bilder des Kachelblatts, wie die Engine sie aus der `.aseprite`-Datei legt.
    const TILE_FRAMES: usize = 8;

    /// Welches Bild des Kachelblatts ein gezeichnetes Feld zeigt.
    fn frame_of(s: &SpriteInstance) -> Option<usize> {
        (s.texture_id == tex(TILESET)).then(|| (s.uv_x * TILE_FRAMES as f32).round() as usize)
    }

    fn tiles_of(list: &[SpriteInstance], frame: usize) -> usize {
        list.iter().filter(|s| frame_of(s) == Some(frame)).count()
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

    fn draw_list(w: &SporenwolkeWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn count(list: &[SpriteInstance], name: &str) -> usize {
        list.iter().filter(|s| s.texture_id == tex(name)).count()
    }

    /// Stellt Amigo auf ein Feld und die Kamera direkt dazu.
    fn stand(w: &mut SporenwolkeWorld, c: usize, r: usize) {
        place(w, c, r);
        w.camera_x = w.px;
        w.camera_y = w.py;
    }

    #[test]
    fn ac21_fields_are_32_pixels_and_speeds_keep_their_field_values() {
        assert_eq!(TILE, 32.0);
        assert_eq!(PLAYER_SPEED / TILE, 3.75);
        assert_eq!(APPROACH_SPEED / TILE, 2.5);
        assert_eq!(RETURN_SPEED / TILE, 5.0);
        assert_eq!(PLAYER_HALF / TILE, 5.0 / 16.0);
        assert_eq!(LURE_RANGE, 192.0);
    }

    #[test]
    fn ac22_camera_never_shows_anything_outside_the_map() {
        let mut p = PlayerData::default();
        for (c, r) in [(2, 16), (2, 1), (30, 1), (29, 16), (16, 8), (5, 5)] {
            let mut w = SporenwolkeWorld::new();
            place(&mut w, c, r);
            run(&mut w, &mut p, 3.0);
            let (ox, oy) = w.camera_origin();
            let (mw, mh) = (w.width as f32 * TILE, w.height as f32 * TILE);
            assert!(
                ox + crate::VIEW_LEFT >= 0.0 && ox + crate::VIEW_RIGHT <= mw,
                "({c},{r}) x"
            );
            assert!(
                oy + crate::VIEW_TOP >= 0.0 && oy + crate::VIEW_BOTTOM <= mh,
                "({c},{r}) y"
            );
            let (sx, sy) = (w.px - ox, w.py - oy);
            assert!((crate::VIEW_LEFT..=crate::VIEW_RIGHT).contains(&sx));
            assert!((crate::VIEW_TOP..=crate::VIEW_BOTTOM).contains(&sy));
        }
    }

    #[test]
    fn ac23_sprites_when_loaded_rectangles_otherwise() {
        let mut w = SporenwolkeWorld::new();
        // Von (16, 8) aus sind der dunkle Durchgang, das Geröll und Nest 2 im Bild.
        stand(&mut w, 16, 8);
        w.bait = Some((1, (15, 6)));
        w.symbionts[1].state = SymState::Approaching;
        (w.symbionts[1].x, w.symbionts[1].y) = tile_center(16, 5);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let floors: usize = (0..FRAME_THICKET).map(|f| tiles_of(&list, f)).sum();
        let caps: usize = PILZ.iter().map(|n| count(&list, n)).sum();
        assert!(floors > 100, "{floors} Bodenfelder");
        assert!(caps > 10, "{caps} Pilze");
        assert_eq!(tiles_of(&list, FRAME_THICKET), caps);
        assert_eq!(tiles_of(&list, FRAME_DARK), 2);
        assert_eq!(tiles_of(&list, FRAME_DARK_LIT), 0);
        assert_eq!(tiles_of(&list, FRAME_RUBBLE), 2);
        assert_eq!(count(&list, "sporenwolke/nest_1"), 1);
        assert_eq!(count(&list, "sporenwolke/koeder_1"), 1);
        assert_eq!(count(&list, "sporenwolke/symbiont_1"), 1);
        assert_eq!(count(&list, "amigo"), 1);

        // Leuchter und Gräber gebunden: Durchgang hell, Geröll weg.
        w.symbionts[LEUCHTER].state = SymState::Bound;
        w.symbionts[GRAEBER].state = SymState::Bound;
        let list = draw_list(&w, &ctx);
        assert_eq!(tiles_of(&list, FRAME_DARK), 0);
        assert_eq!(tiles_of(&list, FRAME_DARK_LIT), 2);
        assert_eq!(tiles_of(&list, FRAME_RUBBLE), 0);

        // Ohne geladene Sprites: alles aus Rechtecken.
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 200, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac24_animation_and_mirroring_follow_the_movement() {
        let mut w = SporenwolkeWorld::new();
        let mut p = PlayerData::default();
        stand(&mut w, 5, 5);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        w.step(SporenInput { dx: 1.0, ..idle() }, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        assert!(!w.facing_left);
        w.step(SporenInput { dx: -1.0, ..idle() }, &mut p);
        assert!(w.facing_left);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        assert!(w.facing_left, "die Blickrichtung bleibt");
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let amigo = list.iter().find(|s| s.texture_id == tex("amigo")).unwrap();
        assert!(amigo.flip_x);
    }

    #[test]
    fn ac25_figures_stand_on_their_field_and_lower_ones_cover_higher_ones() {
        let ctx = ctx_with_sprites();
        let index = |list: &[SpriteInstance], pred: &dyn Fn(&SpriteInstance) -> bool| {
            list.iter().position(pred).unwrap()
        };
        let is_cap = |s: &SpriteInstance| PILZ.iter().any(|n| s.texture_id == tex(n));
        // Pilze stehen auf (7, 7) und (7, 8). Amigo einmal darüber, einmal darunter.
        for (row, amigo_in_front) in [(6, false), (9, true)] {
            let mut w = SporenwolkeWorld::new();
            stand(&mut w, 7, row);
            let (ox, oy) = w.camera_origin();
            let list = draw_list(&w, &ctx);
            let a = index(&list, &|s| s.texture_id == tex("amigo"));
            let amigo = &list[a];
            assert_eq!((amigo.width, amigo.height), (64.0, 64.0));
            assert!((amigo.y + amigo.height - (w.py + PLAYER_HALF - oy)).abs() < 0.01);
            assert!((amigo.x + amigo.width / 2.0 - (w.px - ox)).abs() < 0.01);
            let near_row = if amigo_in_front { 8.0 } else { 7.0 };
            let cap = index(&list, &|s| {
                is_cap(s)
                    && (s.x - (7.0 * TILE - ox)).abs() < 0.01
                    && (s.y + s.height - ((near_row + 1.0) * TILE - oy)).abs() < 0.01
            });
            assert_eq!((list[cap].width, list[cap].height), (32.0, 48.0));
            assert_eq!(a > cap, amigo_in_front, "Reihe {row}");
        }
    }

    // --- ADR-003 (docs/specs/sporenwolke-level-daten.md) ---

    /// Die frühere Karte aus dem Rust-Code, als Vergleich für die Level-Datei.
    const FORMER_MAP: [&str; 18] = [
        "################################",
        "#..........#..........#........#",
        "#..........#..........#........#",
        "#...1......#.....2....#.....3..#",
        "#..........#..........#........#",
        "#..........#..........#........#",
        "#..........#..........#........#",
        "#......#...#..........#........#",
        "#......#...D..........R........#",
        "#..........D..........R........#",
        "#..........#..........#..#.....#",
        "#..........#..........#........#",
        "#..........#..##......#........#",
        "#..........#..........#........#",
        "#..........#..........#........#",
        "#..........#..........#........#",
        "#.S........#..........#........#",
        "################################",
    ];

    fn level() -> LoadedLevel {
        load_level_from_str(LEVEL_SOURCE).expect("eingebettetes Level")
    }

    /// Start-Feld laut Level-Datei.
    fn start_cell() -> (usize, usize) {
        let (x, y) = level().spawn_points(ENTITY_START)[0];
        ((x / TILE) as usize, (y / TILE) as usize)
    }

    /// Das Level mit einer Änderung am RON-Text, neu geladen.
    fn changed(from: &str, to: &str) -> Result<LoadedLevel, String> {
        assert!(LEVEL_SOURCE.contains(from), "{from} nicht in der Datei");
        load_level_from_str(&LEVEL_SOURCE.replacen(from, to, 1))
    }

    #[test]
    fn level_ac01_file_is_a_valid_engine_level_with_the_expected_parts() {
        let l = level();
        assert_eq!((l.width, l.height, l.tile_size), (32, 18, 32));
        for layer in [LAYER_FLOOR, "pilze", LAYER_BLOCKS] {
            assert!(l.find_layer(layer).is_some(), "Ebene {layer}");
        }
        assert_eq!(l.spawn_points(ENTITY_START).len(), 1);
        for nest in ENTITY_NESTS {
            assert_eq!(l.spawn_points(nest).len(), 1, "{nest}");
        }
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_map() {
        let w = SporenwolkeWorld::new();
        assert_eq!((w.width, w.height), (32, 18));
        assert_eq!(start_cell(), (2, 16));
        assert_eq!(w.player_cell(), (2, 16));
        let nests: Vec<(usize, usize)> = w.symbionts.iter().map(|s| s.nest).collect();
        assert_eq!(nests, [(4, 3), (17, 3), (28, 3)]);
        for (r, row) in FORMER_MAP.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                let want = match ch {
                    '#' => Tile::Wall,
                    'D' => Tile::Dark,
                    'R' => Tile::Rubble,
                    _ => Tile::Floor,
                };
                assert_eq!(w.tile(c as i32, r as i32), want, "Feld ({c}, {r})");
            }
        }
    }

    #[test]
    fn level_ac03_floor_frames_come_from_the_floor_layer() {
        let l = level();
        let mut w = SporenwolkeWorld::new();
        stand(&mut w, 16, 8);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let mut checked = 0;
        for s in &list {
            let Some(frame) = frame_of(s).filter(|f| *f < FRAME_THICKET) else {
                continue;
            };
            let c = ((s.x + ox) / TILE).round() as u32;
            let r = ((s.y + oy) / TILE).round() as u32;
            assert_eq!(
                frame + 1,
                l.tile_at_layer(LAYER_FLOOR, c, r) as usize,
                "Feld ({c}, {r})"
            );
            checked += 1;
        }
        assert!(checked > 100);
    }

    #[test]
    fn level_ac04_unusable_levels_are_rejected_with_a_reason() {
        let reason = |l: Result<LoadedLevel, String>| match l
            .and_then(|l| SporenwolkeWorld::from_level(&l))
        {
            Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
            Err(e) => e,
        };
        assert!(reason(changed("\"player_spawn\"", "\"niemand\"")).contains("player_spawn"));
        assert!(reason(changed("\"nest_graeber\"", "\"stein\"")).contains("nest_graeber"));
        assert!(reason(changed("\"nest_echo\"", "\"nest_leuchter\"")).contains("nest_"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        // Ohne das Kennzeichen an der Wand-Ebene gibt es keine feste Ebene mehr.
        assert!(reason(changed("solid: true", "solid: false")).contains("feste Ebene"));
    }

    #[test]
    fn level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("sporen-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("sporenwolke.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = SporenwolkeWorld::new();
        w.init(&mut ctx);
        assert_eq!(w.tile(11, 8), Tile::Dark);

        // Mit Datei (der dunkle Durchgang ist frei): die Datei gilt.
        assert_eq!(LEVEL_SOURCE.matches(" 6,").count(), 2, "zwei dunkle Felder");
        std::fs::write(&file, LEVEL_SOURCE.replace(" 6,", " 0,")).expect("Level schreiben");
        w.init(&mut ctx);
        assert_eq!(w.tile(11, 8), Tile::Floor);

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        w.reload_from_disk(&ctx);
        assert_eq!(w.tile(11, 8), Tile::Floor);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --- Feste Ebenen (Spec feste-ebenen) -------------------------------------

    /// Das Level mit geänderten Kennzeichen: `solid` nennt die festen Ebenen.
    fn level_with_solid(solid: &[&str]) -> LoadedLevel {
        let mut l = level();
        for layer in &mut l.layers {
            layer.solid = solid.contains(&layer.name.as_str());
        }
        l
    }

    #[test]
    fn feste_ebenen_ac03_ac04_the_flag_decides_not_the_layer_name() {
        let wall = |l: &LoadedLevel, (c, r): (i32, i32)| {
            let w = SporenwolkeWorld::from_level(l).expect("gültiges Level");
            w.tile(c, r) == Tile::Wall
        };
        let (a, b) = ((0, 0), (2, 16));
        // Ausgeliefert: A ist fest, B frei.
        let l = level();
        assert!(wall(&l, a) && !wall(&l, b));
        // AC-03: Eine andere Ebene wird fest, ihr Feld B blockiert.
        let l = level_with_solid(&["pilze", "boden"]);
        assert!(wall(&l, a) && wall(&l, b));
        // AC-04: Die frühere Wand-Ebene ist nicht mehr fest. Wo nur sie eine
        // Kachel hat, blockiert nichts.
        let mut l = level_with_solid(&["boden"]);
        let i = (a.1 * l.width as i32 + a.0) as usize;
        for layer in l.layers.iter_mut().filter(|x| x.name == "boden") {
            layer.tiles[i] = 0;
        }
        assert!(!wall(&l, a) && wall(&l, b));
    }

    #[test]
    fn feste_ebenen_ac05_a_level_without_a_solid_layer_is_rejected() {
        match SporenwolkeWorld::from_level(&level_with_solid(&[])) {
            Ok(_) => panic!("Level ohne feste Ebene hätte abgelehnt werden müssen"),
            Err(reason) => assert!(reason.contains("feste Ebene"), "{reason}"),
        }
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
        let plain = SporenwolkeWorld::from_level(&level()).expect("gültiges Level");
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
            ((x + ox) / TILE).round() as usize,
            ((y + oy) / TILE).round() as usize,
        );
        let at = |list: &[SpriteInstance]| -> Vec<usize> {
            (0..list.len())
                .filter(|&i| frame_of(&list[i]).is_some() && (list[i].x, list[i].y) == (x, y))
                .collect()
        };

        let w =
            SporenwolkeWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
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
        assert_eq!((list[fence].width, list[fence].height), (TILE, TILE));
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
            SporenwolkeWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }
}
