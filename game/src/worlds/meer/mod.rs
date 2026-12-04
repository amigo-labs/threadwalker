// Welt 5: Das Meer das Erinnert (Stealth + Rätsel)
//
// Kern-Mechanik: Amigo schleicht durch eine überflutete Kanalstadt an den
// Vergesslichen vorbei (feste Patrouillen mit Sichtkegel). Entdeckung setzt
// an die zuletzt berührte Laterne zurück.
//
// Arm-Mechanik (Faden-Blick): Am Wasser hält Amigo den Arm hinein und sieht,
// was früher war – verborgene Stege tauchen auf und bleiben begehbar. Jede
// Sekunde des Schauens kostet Erinnerung; bei 0 vergisst Amigo und steht
// wieder an der Laterne (kein Game Over, Scope-Plan §6).
//
// Cross-World: verriegelt durch den Schattenschlüssel aus dem Kabinett.
// Belohnung: Tiefenkoralle (schaltet den Amboss frei).
//
// Spec: docs/specs/meer.md

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

/// Feldgröße in Pixeln (ADR-002).
const TILE: f32 = 32.0;

/// 3,75 Felder pro Sekunde.
const PLAYER_SPEED: f32 = 120.0;
const PLAYER_HALF: f32 = 10.0;
/// Höhe und Breite der Figuren-Sprites.
const FIGURE: f32 = 64.0;

/// Volle Erinnerung (AC-01, AC-06).
pub const MEMORY_MAX: f32 = 100.0;
/// Erinnerungsverlust pro Sekunde Faden-Blick (AC-08).
pub const MEMORY_DRAIN: f32 = 25.0;
/// Radius des Faden-Blicks in Feldern, Mittelpunktabstand (AC-08).
pub const LOOK_RADIUS_TILES: f32 = 3.0;

/// 1,875 Felder pro Sekunde.
const GUARD_SPEED: f32 = 60.0;
/// Sichtweite einer Wache: 5 Felder (AC-04).
pub const SIGHT_RANGE: f32 = 5.0 * TILE;
/// Halber Öffnungswinkel des Sichtkegels in Grad (AC-04).
pub const SIGHT_HALF_ANGLE_DEG: f32 = 35.0;
/// Unter diesem Abstand sieht eine Wache Amigo unabhängig vom Winkel.
const SIGHT_TOUCH: f32 = TILE / 2.0;
/// Sekunden ununterbrochener Sicht bis zur Entdeckung (AC-05).
pub const DETECT_SECONDS: f32 = 0.5;

/// Anzeigedauer der Rücksetz-Meldung.
const NOTICE_TIME: f32 = 2.0;

/// Sprites des Meeres mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 6] = [
    ("amigo", 64, 64),
    ("meer/wache", 64, 64),
    (TILESET, 320, 32),
    ("meer/steg_schatten", 32, 7),
    ("meer/laterne_aus", 32, 48),
    ("meer/laterne_an", 32, 48),
];
const SPRITE_KORALLE: &str = "meer/koralle";
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";
/// Die Wachen schlurfen ständig ihre Route entlang.
const ANIM_WACHE: &str = "meer/wache/lauf";

/// Name der Level-Datei unter `assets/levels/` (ADR-003).
pub const LEVEL_NAME: &str = "meer";
/// Die Level-Datei, eingebettet für Tests und als Rückfall ohne Platte.
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/meer.amigo");
const LAYER_WATER: &str = "wasser";
const LAYER_PLANKS: &str = "stege";
const LAYER_HIDDEN: &str = "verborgen";
const ENTITY_START: &str = "player_spawn";
const ENTITY_LANTERN: &str = "laterne";
const ENTITY_CORAL: &str = "koralle";
/// Jeder Pfad, dessen Name so beginnt, ist die Route einer Wache.
const PATH_GUARD: &str = "wache";

/// Kachelblatt für Spiel und Editor: ein Bild je Feld, Kachel-Nummer im
/// Level = Bild + 1.
const TILESET: &str = "meer/tiles";
/// Bilder 0–3: Wasser, 4–7: Steg.
const FRAME_PLANK: usize = 4;
const FRAME_GHOST: usize = 8;
const FRAME_ROOF: usize = 9;
const VARIANTS: u16 = 4;

/// Bild einer Kachel innerhalb ihrer Vierergruppe; Unbekanntes wird das erste.
fn variant(id: u16, first: u16) -> usize {
    if (first..first + VARIANTS).contains(&id) {
        (id - first) as usize
    } else {
        0
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Wall,
    Water,
    Walk,
    Hidden,
    Lantern,
    Coral,
}

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar).
#[derive(Debug, Clone, Copy, Default)]
struct MeerInput {
    dx: f32,
    dy: f32,
    look: bool,
}

#[derive(Debug, Clone)]
struct Guard {
    route: Vec<(f32, f32)>,
    x: f32,
    y: f32,
    /// Index des Wegpunkts, auf den die Wache gerade zuläuft.
    target: usize,
    face_x: f32,
    face_y: f32,
    /// Sekunden ununterbrochener Sicht (sinkt außerhalb mit gleicher Rate).
    alarm: f32,
}

impl Guard {
    /// Route in Weltpixeln, mindestens ein Punkt.
    fn new(route: &[(f32, f32)]) -> Self {
        let route = route.to_vec();
        let mut g = Self {
            x: route[0].0,
            y: route[0].1,
            route,
            target: 0,
            face_x: 1.0,
            face_y: 0.0,
            alarm: 0.0,
        };
        g.reset();
        g
    }

    /// Zurück an den Routenanfang (AC-06).
    fn reset(&mut self) {
        self.x = self.route[0].0;
        self.y = self.route[0].1;
        self.target = 1 % self.route.len();
        self.alarm = 0.0;
        self.update_facing();
    }

