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

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::sound::{self, Cue};
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{
    draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER,
};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

// Spec: docs/specs/kippfels-sprites.md (32-Pixel-Felder, 64-Pixel-Figur,
// Level 11 Felder hoch, damit Boden und Decke gleichzeitig im Bild sind).
const TILE: f32 = 32.0;

/// Name der Level-Datei unter `assets/levels/` (ADR-003; Spec:
/// docs/specs/kippfels-level-daten.md).
pub const LEVEL_NAME: &str = "kippfels";
/// Die Level-Datei, eingebettet für Tests und als Rückfall ohne Platte.
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/kippfels.amigo");
const LAYER_ROCK: &str = "fels";
const LAYER_SPIKES: &str = "dornen";
const ENTITY_START: &str = "player_spawn";
const ENTITY_CHECKPOINT: &str = "wegpunkt";
const ENTITY_CRYSTAL: &str = "kristall";
const ENTITY_ANCHOR: &str = "anker";

/// Kachelblatt für Spiel und Editor: ein Bild je Feld, Kachel-Nummer im
/// Level = Bild + 1. Bilder 0–2: Fels, 3: Dornen.
const TILESET: &str = "kippfels/tiles";
const FRAME_SPIKE: usize = 3;

const MOVE_SPEED: f32 = 5.0 * TILE;
const GRAVITY: f32 = 900.0;
const MAX_FALL: f32 = 320.0;
/// Kollisionsbox 18×60: passt durch zwei Felder hohe Gänge (AC-03).
const HALF_W: f32 = 9.0;
const HALF_H: f32 = 30.0;
/// Höhe und Breite von Amigos Sprite.
const FIGURE: f32 = 64.0;

const GRAPPLE_RANGE: f32 = 5.0 * TILE;
const GRAPPLE_SPEED: f32 = 400.0;

/// Sichtbarer Teil eines Dornenfelds: 24 Pixel hoch, seitlich 2 eingerückt.
const SPIKE_H: f32 = 24.0;
const SPIKE_INSET: f32 = 2.0;

/// Sprites des Kippfels mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 7] = [
    ("amigo", 64, 64),
    ("kippfels/hintergrund", 640, 360),
    (TILESET, 128, 32),
    ("kippfels/wegpunkt", 32, 32),
    ("kippfels/kristall", 32, 32),
    ("kippfels/anker", 16, 16),
    ("kippfels/anker_nah", 16, 16),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";
const ANIM_SPRUNG: &str = "amigo/sprung";

// Tile-Typen
const T_EMPTY: u8 = 0;
const T_SOLID: u8 = 1;
const T_SPIKE: u8 = 2;
const T_CRYSTAL: u8 = 3;
const T_CHECKPOINT: u8 = 5;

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

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar).
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct KippfelsInput {
    /// −1 links, +1 rechts.
    dir: f32,
    /// Schwerkraft umkehren (in diesem Tick neu gedrückt).
    flip: bool,
    /// Faden an- oder abklinken (neu gedrückt).
    grapple: bool,
    /// Zurück zum Wegpunkt (neu gedrückt).
    reset: bool,
}

pub struct KippfelsWorld {
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    /// Kartengröße in Feldern.
    width: usize,
    height: usize,
    tiles: Vec<u8>,
    /// Pro Feld: Felsbild im Kachelblatt (Ebene `fels`).
    rock: Vec<usize>,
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

    /// Amigos Animation (nur Darstellung, nicht im Rewind-Snapshot).
    anim: AnimPlayer,
}