    fn update_facing(&mut self) {
        let (tx, ty) = self.route[self.target];
        let (dx, dy) = (tx - self.x, ty - self.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d > 0.001 {
            self.face_x = dx / d;
            self.face_y = dy / d;
        }
    }

    /// Läuft `GUARD_SPEED * dt` Pixel die Route entlang. Restweg über einen
    /// Wegpunkt hinaus wird zum nächsten mitgenommen – kein Halt (AC-03).
    fn advance(&mut self, dt: f32) {
        let mut budget = GUARD_SPEED * dt;
        // Begrenzt: eine Route aus identischen Punkten hat Länge 0.
        for _ in 0..=self.route.len() {
            let (tx, ty) = self.route[self.target];
            let (dx, dy) = (tx - self.x, ty - self.y);
            let d = (dx * dx + dy * dy).sqrt();
            if d > budget {
                self.x += dx / d * budget;
                self.y += dy / d * budget;
                self.update_facing();
                return;
            }
            self.x = tx;
            self.y = ty;
            budget -= d;
            self.target = (self.target + 1) % self.route.len();
            self.update_facing();
            if budget <= 0.0 {
                return;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Caught,
    Forgot,
}

pub struct MeerWorld {
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    /// Pro Feld: Bild des Wassers im Kachelblatt (Ebene `wasser`).
    water: Vec<usize>,
    /// Pro Feld: Bild des Stegs im Kachelblatt (Ebene `stege`).
    planks: Vec<usize>,
    /// Pro Feld: verborgener Steg ist aufgedeckt.
    revealed: Vec<bool>,
    guards: Vec<Guard>,

    start: (usize, usize),
    coral: (usize, usize),
    /// Zuletzt berührte Laterne (Checkpoint).
    checkpoint: Option<(usize, usize)>,

    px: f32,
    py: f32,
    camera_x: f32,
    camera_y: f32,

    memory: f32,
    resets: u32,
    looking: bool,
    /// Amigos Animation (Tags aus `amigo.aseprite`).
    anim: AnimPlayer,
    /// Amigo schaut nach links (Sprite gespiegelt).
    facing_left: bool,
    /// Gemeinsame Lauf-Animation aller Wachen.
    guard_anim: AnimPlayer,
    /// Die Blick-Taste wurde seit dem Betreten bzw. dem letzten Rücksetzer
    /// einmal losgelassen. Sonst würde eine aus dem Loom (Space betritt die
    /// Welt) oder über einen Rücksetzer hinweg gehaltene Taste sofort wieder
    /// Erinnerung kosten.
    look_armed: bool,
    notice: Option<(Notice, f32)>,
}

impl Default for MeerWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Was nach der Fußlinie sortiert über dem Boden gezeichnet wird.
enum Object {
    Lantern { x: f32, y: f32, lit: bool },
    Coral { x: f32, y: f32 },
    Guard(usize),
    Amigo,
}

/// Mittelpunkt eines Feldes in Weltpixeln.
fn tile_center(c: usize, r: usize) -> (f32, f32) {
    (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0)
}

impl MeerWorld {
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht ein leerer Steg statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Meer: eingebettetes Level unbrauchbar ({e}), leerer Steg");
                Self::empty_pier()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbares Meer bauen lässt, und nennt den Grund.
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
        let cells = width * height;
        let layer = |name: &str| {
            level
                .find_layer(name)
                .filter(|l| l.tiles.len() == cells)
                .map(|l| l.tiles.as_slice())
        };
        let Some(plank_ids) = layer(LAYER_PLANKS) else {
            return Err(format!(
                "Ebene `{LAYER_PLANKS}` fehlt oder hat die falsche Größe"
            ));
        };
        let (water_ids, hidden) = (layer(LAYER_WATER), layer(LAYER_HIDDEN));
        // Häuser sind, was das Level als fest kennzeichnet (Spec feste-ebenen).
        let houses = level.solid_grid();
        let at = |ids: Option<&[u16]>, i: usize| ids.map_or(0, |l| l[i]);

        let cell = |(x, y): (f32, f32)| {
            (
                ((x / TILE).floor().max(0.0) as usize).min(width - 1),
                ((y / TILE).floor().max(0.0) as usize).min(height - 1),
            )
        };
        let cell_of_one = |kind: &str| -> Result<(usize, usize), String> {
            match level.spawn_points(kind).as_slice() {
                [point] => Ok(cell(*point)),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let start = cell_of_one(ENTITY_START)?;
        let coral = cell_of_one(ENTITY_CORAL)?;
        let lanterns: Vec<(usize, usize)> = level
            .spawn_points(ENTITY_LANTERN)
            .into_iter()
            .map(cell)
            .collect();

        let tiles = (0..cells)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                let border = c == 0 || r == 0 || c == width - 1 || r == height - 1;
                if border || houses[i] {
                    Tile::Wall
                } else if (c, r) == coral {
                    Tile::Coral
                } else if lanterns.contains(&(c, r)) {
                    Tile::Lantern
                } else if at(hidden, i) != 0 {
                    Tile::Hidden
                } else if plank_ids[i] != 0 {
                    Tile::Walk
                } else {
                    Tile::Water
                }
            })
            .collect();
        let water = (0..cells).map(|i| variant(at(water_ids, i), 1)).collect();
        let planks = plank_ids
            .iter()
            .map(|&id| FRAME_PLANK + variant(id, FRAME_PLANK as u16 + 1))
            .collect();

        let mut paths: Vec<_> = level
            .paths
            .iter()
            .filter(|p| p.name.starts_with(PATH_GUARD))
            .collect();
        paths.sort_by(|a, b| a.name.cmp(&b.name));
        let mut guards = Vec::with_capacity(paths.len());
        for path in paths {
            if path.points.len() < 2 {
                return Err(format!(
                    "Pfad `{}` braucht mindestens zwei Punkte",
                    path.name
                ));
            }
            guards.push(Guard::new(&path.points));
        }
        let mut world = Self::assemble((width, height), tiles, water, planks, guards, start, coral);
        world.extra = extra_layers(level, &["wasser", "stege", "verborgen", "haeuser"]);
        Ok(world)
    }

    /// Ein kurzer Steg im Wasser ohne Wachen: nur der Rückfall von `new`.
    fn empty_pier() -> Self {
        let (width, height) = (8usize, 5usize);
        let cells = width * height;
        let tiles = (0..cells)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                if c == 0 || r == 0 || c == width - 1 || r == height - 1 {
                    Tile::Wall
                } else if r == 2 {
                    Tile::Walk
                } else {
                    Tile::Water
                }
            })
            .collect();
        Self::assemble(
            (width, height),
            tiles,
            vec![0; cells],
            vec![FRAME_PLANK; cells],
            Vec::new(),
            (1, 2),
            (6, 2),
        )
    }

    fn assemble(
        (width, height): (usize, usize),
        tiles: Vec<Tile>,
        water: Vec<usize>,
        planks: Vec<usize>,
        guards: Vec<Guard>,
        start: (usize, usize),
        coral: (usize, usize),
    ) -> Self {
        let (px, py) = tile_center(start.0, start.1);
        Self {
            extra: Vec::new(),
            width,
            height,
            revealed: vec![false; tiles.len()],
            tiles,
            water,
            planks,
            guards,
            start,
            coral,
            checkpoint: None,
            px,
            py,
            camera_x: px,
            camera_y: py,
            memory: MEMORY_MAX,
            resets: 0,
            looking: false,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
            guard_anim: AnimPlayer::new(ANIM_WACHE),
            look_armed: false,
            notice: None,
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
            Err(e) => eprintln!("Meer: Level nicht übernommen ({e})"),
        }
    }

    fn tile(&self, c: i32, r: i32) -> Tile {
        if c < 0 || r < 0 || c >= self.width as i32 || r >= self.height as i32 {
            return Tile::Wall;
        }
        self.tiles[r as usize * self.width + c as usize]
    }

    /// Feld, in dem der Punkt liegt.
    fn cell_of(x: f32, y: f32) -> (i32, i32) {
        ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
    }

    /// Amigos Feld (sein Mittelpunkt).
    fn player_cell(&self) -> (usize, usize) {
        let (c, r) = Self::cell_of(self.px, self.py);
        (c.max(0) as usize, r.max(0) as usize)
    }

    /// Begehbar: Stege, Laternen, Koralle, aufgedeckte verborgene Stege.
    fn walkable(&self, c: i32, r: i32) -> bool {
        match self.tile(c, r) {
            Tile::Walk | Tile::Lantern | Tile::Coral => true,
            Tile::Hidden => self.revealed[r as usize * self.width + c as usize],
            Tile::Wall | Tile::Water => false,
        }
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        // Kachel-Kollision der Engine: erst x, dann y.
        let half = (PLAYER_HALF, PLAYER_HALF);
        let moved = move_box((x, y), (dx, dy), half, TILE as u32, |c, r| {
            !self.walkable(c, r)
        });
        (moved.x, moved.y)
    }

    /// Grenzt Amigos Feld orthogonal an Wasser oder einen verborgenen Steg?
    fn water_adjacent(&self) -> bool {
        let (c, r) = self.player_cell();
        let (c, r) = (c as i32, r as i32);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dc, dr)| matches!(self.tile(c + dc, r + dr), Tile::Water | Tile::Hidden))
    }

    /// Sieht die Wache Amigo (AC-04)?
    fn guard_sees(&self, g: &Guard) -> bool {
        let (dx, dy) = (self.px - g.x, self.py - g.y);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < SIGHT_TOUCH {
            return true;
        }
        if dist > SIGHT_RANGE {
            return false;
        }
        let cos = (dx * g.face_x + dy * g.face_y) / dist;
        if cos < SIGHT_HALF_ANGLE_DEG.to_radians().cos() {
            return false;
        }
        // Sichtlinie in Viertel-Feld-Schritten: nur Wände (Häuser) verdecken.
        let steps = (dist / (TILE / 4.0)).ceil() as i32;
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            let (c, r) = Self::cell_of(g.x + dx * t, g.y + dy * t);
            self.tile(c, r) != Tile::Wall
        })
    }

    /// Faden-Blick: deckt verborgene Stege im Radius um Amigos Feld auf.
    fn reveal_around(&mut self) {
        let (pc, pr) = self.player_cell();
        let rad = LOOK_RADIUS_TILES.ceil() as i32;
        for dr in -rad..=rad {
            for dc in -rad..=rad {
                let (c, r) = (pc as i32 + dc, pr as i32 + dr);
                if ((dc * dc + dr * dr) as f32).sqrt() > LOOK_RADIUS_TILES {
                    continue;
                }
                if self.tile(c, r) == Tile::Hidden {
                    self.revealed[r as usize * self.width + c as usize] = true;
                }
            }
        }
    }

    fn respawn_point(&self) -> (usize, usize) {
        self.checkpoint.unwrap_or(self.start)
    }

    /// Rücksetzer (AC-06): an die Laterne bzw. den Start, Erinnerung voll,
    /// Wachen an den Routenanfang. Aufgedecktes und HP bleiben.
    fn reset_to_checkpoint(&mut self, why: Notice) {
        let (c, r) = self.respawn_point();
        let (x, y) = tile_center(c, r);
        self.px = x;
        self.py = y;
        self.memory = MEMORY_MAX;
        self.resets += 1;
        for g in &mut self.guards {
            g.reset();
        }
        self.looking = false;
        self.look_armed = false;
        self.notice = Some((why, NOTICE_TIME));
    }

    /// Ein Simulationsschritt ohne Tastatur. Reihenfolge laut Spec:
    /// Blick/Bewegung → Laterne → Koralle → höchstens ein Rücksetzer.
    fn step(&mut self, input: MeerInput, player: &mut PlayerData) -> WorldAction {
        let dt = crate::TICK_DT;
        if let Some((_, t)) = &mut self.notice {
            *t -= dt;
            if *t <= 0.0 {
                self.notice = None;
            }
        }

        // --- Faden-Blick hat Vorrang vor Bewegung (AC-08, AC-09) ---
        if !input.look {
            self.look_armed = true;
        }
        self.looking = input.look && self.look_armed && self.water_adjacent();
        let len = (input.dx * input.dx + input.dy * input.dy).sqrt();
        // Blickrichtung und Animation (AC-22).
        if input.dx != 0.0 && !self.looking {
            self.facing_left = input.dx < 0.0;
        }
        let want = if len > 0.0 && !self.looking {
            ANIM_LAUF
        } else {
            ANIM_STAND
        };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
        if self.looking {
            self.memory = (self.memory - MEMORY_DRAIN * dt).max(0.0);
            self.reveal_around();
        } else if len > 0.0 {
            let (nx, ny) = self.try_move(
                self.px,
                self.py,
                input.dx / len * PLAYER_SPEED * dt,
                input.dy / len * PLAYER_SPEED * dt,
            );
            self.px = nx;
            self.py = ny;
        }

        // --- Laterne (AC-07) ---
        let cell = self.player_cell();
        if self.tile(cell.0 as i32, cell.1 as i32) == Tile::Lantern {
            self.checkpoint = Some(cell);
        }

        // --- Koralle: Abschluss gewinnt (AC-12, AC-13) ---
        if cell == self.coral {
            if !player.worlds_completed.contains("meer") {
                player.inventory.add("deep_coral", 1);
            }
            return WorldAction::Complete {
                stars: self.stars(),
            };
        }

        // --- Wachen und Entdeckung (AC-03..AC-05) ---
        for i in 0..self.guards.len() {
            self.guards[i].advance(dt);
            let sees = self.guard_sees(&self.guards[i]);
            let g = &mut self.guards[i];
            g.alarm = if sees {
                g.alarm + dt
            } else {
                (g.alarm - dt).max(0.0)
            };
        }
        // Halber Tick Toleranz gegen Rundungsfehler beim Aufsummieren.
        let caught = self
            .guards
            .iter()
            .any(|g| g.alarm >= DETECT_SECONDS - dt * 0.5);

        // --- Höchstens ein Rücksetzer pro Tick (AC-10, AC-11) ---
        if caught {
            self.reset_to_checkpoint(Notice::Caught);
        } else if self.memory <= 0.0 {
            self.reset_to_checkpoint(Notice::Forgot);
        }

        // Kamera folgt, auf die Karte begrenzt.
        let lerp = 6.0 * dt;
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
        // Der Bildrand bleibt in der Karte (AC-20). Der Kamerapunkt wird an
        // der Bildmitte gezeichnet, also bei (DESIGN_CX, DESIGN_CY).
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }

    /// Sterne nach Rücksetzern: 0 → 3, 1–2 → 2, mehr → 1 (wie Kabinett).
    fn stars(&self) -> u8 {
        match self.resets {
            0 => 3,
            1 | 2 => 2,
            _ => 1,
        }
    }
}

impl World for MeerWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[ENTITY_START, ENTITY_LANTERN, ENTITY_CORAL]);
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
        player.worlds_visited.insert("meer".into());
        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let mut input = MeerInput::default();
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
        input.look = ctx.input.held(KeyCode::Space) || ctx.input.held(KeyCode::KeyE);
        let action = self.step(input, player);
        self.anim.advance(ctx.assets.animations());
        self.guard_anim.advance(ctx.assets.animations());
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();
        ctx.draw_rect(crate::view_rect(), Color::new(0.02, 0.04, 0.08, 1.0));

        let visible = |x: f32, y: f32| {
            (crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x)
                && (crate::VIEW_TOP - TILE..=crate::VIEW_BOTTOM).contains(&y)
        };
        let (w, h) = (self.width as i32, self.height as i32);
        // Der äußere Ring der Karte ist offenes Wasser, kein Haus.
        let border = |c: i32, r: i32| c <= 0 || r <= 0 || c >= w - 1 || r >= h - 1;
        let is_roof = |c: i32, r: i32| self.tile(c, r) == Tile::Wall && !border(c, r);

        // Figuren und Gegenstände, nach ihrer Fußlinie sortiert (AC-23).
        let mut objects: Vec<(f32, Object)> = Vec::new();

        // --- Boden ---
        for r in 0..h {
            for c in 0..w {
                let x = c as f32 * TILE - cam_x;
                let y = r as f32 * TILE - cam_y;
                if !visible(x, y) {
                    continue;
                }
                let i = r as usize * self.width + c as usize;
                let rect = Rect::new(x, y, TILE, TILE);
                let water = |ctx: &mut DrawContext| {
                    tile_or(ctx, self.water[i], x, y, |ctx| {
                        ctx.draw_rect(rect, Color::new(0.04, 0.10, 0.22, 1.0));
                    });
                    if self.looking {
                        // Beim Faden-Blick zeigt das Wasser die Vergangenheit.
                        // Farben aus `Color::new` erscheinen heller als gesetzt (linear →
                        // sRGB), darum ein dunkler Ton mit wenig Deckkraft.
                        ctx.draw_rect(rect, Color::new(0.10, 0.25, 0.40, 0.14));
                    }
                };
                let plank = |ctx: &mut DrawContext| {
                    tile_or(ctx, self.planks[i], x, y, |ctx| {
                        ctx.draw_rect(rect, Color::new(0.36, 0.27, 0.18, 1.0));
                    });
                };
                match self.tiles[i] {
                    Tile::Wall if !border(c, r) => {
                        tile_or(ctx, FRAME_ROOF, x, y, |ctx| {
                            ctx.draw_rect(rect, Color::new(0.14, 0.13, 0.17, 1.0));
                        });
                    }
                    Tile::Wall | Tile::Water => water(ctx),
                    Tile::Hidden if self.revealed[i] => {
                        tile_or(ctx, FRAME_GHOST, x, y, |ctx| {
                            ctx.draw_rect(rect, Color::new(0.25, 0.55, 0.60, 1.0));
                        });
                    }
                    Tile::Hidden => {
                        water(ctx);
                        if self.looking {
                            // Ein verdeckter Steg schimmert als Umriss durch.
                            for dy in [7.0, 15.0, 23.0] {
                                ctx.draw_rect(
                                    Rect::new(x + 2.0, y + dy, TILE - 4.0, 1.0),
                                    Color::new(0.35, 0.60, 0.65, 0.5),
                                );
                            }
                        }
                    }
                    Tile::Walk => plank(ctx),
                    Tile::Lantern => {
                        plank(ctx);
                        let lit = self.checkpoint == Some((c as usize, r as usize));
                        objects.push((y + TILE, Object::Lantern { x, y, lit }));
                    }
                    Tile::Coral => {
                        plank(ctx);
                        objects.push((y + TILE, Object::Coral { x, y }));
                    }
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE, TILESET, (cam_x, cam_y));

        // --- Kanten: Steg-Schatten auf dem Wasser, dunkle Dachkanten ---
        for r in 0..h {
            for c in 0..w {
                let x = c as f32 * TILE - cam_x;
                let y = r as f32 * TILE - cam_y;
                if !visible(x, y) {
                    continue;
                }
                let line = Color::new(0.05, 0.06, 0.10, 1.0);
                if is_roof(c, r) {
                    if !is_roof(c, r - 1) {
                        ctx.draw_rect(Rect::new(x, y, TILE, 2.0), line);
                    }
                    if !is_roof(c, r + 1) {
                        ctx.draw_rect(Rect::new(x, y + TILE - 2.0, TILE, 2.0), line);
                    }
                    if !is_roof(c - 1, r) {
                        ctx.draw_rect(Rect::new(x, y, 2.0, TILE), line);
                    }
                    if !is_roof(c + 1, r) {
                        ctx.draw_rect(Rect::new(x + TILE - 2.0, y, 2.0, TILE), line);
                    }
                } else if !self.walkable(c, r) && (self.walkable(c, r - 1) || is_roof(c, r - 1)) {
                    sprite_or(ctx, "meer/steg_schatten", x, y, false, |ctx| {
                        ctx.draw_rect(Rect::new(x, y, TILE, 3.0), line);
                    });
                }
            }
        }

        // --- Sichtkegel der Wachen (auf dem Boden, unter den Figuren) ---
        let half = SIGHT_HALF_ANGLE_DEG.to_radians();
        for g in &self.guards {
            let base = g.face_y.atan2(g.face_x);
            let alarm = (g.alarm / DETECT_SECONDS).clamp(0.0, 1.0);
            let cone = Color::new(
                0.9 + 0.1 * alarm,
                0.8 - 0.6 * alarm,
                0.5 - 0.4 * alarm,
                0.28,
            );
            for k in -4..=4 {
                let a = base + half * k as f32 / 4.0;
                for step in 1..=10 {
                    let d = step as f32 * TILE / 2.0;
                    let (wx, wy) = (g.x + a.cos() * d, g.y + a.sin() * d);
                    let (c, r) = Self::cell_of(wx, wy);
                    if self.tile(c, r) == Tile::Wall {
                        break;
                    }
                    ctx.draw_rect(
                        Rect::new(wx - cam_x - 2.0, wy - cam_y - 2.0, 4.0, 4.0),
                        cone,
                    );
                }
            }
        }

        for (i, g) in self.guards.iter().enumerate() {
            objects.push((g.y - cam_y + PLAYER_HALF, Object::Guard(i)));
        }
        objects.push((self.py - cam_y + PLAYER_HALF, Object::Amigo));
        objects.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (feet, object) in objects {
            match object {
                Object::Lantern { x, y, lit } => {
                    let name = if lit {
                        "meer/laterne_an"
                    } else {
                        "meer/laterne_aus"
                    };
                    sprite_or(ctx, name, x, y + TILE - 48.0, false, |ctx| {
                        let glow = if lit { 0.95 } else { 0.55 };
                        ctx.draw_rect(
                            Rect::new(x + 12.0, y + 6.0, 8.0, 14.0),
                            Color::new(glow, glow * 0.85, 0.35, 1.0),
                        );
                        ctx.draw_rect(
                            Rect::new(x + 15.0, y + 20.0, 2.0, 10.0),
                            Color::new(0.1, 0.1, 0.12, 1.0),
                        );
                    });
                }
                Object::Coral { x, y } => {
                    sprite_or(ctx, SPRITE_KORALLE, x, y, false, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x + 8.0, y + 8.0, 16.0, 16.0),
                            Color::new(0.95, 0.45, 0.6, 1.0),
                        );
                    });
                }
                Object::Guard(i) => {
                    let g = &self.guards[i];
                    let (x, y) = (g.x - cam_x, feet);
                    let pos = RenderVec2::new(x - FIGURE / 2.0, y - FIGURE);
                    let flip = g.face_x < 0.0;
                    // Animiert, sonst das erste Bild, sonst ein Rechteck.
                    let before = ctx.sprites.len();
                    ctx.draw_animated_ex("meer/wache", &self.guard_anim, pos, |s| s.flip_x = flip);
                    if ctx.sprites.len() == before {
                        ctx.draw_frame_ex("meer/wache", 0, pos, |s| s.flip_x = flip);
                    }
                    if ctx.sprites.len() == before {
                        ctx.draw_rect(
                            Rect::new(x - 10.0, y - 24.0, 20.0, 24.0),
                            Color::new(0.65, 0.68, 0.75, 0.85),
                        );
                        ctx.draw_rect(
                            Rect::new(x - 6.0 + g.face_x * 4.0, y - 18.0, 12.0, 3.0),
                            Color::new(0.3, 0.35, 0.45, 1.0),
                        );
                    }
                }
                Object::Amigo => {
                    let (x, y) = (self.px - cam_x, feet);
                    let pos = RenderVec2::new(x - FIGURE / 2.0, y - FIGURE);
                    let flip = self.facing_left;
                    // Animiert, sonst das erste Bild, sonst ein Rechteck.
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
                    }
                    if self.looking {
                        // Der Kupferarm taucht ins Wasser.
                        let side = if flip { -14.0 } else { 10.0 };
                        ctx.draw_rect(
                            Rect::new(x + side, y - 26.0, 4.0, 22.0),
                            Color::new(0.55, 0.20, 0.07, 1.0),
                        );
                    }
                }
            }
        }

        // --- HUD ---
        // Die Karte füllt jetzt das ganze Bild: dunkle Streifen halten die
        // Schrift oben und unten lesbar.
        let strip = Color::new(0.02, 0.03, 0.06, 0.6);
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
        draw_hud(ctx, player, "Meer", &Genre::Stealth, locale);
        let frac = (self.memory / MEMORY_MAX).clamp(0.0, 1.0);
        ctx.draw_text(
            &locale.get("meer_memory"),
            150.0,
            crate::HUD_ROW1,
            Color::new(0.6, 0.75, 0.95, 0.9),
        );
        ctx.draw_rect(
            Rect::new(150.0, crate::HUD_ROW2, 100.0, 5.0),
            Color::new(0.08, 0.10, 0.2, 0.9),
        );
        ctx.draw_rect(
            Rect::new(150.0, crate::HUD_ROW2, 100.0 * frac, 5.0),
            Color::new(0.45, 0.65, 1.0, 1.0),
        );
        ctx.draw_text(
            &locale.get_fmt("meer_resets", &[("count", &self.resets.to_string())]),
            260.0,
            crate::HUD_ROW1,
            Color::new(0.6, 0.6, 0.7, 0.8),
        );
        if let Some((n, _)) = self.notice {
            let text = match n {
                Notice::Caught => locale.get("meer_caught"),
                Notice::Forgot => locale.get("meer_forgot"),
            };
            ctx.draw_text(&text, 130.0, 120.0, Color::new(0.85, 0.85, 1.0, 1.0));
        }
        ctx.draw_text(
            &locale.get("meer_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.45, 0.45, 0.5, 0.7),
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

    // Die frühere Karte, nur noch als Vergleich für die Level-Datei.
    // Legende der früheren Karte
    const C_WALL: char = '#';
    const C_WATER: char = '~';
    const C_WALK: char = '=';
    const C_HIDDEN: char = 'h';
    const C_LANTERN: char = 'L';
    const C_START: char = 'S';
    const C_CORAL: char = 'C';

    /// Die frühere Kanalstadt. Unten links der Start, über die Brücke in den Platz mit
    /// den Patrouillen, oben rechts die zweite Laterne, links über verborgene
    /// Stege die Tiefenkoralle.
    const MAP: [&str; 18] = [
        "################################",
        "#~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~C~~~~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~=hhhhhhh==============L===~~~#",
        "#~~~~~~~~~~~~~~~~~~~~~~~~~~=~~~#",
        "#~~~~~~~~~~~~~~~~~~~~~~~~~~=~~~#",
        "#~~~~========================~~#",
        "#~~~~========================~~#",
        "#~~~~=##==###==##===###==##==~~#",
        "#~~~~=##==###==##===###==##==~~#",
        "#~~~~========================~~#",
        "#~~~~========================~~#",
        "#~~~~=~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~~~~=~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~~~~=~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~S==L~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "#~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~#",
        "################################",
    ];

    /// Patrouillen in Feld-Koordinaten (geschlossene Routen, AC-03).
    const GUARD_ROUTES: [&[(usize, usize)]; 3] = [
        &[(6, 7), (27, 7)],
        &[(27, 10), (6, 10)],
        &[(18, 6), (18, 11)],
    ];

    /// Eine Wache, deren Route in Feld-Koordinaten angegeben ist.
    fn guard(cells: &[(usize, usize)]) -> Guard {
        let route: Vec<(f32, f32)> = cells.iter().map(|&(c, r)| tile_center(c, r)).collect();
        Guard::new(&route)
    }

    fn ticks(seconds: f32) -> usize {
        (seconds / crate::TICK_DT).round() as usize
    }

    fn idle() -> MeerInput {
        MeerInput::default()
    }

    fn look() -> MeerInput {
        MeerInput {
            look: true,
            ..MeerInput::default()
        }
    }

    /// Stellt Amigo auf die Mitte eines Feldes.
    fn place(w: &mut MeerWorld, c: usize, r: usize) {
        let (x, y) = tile_center(c, r);
        w.px = x;
        w.py = y;
    }

    /// Schiebt alle Wachen weit weg, damit Tests ohne Entdeckung laufen.
    fn park_guards(w: &mut MeerWorld) {
        for g in &mut w.guards {
            let far = tile_center(30, 16);
            g.route = vec![far, far];
            g.reset();
        }
    }

    fn find(ch: char) -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for (r, row) in MAP.iter().enumerate() {
            for (c, x) in row.chars().enumerate() {
                if x == ch {
                    v.push((c, r));
                }
            }
        }
        v
    }

    fn idx(w: &MeerWorld, c: usize, r: usize) -> usize {
        r * w.width + c
    }

    // --- AC-02 ---------------------------------------------------------------

    #[test]
    fn ac02_water_and_unrevealed_hidden_block_like_walls() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        // Vom Start nach unten liegt nur Wasser.
        let (start_c, start_r) = w.start;
        for _ in 0..ticks(1.0) {
            w.step(MeerInput { dy: 1.0, ..idle() }, &mut p);
        }
        assert_eq!(w.player_cell(), (start_c, start_r));
        assert!(
            w.py + PLAYER_HALF < (start_r + 1) as f32 * TILE,
            "Kollisionsbox tritt nicht ins Wasser"
        );

        // Vor einem verdeckten Steg (11,3) → links (10,3)=Steg, (9,3)=verborgen.
        place(&mut w, 11, 3);
        for _ in 0..ticks(2.0) {
            w.step(MeerInput { dx: -1.0, ..idle() }, &mut p);
        }
        let (c, _) = w.player_cell();
        assert_eq!(c, 10, "verdeckter Steg sperrt");
        let left_edge = w.px - PLAYER_HALF;
        assert!(left_edge >= 10.0 * TILE, "Kollisionsbox bleibt draußen");

        // Aufgedeckt wird er begehbar.
        let i = idx(&w, 9, 3);
        w.revealed[i] = true;
        for _ in 0..ticks(1.0) {
            w.step(MeerInput { dx: -1.0, ..idle() }, &mut p);
        }
        assert!(w.player_cell().0 <= 9, "aufgedeckter Steg ist begehbar");
    }

    // --- AC-03 ---------------------------------------------------------------

    #[test]
    fn ac03_guards_loop_their_route_without_stopping() {
        let mut w = MeerWorld::new();
        let start: Vec<(f32, f32)> = w.guards.iter().map(|g| (g.x, g.y)).collect();
        let mut back_at_start = vec![false; w.guards.len()];
        let mut prev = start.clone();
        for t in 0..ticks(60.0) {
            for g in &mut w.guards {
                g.advance(crate::TICK_DT);
            }
            for (i, g) in w.guards.iter().enumerate() {
                let moved = ((g.x - prev[i].0).powi(2) + (g.y - prev[i].1).powi(2)).sqrt();
                assert!(moved > 0.0, "Wache {i} steht in Tick {t} still");
                if t > 10 && moved > 0.0 {
                    let d = ((g.x - start[i].0).powi(2) + (g.y - start[i].1).powi(2)).sqrt();
                    if d < 1.0 {
                        back_at_start[i] = true;
                    }
                }
                // Blickrichtung = Laufrichtung (außer im Wende-Tick genau
                // auf einem Wegpunkt, dort blickt sie schon zum nächsten).
                let on_waypoint = g
                    .route
                    .iter()
                    .any(|&(x, y)| (g.x - x).abs() < 0.01 && (g.y - y).abs() < 0.01);
                let (mx, my) = ((g.x - prev[i].0) / moved, (g.y - prev[i].1) / moved);
                let dot = mx * g.face_x + my * g.face_y;
                assert!(
                    on_waypoint || dot > 0.99,
                    "Wache {i} blickt nicht in Laufrichtung"
                );
                prev[i] = (g.x, g.y);
            }
        }
        assert!(
            back_at_start.iter().all(|b| *b),
            "jede Wache kehrt zum Routenanfang zurück: {back_at_start:?}"
        );
    }

    // --- AC-04 / AC-05 -------------------------------------------------------

    /// Eine Wache bei (10,7) mit Blick nach Osten, Amigo frei platzierbar.
    fn single_guard_world() -> MeerWorld {
        let mut w = MeerWorld::new();
        w.guards = vec![guard(&[(10, 7), (27, 7)])];
        w
    }

    #[test]
    fn ac04_sight_cone_range_angle_and_walls() {
        let mut w = single_guard_world();
        let g = w.guards[0].clone();
        // 4 Felder geradeaus: gesehen.
        place(&mut w, 14, 7);
        assert!(w.guard_sees(&g));
        // 6 Felder: zu weit.
        place(&mut w, 16, 7);
        assert!(!w.guard_sees(&g));
        // Hinter der Wache: nicht gesehen.
        place(&mut w, 7, 7);
        assert!(!w.guard_sees(&g));
        // 3 rechts, 3 runter = 45°: außerhalb des Kegels.
        place(&mut w, 13, 10);
        assert!(!w.guard_sees(&g));
        // 4 rechts, 1 hoch ≈ 14°: im Kegel, freie Linie → gesehen.
        place(&mut w, 14, 6);
        assert!(w.guard_sees(&g));
        // Wand auf der Sichtlinie: Wache (11,7) blickt nach Süden, (11,8)
        // und (11,9) sind Haus.
        w.guards = vec![guard(&[(11, 7), (11, 11)])];
        let g = w.guards[0].clone();
        place(&mut w, 11, 10);
        assert!(!w.guard_sees(&g), "Haus verdeckt die Sicht");
        // Direkt auf der Wache: unabhängig vom Winkel gesehen.
        let (gx, gy) = (g.x, g.y);
        w.px = gx;
        w.py = gy - 3.0;
        assert!(w.guard_sees(&g));
    }

    #[test]
    fn ac04_water_does_not_block_sight() {
        let mut w = MeerWorld::new();
        // Wache (13,6) blickt nach Norden über Wasser auf den Steg (13,3).
        w.guards = vec![guard(&[(13, 6), (13, 11)])];
        w.guards[0].face_x = 0.0;
        w.guards[0].face_y = -1.0;
        let g = w.guards[0].clone();
        place(&mut w, 13, 3);
        // (13,4) und (13,5) sind Wasser.
        assert!(w.guard_sees(&g), "Wasser verdeckt die Sicht nicht");
    }

    #[test]
    fn ac05_detection_after_half_a_second_and_decay() {
        let mut w = single_guard_world();
        // Wache steht still (Route aus einem Punkt doppelt), Blick nach Osten.
        w.guards[0].route = vec![tile_center(10, 7), tile_center(10, 7)];
        w.guards[0].face_x = 1.0;
        w.guards[0].face_y = 0.0;
        let mut p = PlayerData::default();
        let before = w.resets;
        // Kurzes Streifen (0,3 s) rein, dann 0,3 s raus, dann 0,3 s rein:
        for _ in 0..3 {
            place(&mut w, 13, 7);
            for _ in 0..ticks(0.3) {
                w.step(idle(), &mut p);
            }
            place(&mut w, 13, 11);
            for _ in 0..ticks(0.3) {
                w.step(idle(), &mut p);
            }
        }
        assert_eq!(w.resets, before, "kurzes Streifen entdeckt nicht");

        place(&mut w, 13, 7);
        let mut caught_at = None;
        for t in 0..ticks(1.0) {
            w.step(idle(), &mut p);
            if w.resets > before {
                caught_at = Some(t + 1);
                break;
            }
        }
        let t = caught_at.expect("nach 0,5 s entdeckt");
        assert_eq!(t, ticks(DETECT_SECONDS), "genau nach 0,5 s");
    }

    // --- AC-06 / AC-07 -------------------------------------------------------

    #[test]
    fn ac06_detection_through_step_keeps_hp() {
        let mut w = MeerWorld::new();
        w.guards = vec![guard(&[(10, 7), (10, 7)])];
        w.guards[0].face_x = 1.0;
        w.guards[0].face_y = 0.0;
        let mut p = PlayerData {
            hp: 42,
            ..PlayerData::default()
        };
        place(&mut w, 13, 7);
        for _ in 0..ticks(1.0) {
            w.step(idle(), &mut p);
        }
        assert!(w.resets >= 1, "entdeckt");
        assert_eq!(p.hp, 42, "Rücksetzer ändert die HP nicht");
    }

    #[test]
    fn ac06_reset_goes_to_start_without_lantern() {
        let mut w = MeerWorld::new();
        let p = PlayerData {
            hp: 42,
            ..PlayerData::default()
        };
        place(&mut w, 10, 6);
        w.memory = 10.0;
        let i = idx(&w, 9, 3);
        w.revealed[i] = true;
        for g in &mut w.guards {
            g.alarm = 0.3;
            g.x += 20.0;
        }
        w.reset_to_checkpoint(Notice::Caught);
        assert_eq!(w.player_cell(), w.start);
        assert_eq!(w.memory, MEMORY_MAX);
        assert_eq!(w.resets, 1);
        assert!(w.revealed[i], "Aufgedecktes bleibt");
        assert_eq!(p.hp, 42);
        for (g, route) in w.guards.iter().zip(GUARD_ROUTES.iter()) {
            assert_eq!((g.x, g.y), tile_center(route[0].0, route[0].1));
            assert_eq!(g.alarm, 0.0);
        }
    }

    #[test]
    fn ac07_last_touched_lantern_is_the_checkpoint() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        let lanterns = find(C_LANTERN);
        assert!(lanterns.len() >= 2);
        let (a, b) = (lanterns[0], lanterns[1]);
        place(&mut w, a.0, a.1);
        w.step(idle(), &mut p);
        place(&mut w, b.0, b.1);
        w.step(idle(), &mut p);
        place(&mut w, a.0, a.1);
        w.step(idle(), &mut p);
        assert_eq!(w.checkpoint, Some(a), "die zuletzt berührte gilt");
        place(&mut w, 10, 6);
        w.reset_to_checkpoint(Notice::Caught);
        assert_eq!(w.player_cell(), a);
    }

    // --- AC-08 / AC-09 / AC-10 / AC-11 ---------------------------------------

    #[test]
    fn ac08_look_drains_memory_reveals_radius_and_holds_still() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        w.look_armed = true;
        place(&mut w, 10, 3);
        let (x0, y0) = (w.px, w.py);
        for _ in 0..ticks(1.0) {
            w.step(
                MeerInput {
                    dx: 1.0,
                    look: true,
                    ..idle()
                },
                &mut p,
            );
        }
        assert_eq!((w.px, w.py), (x0, y0), "Blick hat Vorrang vor Bewegung");
        assert!(
            (w.memory - (MEMORY_MAX - MEMORY_DRAIN)).abs() < 0.5,
            "25 pro Sekunde, Ist {}",
            w.memory
        );
        // Radius 3: (7..=9,3) aufgedeckt, (6,3) nicht.
        for c in 7..=9 {
            assert!(w.revealed[idx(&w, c, 3)], "({c},3) aufgedeckt");
        }
        assert!(!w.revealed[idx(&w, 6, 3)], "(6,3) liegt außerhalb");
        // Bleibt nach dem Loslassen aufgedeckt.
        w.step(idle(), &mut p);
        assert!(w.revealed[idx(&w, 9, 3)]);
    }

    #[test]
    fn ac09_no_effect_without_look_or_without_water() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        // Am Wasser, aber ohne Blick-Taste.
        place(&mut w, 10, 3);
        for _ in 0..ticks(1.0) {
            w.step(idle(), &mut p);
        }
        assert_eq!(w.memory, MEMORY_MAX);
        assert!(!w.revealed[idx(&w, 9, 3)]);

        // Mitten auf dem Platz (kein Wasser angrenzend): Blick ohne Wirkung,
        // Bewegung normal.
        place(&mut w, 12, 7);
        assert!(!w.water_adjacent());
        let x0 = w.px;
        for _ in 0..ticks(0.5) {
            w.step(
                MeerInput {
                    dx: 1.0,
                    look: true,
                    ..idle()
                },
                &mut p,
            );
        }
        assert_eq!(w.memory, MEMORY_MAX);
        assert!(w.px > x0, "Amigo bewegt sich normal");
    }

    #[test]
    fn ac10_memory_zero_resets_without_ending_world() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        w.look_armed = true;
        place(&mut w, 10, 3);
        let mut ended = false;
        for _ in 0..ticks(MEMORY_MAX / MEMORY_DRAIN + 0.5) {
            if w.step(look(), &mut p) != WorldAction::Continue {
                ended = true;
            }
            if w.resets > 0 {
                break;
            }
        }
        assert!(!ended, "Welt bricht nicht ab");
        assert_eq!(w.resets, 1);
        assert_eq!(w.player_cell(), w.start);
        assert_eq!(w.memory, MEMORY_MAX);
        assert!(w.revealed[idx(&w, 9, 3)], "Aufgedecktes bleibt");
    }

    #[test]
    fn ac11_memory_zero_and_detection_in_same_tick_is_one_reset() {
        let mut w = single_guard_world();
        w.guards[0].route = vec![tile_center(10, 7), tile_center(10, 7)];
        w.guards[0].face_x = 1.0;
        w.guards[0].face_y = 0.0;
        let mut p = PlayerData::default();
        w.look_armed = true;
        // (13,6) liegt im Kegel und grenzt an Wasser? (13,5) ist Wasser.
        place(&mut w, 13, 6);
        assert!(w.water_adjacent());
        assert!(w.guard_sees(&w.guards[0].clone()));
        w.guards[0].alarm = DETECT_SECONDS - crate::TICK_DT * 0.5;
        w.memory = MEMORY_DRAIN * crate::TICK_DT * 0.5;
        w.step(look(), &mut p);
        assert_eq!(w.resets, 1, "genau ein Rücksetzer");
    }

    // --- Regression: gehaltene Blick-Taste ------------------------------------

    /// Wer die Leertaste aus dem Loom (Welt betreten) oder über einen
    /// Rücksetzer hinweg gedrückt hält, darf nicht sofort wieder Erinnerung
    /// verlieren – sonst stapeln sich Rücksetzer ohne bewusste Entscheidung.
    #[test]
    fn held_look_key_needs_a_release_after_entry_and_reset() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        assert!(w.water_adjacent(), "Start grenzt an Wasser");
        for _ in 0..ticks(0.5) {
            w.step(look(), &mut p);
        }
        assert_eq!(w.memory, MEMORY_MAX, "Taste noch vom Loom gehalten");
        w.step(idle(), &mut p);
        w.step(look(), &mut p);
        assert!(w.memory < MEMORY_MAX, "nach Loslassen wirkt der Blick");

        // Über einen Rücksetzer hinweg gehalten: kein zweiter Rücksetzer.
        place(&mut w, 10, 3);
        for _ in 0..ticks(MEMORY_MAX / MEMORY_DRAIN + 6.0) {
            w.step(look(), &mut p);
        }
        assert_eq!(w.resets, 1, "Rücksetzer stapeln sich nicht");
        assert_eq!(w.memory, MEMORY_MAX);
    }

    // --- AC-12 ---------------------------------------------------------------

    #[test]
    fn ac12_coral_completes_with_stars_and_wins_over_detection() {
        for (resets, stars) in [(0, 3), (1, 2), (2, 2), (3, 1), (7, 1)] {
            let mut w = MeerWorld::new();
            park_guards(&mut w);
            let mut p = PlayerData::default();
            w.resets = resets;
            let (c, r) = w.coral;
            place(&mut w, c, r);
            assert_eq!(
                w.step(idle(), &mut p),
                WorldAction::Complete { stars },
                "{resets} Rücksetzer"
            );
        }
        // Abschluss gewinnt gegen eine fällige Entdeckung im selben Tick.
        let mut w = MeerWorld::new();
        let (c, r) = w.coral;
        // Wache steht auf der Koralle: sieht Amigo unabhängig vom Winkel.
        w.guards = vec![guard(&[(c, r), (c, r)])];
        w.guards[0].alarm = DETECT_SECONDS;
        let mut p = PlayerData::default();
        place(&mut w, c, r);
        assert_eq!(w.step(idle(), &mut p), WorldAction::Complete { stars: 3 });
        assert_eq!(w.resets, 0);
    }

    // --- AC-13 (Belohnung in der Welt; Flag/Loom im Integrationstest) --------

    #[test]
    fn ac13_coral_only_on_first_completion() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        let (c, r) = w.coral;
        place(&mut w, c, r);
        w.step(idle(), &mut p);
        assert_eq!(p.inventory.count("deep_coral"), 1);

        // Bereits abgeschlossen (Koralle schon verbraucht): keine neue.
        p.worlds_completed.insert("meer".into());
        p.inventory.remove("deep_coral", 1);
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        place(&mut w, c, r);
        w.step(idle(), &mut p);
        assert_eq!(p.inventory.count("deep_coral"), 0);
    }

    // --- AC-14 ---------------------------------------------------------------

    /// Erreichbare Felder vom Start, optional mit fortschreitendem Faden-Blick.
    fn reachable(w: &MeerWorld, with_look: bool) -> Vec<bool> {
        let mut w = MeerWorld {
            revealed: w.revealed.clone(),
            ..MeerWorld::new()
        };
        loop {
            let mut seen = vec![false; w.tiles.len()];
            let mut stack = vec![w.start];
            seen[idx(&w, w.start.0, w.start.1)] = true;
            while let Some((c, r)) = stack.pop() {
                for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nc, nr) = (c as i32 + dc, r as i32 + dr);
                    if w.walkable(nc, nr) {
                        let i = nr as usize * w.width + nc as usize;
                        if !seen[i] {
                            seen[i] = true;
                            stack.push((nc as usize, nr as usize));
                        }
                    }
                }
            }
            if !with_look {
                return seen;
            }
            let mut changed = false;
            for (i, _) in seen.iter().enumerate().filter(|(_, s)| **s) {
                let (c, r) = (i % w.width, i / w.width);
                place(&mut w, c, r);
                if !w.water_adjacent() {
                    continue;
                }
                let before = w.revealed.clone();
                w.reveal_around();
                if w.revealed != before {
                    changed = true;
                }
            }
            if !changed {
                return seen;
            }
        }
    }

    #[test]
    fn ac14_level_requires_and_allows_the_look() {
        for row in MAP {
            assert_eq!(row.len(), MAP[0].len(), "alle Zeilen gleich breit");
        }
        let w = MeerWorld::new();
        assert_eq!(find(C_START).len(), 1);
        assert_eq!(find(C_CORAL).len(), 1);
        assert!(find(C_LANTERN).len() >= 2, "mindestens zwei Laternen");
        assert!(!find(C_HIDDEN).is_empty());

        let coral = idx(&w, w.coral.0, w.coral.1);
        assert!(!reachable(&w, false)[coral], "ohne Blick unerreichbar");
        assert!(reachable(&w, true)[coral], "mit Blick erreichbar");

        // Jeder verborgene Steg ist von einem begehbaren Feld aus aufdeckbar.
        let mut all = MeerWorld::new();
        for i in 0..all.revealed.len() {
            all.revealed[i] = true;
        }
        let reach_all = reachable(&all, false);
        for (hc, hr) in find(C_HIDDEN) {
            let ok = (0..reach_all.len()).any(|i| {
                let (c, r) = (i % w.width, i / w.width);
                let d = ((c as f32 - hc as f32).powi(2) + (r as f32 - hr as f32).powi(2)).sqrt();
                reach_all[i] && d <= LOOK_RADIUS_TILES && {
                    let mut t = MeerWorld::new();
                    place(&mut t, c, r);
                    t.water_adjacent()
                }
            });
            assert!(ok, "verborgener Steg ({hc},{hr}) nicht aufdeckbar");
        }

        // Start und Laternen liegen außerhalb jedes Anfangs-Sichtkegels.
        let mut t = MeerWorld::new();
        let mut spots = find(C_LANTERN);
        spots.push(t.start);
        for (c, r) in spots {
            place(&mut t, c, r);
            for g in t.guards.clone() {
                assert!(!t.guard_sees(&g), "({c},{r}) liegt im Anfangskegel");
            }
        }
    }

    // --- Spielbarkeit (stützt AC-18) ------------------------------------------

    /// Zeitlich aufgefächerte Breitensuche über die echten Patrouillen: Es
    /// gibt einen Weg vom Start bis vor die verborgenen Stege, auf dem Amigo
    /// in keinem einzigen Tick gesehen wird (strenger als die 0,5 s der
    /// Entdeckung). Schützt das Level gegen Änderungen, die es unschaffbar
    /// machen.
    #[test]
    fn level_is_passable_without_ever_being_seen() {
        const MOVE: usize = 16; // Ticks pro Feld bei 60 px/s
        const HORIZON: usize = 120 * 60; // zwei Minuten
        let goal_col = 10; // (10,3): vor den verborgenen Stegen
        let base = MeerWorld::new();

        // Wachen-Zustände je Tick vorberechnen.
        let mut sim = MeerWorld::new();
        let mut guards_at: Vec<Vec<Guard>> = Vec::with_capacity(HORIZON + MOVE + 1);
        for _ in 0..=HORIZON + MOVE {
            guards_at.push(sim.guards.clone());
            for g in &mut sim.guards {
                g.advance(crate::TICK_DT);
            }
        }

        let mut probe = MeerWorld::new();
        let mut safe = |from: (usize, usize), to: (usize, usize), t0: usize| -> bool {
            let (fx, fy) = tile_center(from.0, from.1);
            let (tx, ty) = tile_center(to.0, to.1);
            (0..=MOVE).step_by(4).all(|k| {
                let f = k as f32 / MOVE as f32;
                probe.px = fx + (tx - fx) * f;
                probe.py = fy + (ty - fy) * f;
                guards_at[t0 + k].iter().all(|g| !probe.guard_sees(g))
            })
        };

        let slots = HORIZON / MOVE;
        let n = base.width * base.height;
        let mut visited = vec![false; n * (slots + 1)];
        let mut frontier = vec![base.start];
        visited[base.start.1 * base.width + base.start.0] = true;
        for slot in 0..slots {
            let t0 = slot * MOVE;
            let mut next = Vec::new();
            for &(c, r) in &frontier {
                if r == 3 && c <= goal_col {
                    return;
                }
                for (dc, dr) in [(0i32, 0i32), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nc, nr) = (c as i32 + dc, r as i32 + dr);
                    if !base.walkable(nc, nr) {
                        continue;
                    }
                    let to = (nc as usize, nr as usize);
                    let vi = (slot + 1) * n + to.1 * base.width + to.0;
                    if visited[vi] || !safe((c, r), to, t0) {
                        continue;
                    }
                    visited[vi] = true;
                    next.push(to);
                }
            }
            frontier = next;
            assert!(
                !frontier.is_empty(),
                "kein sicherer Zustand mehr in Slot {slot}"
            );
        }
        panic!("in {HORIZON} Ticks kein ungesehener Weg bis vor die verborgenen Stege");
    }

    // --- ADR-002 Schritt 2: Felder, Kamera, Sprites ---------------------------

    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const TEX0: u32 = 100;
    /// Bilder im Kachelblatt.
    const TILE_FRAMES: usize = 10;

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

    /// Kontext, in dem alle Sprites des Meeres registriert sind.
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
        ctx.register_sprite_texture(SPRITE_KORALLE.to_string(), tex(SPRITE_KORALLE), 32, 32);
        ctx
    }

    fn draw_list(w: &MeerWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    #[test]
    fn ac19_fields_are_32_pixels_and_speeds_keep_their_field_values() {
        assert_eq!(TILE, 32.0);
        assert_eq!(PLAYER_SPEED / TILE, 3.75);
        assert_eq!(GUARD_SPEED / TILE, 1.875);
        assert_eq!(SIGHT_RANGE, 160.0);
        assert_eq!(PLAYER_HALF / TILE, 5.0 / 16.0);
    }

    #[test]
    fn ac20_camera_never_shows_anything_outside_the_map() {
        let mut p = PlayerData::default();
        for (c, r) in [(2, 15), (2, 3), (28, 6), (27, 3), (5, 12), (16, 8)] {
            let mut w = MeerWorld::new();
            park_guards(&mut w);
            place(&mut w, c, r);
            for _ in 0..ticks(3.0) {
                w.step(idle(), &mut p);
            }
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
            // Amigo ist im Bild.
            let (sx, sy) = (w.px - ox, w.py - oy);
            assert!((crate::VIEW_LEFT..=crate::VIEW_RIGHT).contains(&sx));
            assert!((crate::VIEW_TOP..=crate::VIEW_BOTTOM).contains(&sy));
        }
    }

    #[test]
    fn ac21_sprites_when_loaded_rectangles_otherwise() {
        let mut w = MeerWorld::new();
        place(&mut w, 10, 6);
        let mut p = PlayerData::default();
        for _ in 0..ticks(2.0) {
            w.step(idle(), &mut p);
        }
        w.memory = MEMORY_MAX;
        w.resets = 0;
        place(&mut w, 10, 6);
        for g in &mut w.guards {
            g.alarm = 0.0;
        }

        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let count = |name: &str| list.iter().filter(|s| s.texture_id == tex(name)).count();
        assert_eq!(count("amigo"), 1);
        assert!(count("meer/wache") >= 1, "Wachen im Bild");
        assert!(tiles_of(&list, FRAME_ROOF..FRAME_ROOF + 1) >= 1);
        let water = tiles_of(&list, 0..FRAME_PLANK);
        let planks = tiles_of(&list, FRAME_PLANK..FRAME_GHOST);
        assert!(water > 20 && planks > 20, "Wasser {water}, Stege {planks}");
        assert!(count("meer/steg_schatten") >= 1);

        // Ohne geladene Sprites: dieselbe Szene aus Rechtecken, nichts fehlt.
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(
            rects.len() >= list.len(),
            "{} < {}",
            rects.len(),
            list.len()
        );
        assert!(rects
            .iter()
            .any(|s| s.width == PLAYER_HALF * 2.0 && s.height == PLAYER_HALF * 2.0));
    }

    #[test]
    fn ac22_animation_and_mirroring_follow_the_movement() {
        let mut w = MeerWorld::new();
        park_guards(&mut w);
        let mut p = PlayerData::default();
        place(&mut w, 12, 7);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        assert_eq!(w.guard_anim.current_animation, ANIM_WACHE);
        w.step(MeerInput { dx: 1.0, ..idle() }, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        assert!(!w.facing_left);
        w.step(MeerInput { dx: -1.0, ..idle() }, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        assert!(w.facing_left);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        assert!(w.facing_left, "die Blickrichtung bleibt");
        // Am Wasser schauen: Stand-Animation, auch wenn eine Richtung gedrückt ist.
        place(&mut w, 10, 3);
        w.look_armed = true;
        w.step(
            MeerInput {
                dx: 1.0,
                look: true,
                ..idle()
            },
            &mut p,
        );
        assert_eq!(w.anim.current_animation, ANIM_STAND);

        // Im Bild: Amigo gespiegelt, eine nach links laufende Wache auch.
        let mut w = MeerWorld::new();
        place(&mut w, 12, 7);
        w.facing_left = true;
        w.guards = vec![guard(&[(16, 7), (6, 7)]), guard(&[(8, 7), (20, 7)])];
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let amigo = list.iter().find(|s| s.texture_id == tex("amigo")).unwrap();
        assert!(amigo.flip_x);
        let guards: Vec<_> = list
            .iter()
            .filter(|s| s.texture_id == tex("meer/wache"))
            .collect();
        assert_eq!(guards.len(), 2);
        // Die Wache rechts von Amigo läuft nach links (gespiegelt), die linke nicht.
        let right = guards.iter().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
        let left = guards.iter().min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
        assert!(right.flip_x && !left.flip_x);
    }

    #[test]
    fn ac23_figures_stand_on_their_field_and_lower_ones_cover_higher_ones() {
        let mut w = MeerWorld::new();
        place(&mut w, 12, 7);
        // Eine Wache weiter oben, eine weiter unten im Bild.
        w.guards = vec![guard(&[(14, 6), (14, 6)]), guard(&[(14, 10), (14, 10)])];
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let pos = |t: TextureId| -> Vec<usize> {
            list.iter()
                .enumerate()
                .filter(|(_, s)| s.texture_id == t)
                .map(|(i, _)| i)
                .collect()
        };
        let a = pos(tex("amigo"))[0];
        let amigo = &list[a];
        assert_eq!((amigo.width, amigo.height), (64.0, 64.0));
        assert!(
            (amigo.y + amigo.height - (w.py + PLAYER_HALF - oy)).abs() < 0.01,
            "Füße unten"
        );
        assert!(
            (amigo.x + amigo.width / 2.0 - (w.px - ox)).abs() < 0.01,
            "mittig"
        );
        let g = pos(tex("meer/wache"));
        let (upper, lower) = if list[g[0]].y < list[g[1]].y {
            (g[0], g[1])
        } else {
            (g[1], g[0])
        };
        assert!(
            upper < a && a < lower,
            "Reihenfolge oben {upper}, Amigo {a}, unten {lower}"
        );
    }

    // --- AC-16 (Bessi) -------------------------------------------------------

    #[test]
    fn ac16_bessi_is_drawn_next_to_amigo() {
        let w = MeerWorld::new();
        assert!(w.companion_pos(&PlayerData::default()).is_some());
    }

    // --- Level aus der .amigo-Datei (Spec meer-level-daten) -------------------

    fn level() -> LoadedLevel {
        load_level_from_str(LEVEL_SOURCE).expect("eingebettetes Level")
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
        for layer in [LAYER_WATER, LAYER_PLANKS, LAYER_HIDDEN, "haeuser"] {
            assert!(l.find_layer(layer).is_some(), "Ebene {layer}");
        }
        assert_eq!(l.spawn_points(ENTITY_START).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_CORAL).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_LANTERN).len(), 2);
        for name in ["wache_1", "wache_2", "wache_3"] {
            let path = l.find_path(name).unwrap_or_else(|| panic!("Pfad {name}"));
            // Der Editor lehnt geschlossene Pfade aus zwei Punkten ab.
            assert!(!path.closed, "{name} ist offen");
            assert!(path.points.len() >= 2);
        }
        assert_eq!(l.paths.len(), 3);
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_map_and_routes() {
        let w = MeerWorld::new();
        assert_eq!((w.width, w.height), (32, 18));
        assert_eq!(w.start, (2, 15));
        assert_eq!(w.player_cell(), (2, 15));
        assert_eq!(w.coral, (2, 2));
        assert_eq!(w.tile(24, 3), Tile::Lantern);
        assert_eq!(w.tile(5, 15), Tile::Lantern);
        for (r, row) in MAP.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                let want = match ch {
                    C_WATER => Tile::Water,
                    C_HIDDEN => Tile::Hidden,
                    C_LANTERN => Tile::Lantern,
                    C_CORAL => Tile::Coral,
                    C_START | C_WALK => Tile::Walk,
                    C_WALL => Tile::Wall,
                    other => panic!("unbekanntes Zeichen {other}"),
                };
                assert_eq!(w.tile(c as i32, r as i32), want, "Feld ({c},{r})");
            }
        }
        assert_eq!(w.guards.len(), GUARD_ROUTES.len());
        for (g, cells) in w.guards.iter().zip(GUARD_ROUTES) {
            let former = guard(cells);
            assert_eq!(g.route, former.route);
            assert_eq!((g.x, g.y, g.target), (former.x, former.y, former.target));
            assert_eq!((g.face_x, g.face_y), (former.face_x, former.face_y));
        }
    }

    #[test]
    fn level_ac03_water_and_plank_frames_come_from_their_layers() {
        let l = level();
        let mut w = MeerWorld::new();
        w.revealed.iter_mut().for_each(|r| *r = true);
        place(&mut w, 10, 6);
        (w.camera_x, w.camera_y) = (w.px, w.py);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let (mut water, mut planks) = (0, 0);
        for s in &list {
            let Some(frame) = frame_of(s).filter(|f| *f < FRAME_GHOST) else {
                continue;
            };
            let c = ((s.x + ox) / TILE).round() as u32;
            let r = ((s.y + oy) / TILE).round() as u32;
            if frame < FRAME_PLANK {
                assert_eq!(
                    l.tile_at_layer(LAYER_WATER, c, r) as usize,
                    frame + 1,
                    "Wasser ({c},{r})"
                );
                water += 1;
            } else {
                assert_eq!(
                    l.tile_at_layer(LAYER_PLANKS, c, r) as usize,
                    frame + 1,
                    "Steg ({c},{r})"
                );
                planks += 1;
            }
        }
        assert!(water > 20 && planks > 20, "Wasser {water}, Stege {planks}");
        // Aufgedeckte verborgene Stege und Dächer kommen aus demselben Blatt.
        assert_eq!(tiles_of(&list, FRAME_GHOST..FRAME_ROOF), 7);
        assert!(tiles_of(&list, FRAME_ROOF..TILE_FRAMES) >= 1);
    }

    #[test]
    fn level_ac04_unusable_levels_are_rejected_with_a_reason() {
        let reason =
            |l: Result<LoadedLevel, String>| match l.and_then(|l| MeerWorld::from_level(&l)) {
                Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
                Err(e) => e,
            };
        assert!(reason(changed("\"player_spawn\"", "\"niemand\"")).contains("player_spawn"));
        assert!(reason(changed("\"koralle\"", "\"stein\"")).contains("koralle"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        assert!(reason(changed("name: \"stege\"", "name: \"bretter\"")).contains("stege"));
        let short = reason(changed("                (592.0, 208.0),\n", ""));
        assert!(
            short.contains("wache_3") && short.contains("zwei Punkte"),
            "{short}"
        );
    }

    #[test]
    fn level_without_guard_paths_has_no_guards() {
        let mut l = level();
        l.paths.clear();
        let w = MeerWorld::from_level(&l).expect("Level ohne Wachen ist gültig");
        assert!(w.guards.is_empty());
    }

    #[test]
    fn level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("meer-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("meer.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = MeerWorld::new();
        w.init(&mut ctx);
        assert_eq!(w.tile(6, 8), Tile::Wall);

        // Mit Datei (die Häuser sind abgerissen): die Datei gilt.
        assert_eq!(LEVEL_SOURCE.matches(" 10,").count(), 24, "24 Dachfelder");
        std::fs::write(&file, LEVEL_SOURCE.replace(" 10,", " 0,")).expect("Level schreiben");
        w.init(&mut ctx);
        assert_eq!(w.tile(6, 8), Tile::Water);

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        w.reload_from_disk(&ctx);
        assert_eq!(w.tile(6, 8), Tile::Water);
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
            let w = MeerWorld::from_level(l).expect("gültiges Level");
            w.tile(c, r) == Tile::Wall
        };
        let (a, b) = ((6, 8), (10, 6));
        // Ausgeliefert: A ist fest, B frei.
        let l = level();
        assert!(wall(&l, a) && !wall(&l, b));
        // AC-03: Eine andere Ebene wird fest, ihr Feld B blockiert.
        let l = level_with_solid(&["haeuser", "stege"]);
        assert!(wall(&l, a) && wall(&l, b));
        // AC-04: Die frühere Wand-Ebene ist nicht mehr fest. Wo nur sie eine
        // Kachel hat, blockiert nichts.
        let mut l = level_with_solid(&["stege"]);
        let i = (a.1 * l.width as i32 + a.0) as usize;
        for layer in l.layers.iter_mut().filter(|x| x.name == "stege") {
            layer.tiles[i] = 0;
        }
        assert!(!wall(&l, a) && wall(&l, b));
    }

    #[test]
    fn feste_ebenen_ac05_the_sea_accepts_a_level_without_houses() {
        let l = level_with_solid(&[]);
        let w = MeerWorld::from_level(&l).expect("ohne Häuser gültig");
        assert_ne!(w.tile(6, 8), Tile::Wall);
        assert_eq!(w.tile(0, 0), Tile::Wall, "der äußere Ring bleibt");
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
        let plain = MeerWorld::from_level(&level()).expect("gültiges Level");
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

        let w = MeerWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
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
        let hidden = MeerWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }
}