impl Default for KippfelsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl KippfelsWorld {
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht ein leerer Gang statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Kippfels: eingebettetes Level unbrauchbar ({e}), leerer Gang");
                Self::empty_corridor()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbarer Kippfels bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE as u32
            ));
        }
        let (width, height) = (level.width as usize, level.height as usize);
        if width == 0 || height == 0 {
            return Err("Karte ohne Felder".into());
        }
        let cells = width * height;
        let layer = |name: &str| {
            level
                .find_layer(name)
                .filter(|l| l.tiles.len() == cells)
                .map(|l| l.tiles.as_slice())
        };
        // Fels ist, was das Level als fest kennzeichnet (Spec feste-ebenen);
        // die Ebene `fels` wählt nur noch das Bild.
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let solid = level.solid_grid();
        let rock_ids = layer(LAYER_ROCK);
        let spikes = layer(LAYER_SPIKES);

        let point_of_one = |kind: &str| -> Result<(f32, f32), String> {
            match level.spawn_points(kind).as_slice() {
                [point] => Ok(*point),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let cell = |(x, y): (f32, f32)| {
            ((y / TILE).floor().max(0.0) as usize).min(height - 1) * width
                + ((x / TILE).floor().max(0.0) as usize).min(width - 1)
        };
        let spawn = point_of_one(ENTITY_START)?;
        let crystal = cell(point_of_one(ENTITY_CRYSTAL)?);
        let checkpoints: Vec<usize> = level
            .spawn_points(ENTITY_CHECKPOINT)
            .into_iter()
            .map(cell)
            .collect();

        let tiles = (0..cells)
            .map(|i| {
                if solid[i] {
                    T_SOLID
                } else if spikes.is_some_and(|l| l[i] != 0) {
                    T_SPIKE
                } else if i == crystal {
                    T_CRYSTAL
                } else if checkpoints.contains(&i) {
                    T_CHECKPOINT
                } else {
                    T_EMPTY
                }
            })
            .collect();
        let rock = (0..cells)
            .map(|i| rock_ids.map_or(0, |ids| ids[i]))
            .map(|id| {
                if (1..=FRAME_SPIKE as u16).contains(&id) {
                    id as usize - 1
                } else {
                    0
                }
            })
            .collect();
        let mut world = Self::assemble(
            width,
            height,
            tiles,
            rock,
            level.spawn_points(ENTITY_ANCHOR),
            spawn,
        );
        world.extra = extra_layers(level, &["fels", "dornen"]);
        Ok(world)
    }

    /// Ein kurzer Gang mit dem Kristall am Ende: nur der Rückfall von `new`.
    fn empty_corridor() -> Self {
        let (width, height) = (24usize, 11usize);
        let tiles = (0..width * height)
            .map(|i| {
                let (x, y) = (i % width, i / width);
                if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                    T_SOLID
                } else if (x, y) == (width - 4, height - 2) {
                    T_CRYSTAL
                } else {
                    T_EMPTY
                }
            })
            .collect();
        let spawn = (3.0 * TILE, (height as f32 - 1.0) * TILE - HALF_H - 0.1);
        Self::assemble(
            width,
            height,
            tiles,
            vec![0; width * height],
            Vec::new(),
            spawn,
        )
    }

    fn assemble(
        width: usize,
        height: usize,
        tiles: Vec<u8>,
        rock: Vec<usize>,
        anchors: Vec<(f32, f32)>,
        (spawn_x, spawn_y): (f32, f32),
    ) -> Self {
        let collected = vec![false; anchors.len()];
        Self {
            extra: Vec::new(),
            width,
            height,
            tiles,
            rock,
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
            anim: AnimPlayer::new(ANIM_STAND),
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
            Err(e) => eprintln!("Kippfels: Level nicht übernommen ({e})"),
        }
    }

    fn tile_at(&self, tx: i32, ty: i32) -> u8 {
        if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
            return T_SOLID;
        }
        self.tiles[ty as usize * self.width + tx as usize]
    }

    /// Steckt die Box um (cx, cy) in einem festen Feld? Die Engine prüft
    /// jedes Feld, das die Box berührt (sie ist höher als ein Feld).
    fn solid_box(&self, cx: f32, cy: f32) -> bool {
        box_overlaps_solid((cx, cy), (HALF_W, HALF_H), TILE as u32, |c, r| {
            self.tile_at(c, r) == T_SOLID
        })
    }

    /// Überlappt die Box ein Feld dieses Sondertyps?
    fn overlaps(&self, kind: u8) -> bool {
        let tx0 = ((self.px - HALF_W) / TILE).floor() as i32;
        let tx1 = ((self.px + HALF_W) / TILE).floor() as i32;
        let ty0 = ((self.py - HALF_H) / TILE).floor() as i32;
        let ty1 = ((self.py + HALF_H) / TILE).floor() as i32;
        (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| self.tile_at(tx, ty) == kind))
    }

    /// Hängt das Dornenfeld an der Decke (festes Feld darüber)?
    fn spike_hangs(&self, tx: i32, ty: i32) -> bool {
        self.tile_at(tx, ty - 1) == T_SOLID
    }

    /// Sichtbarer Dorn-Bereich eines Dornenfelds (deckungsgleich mit draw()):
    /// am Boden die unteren, an der Decke die oberen 24 Pixel (AC-04).
    fn spike_rect(&self, tx: i32, ty: i32) -> (f32, f32, f32, f32) {
        let x = tx as f32 * TILE + SPIKE_INSET;
        let y = ty as f32 * TILE;
        let top = if self.spike_hangs(tx, ty) {
            y
        } else {
            y + TILE - SPIKE_H
        };
        (x, top, TILE - 2.0 * SPIKE_INSET, SPIKE_H)
    }

    /// Trifft die Box einen gezeichneten Dorn?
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
                let (sx, sy, sw, sh) = self.spike_rect(tx, ty);
                if l < sx + sw && r > sx && t < sy + sh && b > sy {
                    return true;
                }
            }
        }
        false
    }

    /// Steht Amigo auf dem Fels, zu dem die Schwerkraft zeigt?
    fn grounded(&self) -> bool {
        self.solid_box(self.px, self.py + self.grav_dir)
    }

    /// Zieht Amigo einen Tick weit zum angeklinkten Anker (Schwerkraft wird
    /// ignoriert). Führt der nächste Schritt in ein Solid-Tile, löst sich der
    /// Faden an Ort und Stelle – sonst säße der Körper im Fels fest.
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

    /// Waagerechter Kamera-Versatz: folgt Amigo, der Bildrand bleibt in der
    /// Karte (AC-02).
    fn cam_x(&self) -> f32 {
        (self.px - crate::DESIGN_CX).clamp(
            -crate::VIEW_LEFT,
            (self.width as f32 * TILE - crate::VIEW_RIGHT).max(-crate::VIEW_LEFT),
        )
    }

    /// Senkrechter Versatz: fest, die Karte steht mittig im Bild (AC-01).
    fn cam_y(&self) -> f32 {
        -crate::VIEW_TOP - (crate::SCREEN_H - self.height as f32 * TILE) / 2.0
    }

    /// Ein Simulationsschritt ohne Tastatur.
    fn step(&mut self, input: KippfelsInput, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;

        if self.flash > 0.0 {
            self.flash = (self.flash - dt).max(0.0);
        }
        if input.reset {
            self.respawn();
            return WorldAction::Continue;
        }

        // --- Arm: Thread-Grip / Grapple ---
        if input.grapple {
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
            if input.dir != 0.0 {
                self.facing = input.dir;
            }
            self.vx = input.dir * MOVE_SPEED;

            // --- Flip ---
            if input.flip {
                self.grav_dir = -self.grav_dir;
            }

            // --- Schwerkraft ---
            self.vy += self.grav_dir * GRAVITY * dt;
            self.vy = self.vy.clamp(-MAX_FALL, MAX_FALL);

            // --- Bewegung mit Tile-Kollision (achsenweise) ---
            let moved = move_box(
                (self.px, self.py),
                (self.vx * dt, self.vy * dt),
                (HALF_W, HALF_H),
                TILE as u32,
                |c, r| self.tile_at(c, r) == T_SOLID,
            );
            (self.px, self.py) = (moved.x, moved.y);
            if moved.blocked_x {
                self.vx = 0.0;
            }
            if moved.blocked_y {
                self.vy = 0.0;
            }
        }

        // Animation (AC-08): in der Luft oder am Faden die Sprung-Pose.
        let want = if self.latched.is_some() || !self.grounded() {
            ANIM_SPRUNG
        } else if input.dir != 0.0 {
            ANIM_LAUF
        } else {
            ANIM_STAND
        };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }

        // --- Gefahren & Ziel ---
        if self.touches_spike() {
            self.respawn();
            return WorldAction::Continue;
        }
        // Aus der Welt gefallen (Sicherheitsnetz)
        if self.py < -TILE || self.py > (self.height as f32 + 2.0) * TILE {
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
}

impl World for KippfelsWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[
            ENTITY_START,
            ENTITY_CHECKPOINT,
            ENTITY_CRYSTAL,
            ENTITY_ANCHOR,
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
        player.worlds_visited.insert("kippfels".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = KippfelsInput {
            reset: input::pressed(ctx, act::RESPAWN),
            grapple: input::pressed(ctx, act::GRIP),
            flip: input::pressed(ctx, act::JUMP),
            ..KippfelsInput::default()
        };
        if input::held(ctx, act::LEFT) {
            input.dir -= 1.0;
        }
        if input::held(ctx, act::RIGHT) {
            input.dir += 1.0;
        }
        self.anim.advance(ctx.assets.animations());
        // Ton (Spec `ton`): aus dem Unterschied vor und nach dem Schritt,
        // damit `step` (Referenzspieler, Aufzeichnungen) frei davon bleibt.
        let before = (
            self.grav_dir,
            self.latched,
            self.mementos,
            self.crystal_collected,
            self.deaths,
        );
        let action = self.step(input, player);
        if self.deaths != before.4 {
            sound::cue(ctx, Cue::Fall);
        } else {
            if self.grav_dir != before.0 {
                sound::cue(ctx, Cue::Flip);
            }
            if self.latched.is_some() && self.latched != before.1 {
                sound::cue(ctx, Cue::Latch);
            }
            if self.mementos != before.2 || self.crystal_collected != before.3 {
                sound::cue(ctx, Cue::Pickup);
            }
        }
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let cam_x = self.cam_x();
        let cam_y = self.cam_y();

        // Hintergrund (schwindelerregender Abgrund)
        sprite_or(
            ctx,
            "kippfels/hintergrund",
            crate::VIEW_LEFT,
            crate::VIEW_TOP,
            false,
            |ctx| ctx.draw_rect(crate::view_rect(), Color::new(0.06, 0.07, 0.12, 1.0)),
        );

        // Felder
        for ty in 0..self.height {
            for tx in 0..self.width {
                let t = self.tiles[ty * self.width + tx];
                if t == T_EMPTY {
                    continue;
                }
                let x = tx as f32 * TILE - cam_x;
                let y = ty as f32 * TILE - cam_y;
                if !(crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x) {
                    continue;
                }
                match t {
                    T_SOLID => {
                        let frame = self.rock[ty * self.width + tx];
                        tile_or(ctx, frame, x, y, |ctx| {
                            ctx.draw_rect(
                                Rect::new(x, y, TILE, TILE),
                                Color::new(0.22, 0.24, 0.34, 1.0),
                            );
                            ctx.draw_rect(
                                Rect::new(x, y, TILE, 4.0),
                                Color::new(0.34, 0.38, 0.52, 1.0),
                            );
                        });
                    }
                    T_SPIKE => {
                        let hangs = self.spike_hangs(tx as i32, ty as i32);
                        let before = ctx.sprites.len();
                        ctx.draw_frame_ex(TILESET, FRAME_SPIKE, RenderVec2::new(x, y), |s| {
                            s.flip_y = hangs;
                        });
                        if ctx.sprites.len() == before {
                            let (sx, sy, sw, sh) = self.spike_rect(tx as i32, ty as i32);
                            ctx.draw_rect(
                                Rect::new(sx - cam_x, sy - cam_y, sw, sh),
                                Color::new(0.75, 0.25, 0.30, 1.0),
                            );
                        }
                    }
                    T_CHECKPOINT => {
                        sprite_or(ctx, "kippfels/wegpunkt", x, y, false, |ctx| {
                            ctx.draw_rect(
                                Rect::new(x + 14.0, y, 4.0, TILE),
                                Color::new(0.4, 0.8, 0.9, 0.7),
                            );
                        });
                    }
                    T_CRYSTAL => {
                        sprite_or(ctx, "kippfels/kristall", x, y, false, |ctx| {
                            let pulse = 0.6 + 0.4 * (player.playtime as f32 * 4.0).sin();
                            ctx.draw_rect(
                                Rect::new(x + 6.0, y + 2.0, TILE - 12.0, TILE - 4.0),
                                Color::new(0.5, 0.85, 1.0, pulse),
                            );
                        });
                    }
                    _ => {}
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE, TILESET, (cam_x, cam_y));

        // Faden-Anker: in Reichweite heller
        for (ax, ay) in &self.anchors {
            let x = ax - cam_x;
            let y = ay - cam_y;
            if !(crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x) {
                continue;
            }
            let d = ((ax - self.px).powi(2) + (ay - self.py).powi(2)).sqrt();
            let in_range = d <= GRAPPLE_RANGE;
            let name = if in_range {
                "kippfels/anker_nah"
            } else {
                "kippfels/anker"
            };
            sprite_or(ctx, name, x - 8.0, y - 8.0, false, |ctx| {
                let col = if in_range {
                    Color::new(0.9, 0.7, 0.3, 0.95)
                } else {
                    Color::new(0.6, 0.5, 0.35, 0.6)
                };
                ctx.draw_rect(Rect::new(x - 5.0, y - 5.0, 10.0, 10.0), col);
            });
        }

        // Grapple-Faden
        let sx = self.px - cam_x;
        let sy = self.py - cam_y;
        if let Some(idx) = self.latched {
            let (ax, ay) = self.anchors[idx];
            let x1 = ax - cam_x;
            let y1 = ay - cam_y;
            let steps = ((x1 - sx).abs().max((y1 - sy).abs()) / 2.0).max(1.0) as i32;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                ctx.draw_rect(
                    Rect::new(sx + (x1 - sx) * t - 1.0, sy + (y1 - sy) * t - 1.0, 2.0, 2.0),
                    Color::new(0.95, 0.75, 0.4, 0.8),
                );
            }
        }

        // Amigo: Füße an der Box-Kante, zu der die Schwerkraft zeigt (AC-08).
        let upside_down = self.grav_dir < 0.0;
        let top = if upside_down {
            sy - HALF_H
        } else {
            sy + HALF_H - FIGURE
        };
        let pos = RenderVec2::new(sx - FIGURE / 2.0, top);
        let flip = self.facing < 0.0;
        let before = ctx.sprites.len();
        ctx.draw_animated_ex("amigo", &self.anim, pos, |s| {
            s.flip_x = flip;
            s.flip_y = upside_down;
        });
        if ctx.sprites.len() == before {
            ctx.draw_frame_ex("amigo", 0, pos, |s| {
                s.flip_x = flip;
                s.flip_y = upside_down;
            });
        }
        if ctx.sprites.len() == before {
            ctx.draw_rect(
                Rect::new(sx - HALF_W, sy - HALF_H, HALF_W * 2.0, HALF_H * 2.0),
                Color::new(0.9, 0.85, 0.7, 1.0),
            );
            // Der leuchtende Arm (Faden-Seite, in Blickrichtung)
            let arm_x = if flip {
                sx - HALF_W - 3.0
            } else {
                sx + HALF_W - 3.0
            };
            ctx.draw_rect(
                Rect::new(arm_x, sy - 6.0, 6.0, 12.0),
                Color::new(0.85, 0.55, 0.25, 1.0),
            );
        }

        // Tod-Flash
        if self.flash > 0.0 {
            ctx.draw_rect(crate::view_rect(), Color::new(0.7, 0.2, 0.2, self.flash));
        }

        // Die Karte füllt das ganze Bild: dunkle Streifen halten die Schrift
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
        draw_hud(ctx, player, "Kippfels", &Genre::Platformer, locale);
        ctx.draw_text(
            &locale.get_fmt(
                "kippfels_mementos",
                &[("count", &self.mementos.to_string())],
            ),
            150.0,
            crate::HUD_ROW1,
            Color::new(0.8, 0.7, 0.4, 0.8),
        );
        ctx.draw_text(
            &locale.get("kippfels_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.45, 0.45, 0.5, 0.7),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        // Bessi wird erst im Rostgarten getroffen.
        None
    }

    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        // Dieselben Felder wie im Rewind-Snapshot: Was der Hash sieht,
        // stellt `restore` auch wieder her.
        h.f(self.px)
            .f(self.py)
            .f(self.vx)
            .f(self.vy)
            .f(self.grav_dir)
            .f(self.facing)
            .f(self.spawn_x)
            .f(self.spawn_y)
            .dbg(&self.latched)
            .u(u64::from(self.mementos))
            .dbg(&self.collected)
            .b(self.crystal_collected)
            .u(u64::from(self.deaths))
            .f(self.flash);
        Some(h.finish())
    }

    // Rewind (Thread-Sense): Kippfels ist die Präzisions-Welt – hier zählt
    // Zurückspulen am meisten. Snapshot enthält nur die mutierenden Felder;
    // `tiles`/`anchors` ändern sich nur beim Neuladen des Levels.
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
            // Nach einem neu geladenen Level (Editor) kann der Schnappschuss
            // Anker kennen, die es nicht mehr gibt.
            self.latched = s.latched.filter(|&i| i < self.anchors.len());
            if s.collected.len() == self.collected.len() {
                self.collected = s.collected;
                self.mementos = s.mementos;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Ein Rewind nach einem neu geladenen Level (Editor) darf keinen Anker
    /// festhalten, den es nicht mehr gibt: `grapple_step` und `draw` griffen
    /// sonst hinter das Ende der Anker-Liste.
    #[test]
    fn restore_drops_a_latch_the_level_no_longer_has() {
        let mut w = KippfelsWorld::new();
        assert!(!w.anchors.is_empty());
        w.latched = Some(w.anchors.len() - 1);
        let data = w.snapshot().expect("Kippfels unterstützt Rewind");

        w.anchors.pop();
        w.restore(&data);

        assert_eq!(w.latched, None);
        w.grapple_step(crate::TICK_DT);
    }
    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const DT: f32 = 1.0 / 60.0;
    const TEX0: u32 = 600;
    /// Bilder im Kachelblatt.
    const TILE_FRAMES: usize = 4;

    // Das frühere Level, nur noch als Vergleich für die Level-Datei.
    const MAP_W: usize = 60;
    const MAP_H: usize = 11;

    /// Baut das handgesetzte Level: 60×11 Felder, innen 9 Felder hoch. Dieselbe
    /// Hindernisfolge wie das frühere 22 Felder hohe Level. Garantiert begehbar:
    /// in keiner Spalte sind Boden- UND Decken-Dornen gleichzeitig gesetzt.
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

        let floor_row = MAP_H - 2; // Reihe direkt über dem Boden
        let ceil_row = 1; // Reihe direkt unter der Decke

        // Boden-Dornen. Querung: hoch flippen.
        for x in 14..19 {
            set(&mut t, x, floor_row, T_SPIKE);
        }
        for x in 30..35 {
            set(&mut t, x, floor_row, T_SPIKE);
        }
        // Decken-Dornen (zwingen wieder runter) – bewusst NICHT über Boden-Dornen.
        for x in 22..26 {
            set(&mut t, x, ceil_row, T_SPIKE);
        }
        for x in 40..45 {
            set(&mut t, x, ceil_row, T_SPIKE);
        }

        // Zwei schwebende Plattformen: darunter und darüber bleiben mindestens
        // zwei Felder frei.
        for x in 24..28 {
            set(&mut t, x, 6, T_SOLID);
        }
        for x in 36..40 {
            set(&mut t, x, 4, T_SOLID);
        }

        // Checkpoint in der Mitte.
        set(&mut t, 28, floor_row, T_CHECKPOINT);

        // Ziel-Kristall ganz rechts auf dem Boden.
        set(&mut t, MAP_W - 4, floor_row, T_CRYSTAL);

        // Optionale Faden-Anker auf halber Höhe (Mementos).
        let anchors = vec![
            (20.5 * TILE, 4.5 * TILE),
            (38.5 * TILE, 6.5 * TILE),
            (50.5 * TILE, 4.5 * TILE),
        ];

        (t, anchors)
    }

    /// Bild des Kachelblatts, das dieser Eintrag zeichnet.
    fn frame_of(s: &SpriteInstance) -> Option<usize> {
        (s.texture_id == tex(TILESET)).then(|| (s.uv_x * TILE_FRAMES as f32).round() as usize)
    }

    fn rocks(list: &[SpriteInstance]) -> Vec<&SpriteInstance> {
        list.iter()
            .filter(|s| frame_of(s).is_some_and(|f| f < FRAME_SPIKE))
            .collect()
    }

    fn spikes(list: &[SpriteInstance]) -> Vec<&SpriteInstance> {
        list.iter()
            .filter(|s| frame_of(s) == Some(FRAME_SPIKE))
            .collect()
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

    fn draw_list(w: &KippfelsWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn idle() -> KippfelsInput {
        KippfelsInput::default()
    }

    fn right() -> KippfelsInput {
        KippfelsInput { dir: 1.0, ..idle() }
    }

    /// y der Box-Mitte, wenn Amigo am Boden bzw. an der Decke steht (eine
    /// Haaresbreite Abstand: die Kante selbst gehört schon zum Fels).
    fn floor_y() -> f32 {
        (MAP_H as f32 - 1.0) * TILE - HALF_H - 0.1
    }
    fn ceiling_y() -> f32 {
        TILE + HALF_H + 0.1
    }

    #[test]
    fn ac01_map_is_60_by_11_fields_of_32_pixels_and_centred_vertically() {
        assert_eq!((TILE, MAP_W, MAP_H), (32.0, 60, 11));
        let top = -KippfelsWorld::new().cam_y();
        let bottom = MAP_H as f32 * TILE - KippfelsWorld::new().cam_y();
        assert_eq!(top - crate::VIEW_TOP, crate::VIEW_BOTTOM - bottom);
        assert!(top >= crate::VIEW_TOP && bottom <= crate::VIEW_BOTTOM);
        // Boden- und Deckenreihe liegen beide im Bild.
        let ctx = ctx_with_sprites();
        let list = draw_list(&KippfelsWorld::new(), &ctx);
        let rock = rocks(&list);
        assert!(rock.iter().any(|s| s.y == top));
        assert!(rock.iter().any(|s| s.y + s.height == bottom));
    }

    #[test]
    fn ac02_camera_stays_inside_the_map_horizontally() {
        let mut w = KippfelsWorld::new();
        let mw = MAP_W as f32 * TILE;
        for px in [0.0, w.spawn_x, mw / 2.0, mw - 3.0 * TILE, mw] {
            w.px = px;
            let cam = w.cam_x();
            assert!(cam + crate::VIEW_LEFT >= 0.0, "links bei {px}");
            assert!(cam + crate::VIEW_RIGHT <= mw, "rechts bei {px}");
        }
        w.px = mw / 2.0;
        assert_eq!(w.px - w.cam_x(), crate::DESIGN_CX, "in der Mitte folgt sie");
    }

    #[test]
    fn ac03_box_is_18_by_60_and_fits_two_field_gaps() {
        assert_eq!((HALF_W * 2.0, HALF_H * 2.0), (18.0, 60.0));
        let w = KippfelsWorld::new();
        // Zwischen Decke und der Plattform in Reihe 4 sind drei Felder frei,
        // unter der Plattform in Reihe 6 ebenfalls.
        assert!(!w.solid_box(37.5 * TILE, ceiling_y()));
        assert!(!w.solid_box(25.5 * TILE, floor_y()));
        // Ein genau zwei Felder hoher Gang: Die Box passt mit je 2 px Luft.
        const { assert!(HALF_H * 2.0 < 2.0 * TILE) };
        // Die halbe Höhe zählt mit: eine Box, die ein Feld nur mittig schneidet.
        assert!(w.solid_box(25.5 * TILE, 6.5 * TILE));
    }

    /// Grapple-Pull darf den Körper nie in ein Solid-Tile ziehen – egal aus
    /// welcher freien Startposition in Reichweite (AC-03).
    #[test]
    fn grapple_never_pulls_into_solid_tiles() {
        let mut w = KippfelsWorld::new();
        let (far, diag) = (GRAPPLE_RANGE * 0.75, GRAPPLE_RANGE * 0.53);
        let offsets: [(f32, f32); 8] = [
            (0.0, -far),
            (0.0, far),
            (-far, 0.0),
            (far, 0.0),
            (diag, -diag),
            (-diag, diag),
            (diag, diag),
            (-diag, -diag),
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
        assert!(checked > 8, "Level hat Anker mit freien Startpositionen");
    }

    /// AC-04: Die Dorn-Hitbox ist der gezeichnete Teil: am Boden die unteren
    /// 24 Pixel des Felds, an der Decke die oberen 24.
    #[test]
    fn ac04_spike_hitbox_is_the_visible_part_on_floor_and_ceiling() {
        let mut w = KippfelsWorld::new();
        // Bodendornen in Spalte 16, Reihe 9.
        let top = 9.0 * TILE;
        assert!(!w.spike_hangs(16, 9));
        w.px = 16.5 * TILE;
        w.py = top + 7.0 - HALF_H; // Unterkante 7 px im Feld, über dem Dorn
        assert!(w.overlaps(T_SPIKE) && !w.touches_spike());
        w.py = top + 9.0 - HALF_H; // 9 px: im Dorn
        assert!(w.touches_spike());
        // Deckendornen in Spalte 23, Reihe 1.
        let bottom = 2.0 * TILE;
        assert!(w.spike_hangs(23, 1));
        w.px = 23.5 * TILE;
        w.py = bottom - 7.0 + HALF_H; // Oberkante 7 px im Feld, unter dem Dorn
        assert!(w.overlaps(T_SPIKE) && !w.touches_spike());
        w.py = bottom - 9.0 + HALF_H;
        assert!(w.touches_spike());

        // Ein Treffer setzt an den Wegpunkt zurück und zählt einen Tod.
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        assert_eq!(w.deaths, 1);
        assert_eq!((w.px, w.py), (w.spawn_x, w.spawn_y));
    }

    impl crate::replay::ReplayWorld for KippfelsWorld {
        type Input = KippfelsInput;

        fn replay_step(&mut self, input: KippfelsInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    /// AC-05: Referenzspieler – immer nach rechts, viermal umkehren. Seine
    /// Eingaben laufen über das Band (Spec replays).
    fn reference_run() -> crate::replay::Recording<KippfelsInput> {
        let mut w = KippfelsWorld::new();
        let mut p = PlayerData::default();
        let mut tape = crate::replay::Tape::new(&p);
        // (ab dieser x-Position, erwartete Schwerkraft vor dem Umkehren)
        let flips = [(11.5, 1.0), (19.4, -1.0), (27.5, 1.0), (35.4, -1.0)];
        let mut next = 0;
        let mut result = WorldAction::Continue;
        for _ in 0..60 * 30 {
            let mut input = right();
            if let Some(&(col, grav)) = flips.get(next) {
                if w.px >= col * TILE && w.grounded() {
                    assert_eq!(w.grav_dir, grav, "Umkehrpunkt {next}");
                    input.flip = true;
                    next += 1;
                }
            }
            result = tape.step(&mut w, input, &mut p);
            assert_eq!(w.deaths, 0, "Tod bei x = {}", w.px);
            if result != WorldAction::Continue {
                break;
            }
        }
        assert_eq!(next, flips.len(), "alle vier Umkehrpunkte genutzt");
        assert_eq!(result, WorldAction::Complete { stars: 3 });
        assert!(p.inventory.has("gravitit_crystal"));
        assert_eq!(
            w.spawn_x.max(28.0 * TILE - HALF_W),
            w.spawn_x,
            "Wegpunkt genommen"
        );
        tape.finish()
    }

    #[test]
    fn ac05_reference_player_reaches_the_crystal_without_dying() {
        reference_run();
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_kippfels_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("kippfels", &fresh, KippfelsWorld::new);
    }

    /// Spec replays AC-05: Eine einzige geänderte Eingabe fällt am Hash auf.
    #[test]
    fn replay_ac05_a_changed_input_changes_the_hash() {
        let rec = reference_run();
        let mut tampered = rec.clone();
        // Der erste Umkehr-Druck fehlt: Amigo läuft am Boden weiter.
        tampered.inputs[1].1.flip = false;
        let mut w = KippfelsWorld::new();
        let mut p = PlayerData::default();
        for input in tampered.per_tick() {
            w.step(input, &mut p);
        }
        assert_ne!(crate::replay::hash_of(&w, &p), rec.final_hash);
    }

    /// Spec replays AC-04: Zurückspulen und dieselben Eingaben erneut
    /// spielen führt in denselben Zustand.
    #[test]
    fn replay_ac04_rewinding_and_replaying_ends_in_the_same_state() {
        let rec = reference_run();
        for (until, back) in [(200, 1), (400, 60), (600, 250), (rec.ticks as usize, 120)] {
            let (straight, rewound) =
                crate::replay::rewind_and_replay(&rec, KippfelsWorld::new(), until, back);
            assert_eq!(straight, rewound, "Tick {until}, {back} zurück");
        }
    }

    /// AC-06: Jeder Anker ist von Boden oder Decke aus erreichbar; Mementos
    /// zählen pro Anker genau einmal, auch bei erneutem Anklinken.
    #[test]
    fn ac06_anchors_are_reachable_and_mementos_count_once() {
        let mut p = PlayerData::default();
        for idx in 0..3 {
            let mut w = KippfelsWorld::new();
            let (ax, ay) = w.anchors[idx];
            assert!(!w.solid_box(ax, ay), "Anker {idx} liegt im Freien");
            let stand = [floor_y(), ceiling_y()]
                .into_iter()
                .find(|&y| {
                    w.px = ax;
                    w.py = y;
                    !w.solid_box(ax, y) && !w.touches_spike() && (ay - y).abs() <= GRAPPLE_RANGE
                })
                .unwrap_or_else(|| panic!("Anker {idx} ist nicht erreichbar"));
            w.py = stand;
            w.grav_dir = if stand == floor_y() { 1.0 } else { -1.0 };
            let grapple = KippfelsInput {
                grapple: true,
                ..idle()
            };
            w.step(grapple, &mut p);
            assert_eq!(w.latched, Some(idx));
            for _ in 0..120 {
                w.step(idle(), &mut p);
                if w.mementos > 0 {
                    break;
                }
            }
            assert_eq!(w.mementos, 1, "Anker {idx}");
            assert_eq!(w.deaths, 0);
        }

        let mut w = KippfelsWorld::new();
        let (ax, ay) = w.anchors[0];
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

    #[test]
    fn ac07_sprites_when_loaded_rectangles_otherwise() {
        let mut w = KippfelsWorld::new();
        // Von Spalte 20 aus sind Boden- und Deckendornen, ein Anker in
        // Reichweite, der Wegpunkt und eine Plattform im Bild.
        w.px = 20.5 * TILE;
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let bg = all(&list, "kippfels/hintergrund");
        assert_eq!(bg.len(), 1);
        assert_eq!((bg[0].x, bg[0].y), (crate::VIEW_LEFT, crate::VIEW_TOP));
        let rock = rocks(&list).len();
        assert!(rock > 40, "{rock} Felsfelder");
        let spikes = spikes(&list);
        assert!(spikes.iter().any(|s| s.flip_y), "Deckendornen gespiegelt");
        assert!(spikes.iter().any(|s| !s.flip_y), "Bodendornen aufrecht");
        assert_eq!(all(&list, "kippfels/wegpunkt").len(), 1);
        assert_eq!(all(&list, "kippfels/anker_nah").len(), 1);
        assert_eq!(all(&list, "amigo").len(), 1);
        // Der Kristall liegt am rechten Ende.
        w.px = 55.0 * TILE;
        let list = draw_list(&w, &ctx);
        assert_eq!(all(&list, "kippfels/kristall").len(), 1);
        assert_eq!(all(&list, "kippfels/anker").len(), 1);

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 40, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac08_animation_mirroring_and_standing_upside_down() {
        let mut w = KippfelsWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        w.step(right(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        let flip = KippfelsInput {
            flip: true,
            ..idle()
        };
        w.step(flip, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_SPRUNG, "in der Luft");

        let ctx = ctx_with_sprites();
        let amigo = |w: &KippfelsWorld| all(&draw_list(w, &ctx), "amigo")[0].clone();
        let (cam_x, cam_y) = (w.cam_x(), KippfelsWorld::new().cam_y());

        // Am Boden: aufrecht, Füße an der Unterkante der Box.
        let mut w = KippfelsWorld::new();
        let a = amigo(&w);
        assert_eq!((a.width, a.height), (64.0, 64.0));
        assert!(!a.flip_y && !a.flip_x);
        assert_eq!(a.y + a.height, w.py + HALF_H - cam_y);
        assert_eq!(a.x + a.width / 2.0, w.px - cam_x);

        // An der Decke, nach links: kopfüber, Füße an der Oberkante.
        w.py = ceiling_y();
        w.grav_dir = -1.0;
        w.facing = -1.0;
        let a = amigo(&w);
        assert!(a.flip_y && a.flip_x);
        assert_eq!(a.y, w.py - HALF_H - cam_y);
        for _ in 0..3 {
            w.step(idle(), &mut p);
        }
        assert_eq!(w.anim.current_animation, ANIM_STAND, "steht an der Decke");
    }

    // --- Level aus der .amigo-Datei (Spec kippfels-level-daten) ---------------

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
        assert_eq!((l.width, l.height, l.tile_size), (60, 11, 32));
        for layer in [LAYER_ROCK, LAYER_SPIKES] {
            assert!(l.find_layer(layer).is_some(), "Ebene {layer}");
        }
        assert_eq!(l.spawn_points(ENTITY_START).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_CRYSTAL).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_CHECKPOINT).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_ANCHOR).len(), 3);
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_level() {
        let w = KippfelsWorld::new();
        let (tiles, anchors) = build_level();
        assert_eq!((w.width, w.height), (MAP_W, MAP_H));
        assert_eq!(w.tiles, tiles);
        assert_eq!(w.tile_at(28, 9), T_CHECKPOINT);
        assert_eq!(w.tile_at(56, 9), T_CRYSTAL);
        assert_eq!(w.anchors, anchors);
        assert_eq!(w.collected, vec![false; 3]);
        assert_eq!((w.spawn_x, w.spawn_y), (3.0 * TILE, floor_y()));
        assert_eq!((w.px, w.py), (w.spawn_x, w.spawn_y));
    }

    #[test]
    fn level_ac03_rock_frames_come_from_the_rock_layer() {
        let l = level();
        let ctx = ctx_with_sprites();
        let mut w = KippfelsWorld::new();
        let mut checked = 0;
        for column in [3.0, 25.0, 38.0, 56.0] {
            w.px = column * TILE;
            let list = draw_list(&w, &ctx);
            for s in rocks(&list) {
                let x = ((s.x + w.cam_x()) / TILE).round() as u32;
                let y = ((s.y + w.cam_y()) / TILE).round() as u32;
                let frame = frame_of(s).expect("Fels aus dem Kachelblatt");
                assert_eq!(
                    l.tile_at_layer(LAYER_ROCK, x, y) as usize,
                    frame + 1,
                    "Fels ({x},{y})"
                );
                checked += 1;
            }
        }
        assert!(checked > 150, "nur {checked} Felsfelder geprüft");
    }

    #[test]
    fn level_ac04_unusable_levels_are_rejected_with_a_reason() {
        let reason =
            |l: Result<LoadedLevel, String>| match l.and_then(|l| KippfelsWorld::from_level(&l)) {
                Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
                Err(e) => e,
            };
        assert!(reason(changed("\"player_spawn\"", "\"niemand\"")).contains("player_spawn"));
        assert!(reason(changed("\"kristall\"", "\"stein\"")).contains("kristall"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        // Ohne das Kennzeichen an der Wand-Ebene gibt es keine feste Ebene mehr.
        assert!(reason(changed("solid: true", "solid: false")).contains("feste Ebene"));
    }

    #[test]
    fn level_without_checkpoint_or_anchors_is_valid() {
        let mut l = level();
        l.entities
            .retain(|e| e.entity_type != ENTITY_CHECKPOINT && e.entity_type != ENTITY_ANCHOR);
        let w = KippfelsWorld::from_level(&l).expect("Level ohne Wegpunkt und Anker");
        assert!(w.anchors.is_empty() && w.collected.is_empty());
        assert!(!w.tiles.contains(&T_CHECKPOINT));
    }

    #[test]
    fn level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("kippfels-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("kippfels.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = KippfelsWorld::new();
        w.init(&mut ctx);
        assert_eq!(w.tile_at(14, 9), T_SPIKE);

        // Mit Datei (alle Dornen entfernt): die Datei gilt.
        assert_eq!(LEVEL_SOURCE.matches(" 4,").count(), 19, "19 Dornenfelder");
        std::fs::write(&file, LEVEL_SOURCE.replace(" 4,", " 0,")).expect("Level schreiben");
        w.init(&mut ctx);
        assert_eq!(w.tile_at(14, 9), T_EMPTY);

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        w.reload_from_disk(&ctx);
        assert_eq!(w.tile_at(14, 9), T_EMPTY);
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
            let w = KippfelsWorld::from_level(l).expect("gültiges Level");
            w.tile_at(c, r) == T_SOLID
        };
        let (a, b) = ((0, 0), (14, 9));
        // Ausgeliefert: A ist fest, B frei.
        let l = level();
        assert!(wall(&l, a) && !wall(&l, b));
        // AC-03: Eine andere Ebene wird fest, ihr Feld B blockiert.
        let l = level_with_solid(&["fels", "dornen"]);
        assert!(wall(&l, a) && wall(&l, b));
        // AC-04: Die frühere Wand-Ebene ist nicht mehr fest. Wo nur sie eine
        // Kachel hat, blockiert nichts.
        let mut l = level_with_solid(&["dornen"]);
        let i = (a.1 * l.width as i32 + a.0) as usize;
        for layer in l.layers.iter_mut().filter(|x| x.name == "dornen") {
            layer.tiles[i] = 0;
        }
        assert!(!wall(&l, a) && wall(&l, b));
    }

    #[test]
    fn feste_ebenen_ac05_a_level_without_a_solid_layer_is_rejected() {
        match KippfelsWorld::from_level(&level_with_solid(&[])) {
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
        let plain = KippfelsWorld::from_level(&level()).expect("gültiges Level");
        let (ox, oy) = (plain.cam_x(), plain.cam_y());
        let base = draw_list(&plain, &ctx);
        // Ein Bodenfeld, das im Bild liegt.
        let ground = base
            .iter()
            .find(|s| {
                frame_of(s).is_some() && s.x > 64.0 && s.x < 400.0 && s.y > 200.0 && s.y < 315.0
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

        let w = KippfelsWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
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
            KippfelsWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }

    /// Spec ton AC-05: Anklinken und Einsammeln haben ihren Effekt, das
    /// Lösen bleibt stumm.
    #[test]
    fn ton_ac05_latching_and_collecting_play_their_cues() {
        use crate::sound::{self, Cue};
        use amigo_engine::amigo_input::action_map::ActionSnapshot;

        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.audio = AudioManager::new_silent("assets");
        sound::load(&mut ctx);
        let mut p = PlayerData::default();
        let mut w = KippfelsWorld::new();
        let grip = |w: &mut KippfelsWorld, ctx: &mut GameContext, p: &mut PlayerData| {
            ctx.actions.restore(&ActionSnapshot {
                pressed: vec![act::GRIP.to_string()],
                ..ActionSnapshot::default()
            });
            w.update(ctx, p);
            ctx.actions.restore(&ActionSnapshot::default());
        };
        let heard = |ctx: &GameContext, cue: Cue| ctx.audio.playing_count(cue.name());

        let (ax, ay) = w.anchors[0];
        w.px = ax;
        w.py = ay + 20.0;
        grip(&mut w, &mut ctx, &mut p);
        assert_eq!(w.latched, Some(0));
        assert_eq!(heard(&ctx, Cue::Latch), 1, "angeklinkt");
        for _ in 0..120 {
            w.update(&mut ctx, &mut p);
        }
        assert_eq!(w.mementos, 1, "das Memento am Anker ist eingesammelt");
        assert_eq!(heard(&ctx, Cue::Pickup), 1);
        // Am Anker angekommen löst sich der Faden; Amigo fällt wieder.
        assert_eq!(w.latched, None);
        grip(&mut w, &mut ctx, &mut p);
        assert_eq!(w.latched, Some(0));
        assert_eq!(heard(&ctx, Cue::Latch), 2, "wieder angeklinkt");
        grip(&mut w, &mut ctx, &mut p);
        assert_eq!(w.latched, None);
        assert_eq!(heard(&ctx, Cue::Latch), 2, "das Lösen bleibt stumm");
        assert_eq!(heard(&ctx, Cue::Pickup), 1, "das Memento zählt einmal");
    }
}
