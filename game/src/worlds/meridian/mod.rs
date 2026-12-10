use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::story::dialogue::DialogueRunner;
use crate::systems::localization::GameLocale;
use crate::ui::dialogue_ui;
use crate::ui::hud::draw_hud;
use crate::worlds::{
    draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER,
};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

// ---------------------------------------------------------------------------
// Meridian – Die Stadt zwischen den Fäden (Hub/RPG)
// ---------------------------------------------------------------------------

/// Feldgröße in Pixeln (ADR-002; Spec: docs/specs/meridian-sprites.md).
const TILE_SIZE: f32 = 32.0;
const PLAYER_SPEED: f32 = 5.0 * TILE_SIZE;
/// Halbe Kantenlänge von Amigos Kollisionsbox.
const PLAYER_HALF: f32 = 10.0;
/// Umkreis, in dem Amigo eine Figur ansprechen kann.
const INTERACT_DIST: f32 = 1.5 * TILE_SIZE;
/// Höhe und Breite der Figuren-Sprites; die Füße stehen `FEET` unter dem Mittelpunkt.
const FIGURE: f32 = 64.0;
const FEET: f32 = 10.0;

/// Name der Level-Datei unter `assets/levels/` (ADR-003).
pub const LEVEL_NAME: &str = "meridian";
/// Die Level-Datei, eingebettet für Tests und als Rückfall ohne Platte.
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/meridian.amigo");
const LAYER_COBBLES: &str = "pflaster";
const LAYER_WALLS: &str = "mauer";
const LAYER_ROOFS: &str = "dach";
const ENTITY_START: &str = "player_spawn";
const ENTITY_FOUNTAIN: &str = "brunnen";
const ENTITY_PORTAL: &str = "portal";

/// Eine Figur der Stadt, wie sie aus dem Level entsteht.
struct NpcKind {
    /// Entity-Typ im Level.
    entity: &'static str,
    /// Locale-Key des Namens.
    name_key: &'static str,
    sprite: &'static str,
    /// Farbe des Rückfall-Rechtecks.
    color: (f32, f32, f32),
    /// Startknoten des Dialogs.
    dialogue: &'static str,
}

const NPC_KINDS: [NpcKind; 3] = [
    NpcKind {
        entity: "orin",
        name_key: "npc_orin",
        sprite: "meridian/orin",
        color: (0.3, 0.6, 0.9),
        dialogue: "orin_intro",
    },
    NpcKind {
        entity: "haendlerin",
        name_key: "npc_haendlerin",
        sprite: "meridian/haendlerin",
        color: (0.9, 0.7, 0.3),
        dialogue: "shop_intro",
    },
    NpcKind {
        entity: "waechter",
        name_key: "npc_waechter",
        sprite: "meridian/waechter",
        color: (0.7, 0.5, 0.9),
        dialogue: "loom_guard",
    },
];

/// Grundriss von Brunnen und Portal in Feldern (so groß wie ihre Sprites);
/// die Entity steht auf dem Feld der linken oberen Ecke.
const FOUNTAIN_SIZE: (u32, u32) = (4, 3);
const PORTAL_SIZE: (u32, u32) = (3, 3);

/// Kachelblatt für Spiel und Editor: ein Bild je Feld, Kachel-Nummer im
/// Level = Bild + 1. Bilder 0–2: Pflaster, 3–4: Mauer, 5: Dach.
const TILESET: &str = "meridian/tiles";
const FRAME_WALL: usize = 3;
const FRAME_ROOF: usize = 5;

/// Bild einer Kachel innerhalb ihrer Gruppe; Unbekanntes wird das erste.
fn variant(id: u16, first: u16, count: u16) -> usize {
    if (first..first + count).contains(&id) {
        (id - first) as usize
    } else {
        0
    }
}

/// Liegt das Feld im Grundriss, dessen linke obere Ecke `corner` ist?
fn in_footprint(corner: (u32, u32), size: (u32, u32), x: u32, y: u32) -> bool {
    (corner.0..corner.0 + size.0).contains(&x) && (corner.1..corner.1 + size.1).contains(&y)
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

/// Sprites von Meridian mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 7] = [
    ("amigo", 64, 64),
    (TILESET, 192, 32),
    ("meridian/brunnen", 128, 96),
    ("meridian/portal", 96, 96),
    ("meridian/orin", 64, 64),
    ("meridian/haendlerin", 64, 64),
    ("meridian/waechter", 64, 64),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

/// Ein NPC in Meridian.
struct Npc {
    /// Locale-Key des Namens über dem Kopf.
    name_key: &'static str,
    /// Sprite-Name unter `assets/sprites/`.
    sprite: &'static str,
    x: f32,
    y: f32,
    color: Color,
    dialogue_start: String,
}

pub struct MeridianWorld {
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    /// Kartengröße in Feldern.
    width: u32,
    height: u32,
    /// Amigos Position in Pixeln.
    player_x: f32,
    player_y: f32,
    speed: f32,
    /// Kamera-Position (Mitte).
    camera_x: f32,
    camera_y: f32,
    /// Einfache Tilemap: 0 = begehbar, 1 = solid.
    tiles: Vec<u8>,
    /// Pro Feld: Bild im Kachelblatt (Pflaster, Mauer oder Dach).
    ground: Vec<usize>,
    /// Linke obere Ecke von Brunnen und Loom-Portal in Feldern.
    fountain: (u32, u32),
    portal: (u32, u32),
    /// NPCs.
    npcs: Vec<Npc>,
    /// Dialogue system.
    dialogue: DialogueRunner,
    /// Ob wir gerade im Dialog sind.
    in_dialogue: bool,
    /// Der Loom-Wächter-Dialog hat den Aufbruch bestätigt (`PORTAL_FLAG`):
    /// sobald der Dialog endet, geht es zurück zum Loom.
    exit_after_dialogue: bool,
    /// Amigos Animation und Blickrichtung (nur Darstellung).
    anim: AnimPlayer,
    facing_left: bool,
}

impl Default for MeridianWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl MeridianWorld {
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht ein leerer Platz statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Meridian: eingebettetes Level unbrauchbar ({e}), leerer Platz");
                Self::empty_square()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbares Meridian bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE_SIZE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE_SIZE as u32
            ));
        }
        let (width, height) = (level.width, level.height);
        if width == 0 || height == 0 {
            return Err("Karte ohne Felder".into());
        }
        let cells = (width * height) as usize;
        let layer = |name: &str| {
            level
                .find_layer(name)
                .filter(|l| l.tiles.len() == cells)
                .map(|l| l.tiles.as_slice())
        };
        // Fest ist, was das Level als fest kennzeichnet (Spec feste-ebenen);
        // die Ebenen-Namen wählen nur noch das Bild.
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let solid = level.solid_grid();
        let (cobbles, walls, roofs) =
            (layer(LAYER_COBBLES), layer(LAYER_WALLS), layer(LAYER_ROOFS));
        let at = |ids: Option<&[u16]>, i: usize| ids.map_or(0, |l| l[i]);

        let point_of_one = |kind: &str| -> Result<(f32, f32), String> {
            match level.spawn_points(kind).as_slice() {
                [point] => Ok(*point),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let cell = |(x, y): (f32, f32)| {
            (
                ((x / TILE_SIZE).floor().max(0.0) as u32).min(width - 1),
                ((y / TILE_SIZE).floor().max(0.0) as u32).min(height - 1),
            )
        };
        let start = point_of_one(ENTITY_START)?;
        let mut npc_points = [(0.0, 0.0); NPC_KINDS.len()];
        for (point, kind) in npc_points.iter_mut().zip(&NPC_KINDS) {
            *point = point_of_one(kind.entity)?;
        }
        let fountain = cell(point_of_one(ENTITY_FOUNTAIN)?);
        let portal = cell(point_of_one(ENTITY_PORTAL)?);

        let ground = (0..cells)
            .map(|i| {
                if at(roofs, i) != 0 {
                    FRAME_ROOF
                } else if at(walls, i) != 0 {
                    FRAME_WALL + variant(at(walls, i), FRAME_WALL as u16 + 1, 2)
                } else {
                    variant(at(cobbles, i), 1, FRAME_WALL as u16)
                }
            })
            .collect();
        let tiles = (0..cells)
            .map(|i| {
                let (x, y) = (i as u32 % width, i as u32 / width);
                u8::from(
                    solid[i]
                        || in_footprint(fountain, FOUNTAIN_SIZE, x, y)
                        || in_footprint(portal, PORTAL_SIZE, x, y),
                )
            })
            .collect();
        let mut world = Self::assemble(
            (width, height),
            tiles,
            ground,
            start,
            npc_points,
            fountain,
            portal,
        );
        world.extra = extra_layers(level, &["pflaster", "mauer", "dach"]);
        Ok(world)
    }

    /// Ein ummauerter Platz mit Brunnen, Portal und den drei Figuren: nur
    /// der Rückfall von `new`.
    fn empty_square() -> Self {
        let (width, height) = (20u32, 12u32);
        let (fountain, portal) = ((8, 2), (16, 5));
        let cells = (0..width * height).map(|i| (i % width, i / width));
        let border = |x: u32, y: u32| x == 0 || y == 0 || x == width - 1 || y == height - 1;
        let ground = cells
            .clone()
            .map(|(x, y)| if border(x, y) { FRAME_WALL } else { 0 })
            .collect();
        let tiles = cells
            .map(|(x, y)| {
                u8::from(
                    border(x, y)
                        || in_footprint(fountain, FOUNTAIN_SIZE, x, y)
                        || in_footprint(portal, PORTAL_SIZE, x, y),
                )
            })
            .collect();
        let at = |x: f32, y: f32| (x * TILE_SIZE, y * TILE_SIZE);
        Self::assemble(
            (width, height),
            tiles,
            ground,
            at(10.0, 9.0),
            [at(4.0, 8.0), (at(7.0, 8.0)), at(15.0, 6.0)],
            fountain,
            portal,
        )
    }

    fn assemble(
        (width, height): (u32, u32),
        tiles: Vec<u8>,
        ground: Vec<usize>,
        start: (f32, f32),
        npc_points: [(f32, f32); NPC_KINDS.len()],
        fountain: (u32, u32),
        portal: (u32, u32),
    ) -> Self {
        let npcs = NPC_KINDS
            .iter()
            .zip(npc_points)
            .map(|(kind, (x, y))| Npc {
                name_key: kind.name_key,
                sprite: kind.sprite,
                x,
                y,
                color: Color::new(kind.color.0, kind.color.1, kind.color.2, 1.0),
                dialogue_start: kind.dialogue.into(),
            })
            .collect();

        let mut dialogue = DialogueRunner::new();
        dialogue.load_from_str(MERIDIAN_DIALOGUES);

        Self {
            extra: Vec::new(),
            width,
            height,
            player_x: start.0,
            player_y: start.1,
            speed: PLAYER_SPEED,
            camera_x: start.0,
            camera_y: start.1,
            tiles,
            ground,
            fountain,
            portal,
            npcs,
            dialogue,
            in_dialogue: false,
            exit_after_dialogue: false,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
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
            Err(e) => eprintln!("Meridian: Level nicht übernommen ({e})"),
        }
    }

    /// Steht Amigo am Loom-Portal? Links davor oder daneben, auf Höhe
    /// seines Grundrisses.
    fn at_portal(&self) -> bool {
        let (px, py) = (self.portal.0 as f32, self.portal.1 as f32);
        self.player_x > (px - 1.0) * TILE_SIZE
            && (py..py + PORTAL_SIZE.1 as f32).contains(&(self.player_y / TILE_SIZE))
    }

    #[cfg(test)]
    fn is_solid(&self, x: f32, y: f32) -> bool {
        self.solid_cell(
            (x / TILE_SIZE).floor() as i32,
            (y / TILE_SIZE).floor() as i32,
        )
    }

    /// Ist das Feld fest? Außerhalb der Karte ist alles fest.
    fn solid_cell(&self, tx: i32, ty: i32) -> bool {
        if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
            return true;
        }
        self.tiles[(ty as u32 * self.width + tx as u32) as usize] != 0
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        // Kachel-Kollision der Engine: erst x, dann y an der neuen Stelle.
        // (Früher prüfte Meridian beide Achsen von der alten Position aus;
        // schräg in eine Hausecke gelaufen, stand Amigo dann in der Mauer.)
        let half = (PLAYER_HALF, PLAYER_HALF);
        let moved = move_box((x, y), (dx, dy), half, TILE_SIZE as u32, |c, r| {
            self.solid_cell(c, r)
        });
        (moved.x, moved.y)
    }

    fn nearest_npc(&self) -> Option<usize> {
        let interact_dist = INTERACT_DIST;
        self.npcs
            .iter()
            .enumerate()
            .filter(|(_, npc)| {
                let dx = npc.x - self.player_x;
                let dy = npc.y - self.player_y;
                (dx * dx + dy * dy).sqrt() < interact_dist
            })
            .min_by(|(_, a), (_, b)| {
                let da = (a.x - self.player_x).powi(2) + (a.y - self.player_y).powi(2);
                let db = (b.x - self.player_x).powi(2) + (b.y - self.player_y).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }
}

impl MeridianWorld {
    /// Amigo in die Richtung (dx, dy) bewegen, Animation und Kamera
    /// nachführen. Ohne Tastatur, damit es testbar ist.
    fn walk(&mut self, mut dx: f32, mut dy: f32) {
        let dt = crate::TICK_DT;
        // Diagonal normalisieren
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            dx /= len;
            dy /= len;
        }
        if dx != 0.0 {
            self.facing_left = dx < 0.0;
        }
        self.set_anim(if len > 0.0 { ANIM_LAUF } else { ANIM_STAND });

        let (nx, ny) = self.try_move(
            self.player_x,
            self.player_y,
            dx * self.speed * dt,
            dy * self.speed * dt,
        );
        self.player_x = nx;
        self.player_y = ny;

        // Kamera sanft folgen
        let lerp = 5.0 * dt;
        self.camera_x += (self.player_x - self.camera_x) * lerp;
        self.camera_y += (self.player_y - self.camera_y) * lerp;
    }

    fn set_anim(&mut self, want: &str) {
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
    }

    /// Linke obere Ecke des Bildausschnitts in Weltpixeln. Der Bildrand
    /// bleibt in der Karte; der Kamerapunkt liegt an der Bildmitte.
    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (
            self.width as f32 * TILE_SIZE,
            self.height as f32 * TILE_SIZE,
        );
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }
}

impl World for MeridianWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[
            ENTITY_START,
            NPC_KINDS[0].entity,
            NPC_KINDS[1].entity,
            NPC_KINDS[2].entity,
            ENTITY_FOUNTAIN,
            ENTITY_PORTAL,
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
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        self.anim.advance(ctx.assets.animations());

        // Dialog-Input hat Priorität
        if self.in_dialogue {
            self.set_anim(ANIM_STAND);
            dialogue_ui::handle_dialogue_input(ctx, &mut self.dialogue, player);

            // Effekte anwenden. Bezahlbarkeit wird bereits an der Choice
            // geprüft (`cost`-Feld) – ein Erfolgs-Knoten ist also nur
            // erreichbar, wenn das Gold da war.
            let (flags, items, gold) = self.dialogue.drain_effects();
            for flag in flags {
                if flag == PORTAL_FLAG {
                    self.exit_after_dialogue = true;
                }
                player.set_flag(&flag);
            }
            for item in items {
                player.inventory.add(&item, 1);
            }
            if gold > 0 {
                player.gold += gold as u32;
            } else if gold < 0 {
                player.gold = player.gold.saturating_sub((-gold) as u32);
            }

            if !self.dialogue.is_active() {
                self.in_dialogue = false;
                if std::mem::take(&mut self.exit_after_dialogue) {
                    return WorldAction::ExitToLoom;
                }
            }

            // Typewriter updaten
            self.dialogue.update_typewriter(dt);
            return WorldAction::Continue;
        }

        // ESC → zurück zum Loom
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }

        // Bewegung
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        if input::held(ctx, act::LEFT) {
            dx -= 1.0;
        }
        if input::held(ctx, act::RIGHT) {
            dx += 1.0;
        }
        if input::held(ctx, act::UP) {
            dy -= 1.0;
        }
        if input::held(ctx, act::DOWN) {
            dy += 1.0;
        }

        self.walk(dx, dy);

        // NPC-Interaktion. Der Interaktionsradius des Loom-Wächters überlappt
        // mit den Portal-Tiles – derselbe Tastendruck darf nicht erst den
        // Dialog starten und dann sofort das Portal auslösen.
        let interact = input::pressed(ctx, act::ACTION) || input::pressed(ctx, act::CONFIRM);
        if interact {
            if let Some(npc_idx) = self.nearest_npc() {
                let start = self.npcs[npc_idx].dialogue_start.clone();
                self.dialogue.start(&start);
                self.in_dialogue = true;
                player.worlds_visited.insert("meridian".into());
                return WorldAction::Continue;
            }
        }

        // Loom-Portal Check (rechte Seite der Map)
        if interact && self.at_portal() {
            return WorldAction::ExitToLoom;
        }

        // Mark als besucht
        player.worlds_visited.insert("meridian".into());

        WorldAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();

        // Hintergrund
        ctx.draw_rect(crate::view_rect(), Color::new(0.12, 0.10, 0.08, 1.0));

        // Felder zeichnen
        for ty in 0..self.height {
            for tx in 0..self.width {
                let px = tx as f32 * TILE_SIZE - cam_x;
                let py = ty as f32 * TILE_SIZE - cam_y;

                // Nur sichtbare Felder zeichnen
                if !(crate::VIEW_LEFT - TILE_SIZE..=crate::VIEW_RIGHT).contains(&px)
                    || !(crate::VIEW_TOP - TILE_SIZE..=crate::VIEW_BOTTOM).contains(&py)
                {
                    continue;
                }
                let rect = Rect::new(px, py, TILE_SIZE, TILE_SIZE);
                let frame = self.ground[(ty * self.width + tx) as usize];
                tile_or(ctx, frame, px, py, |ctx| {
                    if frame == FRAME_ROOF {
                        ctx.draw_rect(rect, Color::new(0.2, 0.25, 0.35, 1.0));
                    } else if frame >= FRAME_WALL {
                        ctx.draw_rect(rect, Color::new(0.25, 0.20, 0.18, 1.0));
                    } else {
                        // Pflaster, auch unter Brunnen und Portal.
                        ctx.draw_rect(rect, Color::new(0.18, 0.15, 0.12, 1.0));
                        ctx.draw_rect(
                            Rect::new(px, py, TILE_SIZE, 1.0),
                            Color::new(0.22, 0.18, 0.15, 0.3),
                        );
                        ctx.draw_rect(
                            Rect::new(px, py, 1.0, TILE_SIZE),
                            Color::new(0.22, 0.18, 0.15, 0.3),
                        );
                    }
                });
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE_SIZE, TILESET, (cam_x, cam_y));

        // Brunnen und Loom-Portal: je ein Sprite über ihren Feldbereich
        for (corner, size, name, color) in [
            (
                self.fountain,
                FOUNTAIN_SIZE,
                "meridian/brunnen",
                Color::new(0.25, 0.20, 0.18, 1.0),
            ),
            (
                self.portal,
                PORTAL_SIZE,
                "meridian/portal",
                Color::new(0.3, 0.2, 0.5, 0.8),
            ),
        ] {
            let x = corner.0 as f32 * TILE_SIZE - cam_x;
            let y = corner.1 as f32 * TILE_SIZE - cam_y;
            let w = size.0 as f32 * TILE_SIZE;
            let h = size.1 as f32 * TILE_SIZE;
            if x + w < crate::VIEW_LEFT || x > crate::VIEW_RIGHT {
                continue;
            }
            sprite_or(ctx, name, x, y, false, |ctx| {
                ctx.draw_rect(Rect::new(x, y, w, h), color);
            });
        }

        // Figuren und Amigo, nach der Fußlinie sortiert: `None` ist Amigo.
        let mut figures: Vec<(f32, Option<usize>)> = self
            .npcs
            .iter()
            .enumerate()
            .map(|(i, npc)| (npc.y, Some(i)))
            .collect();
        figures.push((self.player_y, None));
        figures.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (centre_y, figure) in figures {
            let (wx, name, flip, fallback) = match figure {
                Some(i) => {
                    let npc = &self.npcs[i];
                    (npc.x, npc.sprite, self.player_x < npc.x, npc.color)
                }
                None => (
                    self.player_x,
                    "amigo",
                    self.facing_left,
                    Color::new(0.9, 0.85, 0.7, 1.0),
                ),
            };
            let sx = wx - cam_x;
            let sy = centre_y - cam_y;
            if !(crate::VIEW_LEFT - FIGURE..=crate::VIEW_RIGHT + FIGURE).contains(&sx)
                || !(crate::VIEW_TOP - FIGURE..=crate::VIEW_BOTTOM + FIGURE).contains(&sy)
            {
                continue;
            }
            let pos = RenderVec2::new(sx - FIGURE / 2.0, sy + FEET - FIGURE);
            let before = ctx.sprites.len();
            if figure.is_none() {
                ctx.draw_animated_ex(name, &self.anim, pos, |s| s.flip_x = flip);
            }
            if ctx.sprites.len() == before {
                ctx.draw_frame_ex(name, 0, pos, |s| s.flip_x = flip);
            }
            if ctx.sprites.len() == before {
                ctx.draw_rect(
                    Rect::new(
                        sx - PLAYER_HALF,
                        sy - PLAYER_HALF,
                        PLAYER_HALF * 2.0,
                        PLAYER_HALF * 2.0,
                    ),
                    fallback,
                );
            }
            // Name über dem Kopf
            // (nicht, wenn er in die HUD-Zeilen am oberen Rand ragen würde)
            let label_y = sy + FEET - FIGURE - 10.0;
            if let Some(i) = figure.filter(|_| label_y >= crate::VIEW_TOP + 32.0) {
                let label = locale.get(self.npcs[i].name_key);
                ctx.draw_text(
                    &label,
                    sx - label.chars().count() as f32 * 3.0,
                    label_y,
                    Color::new(0.85, 0.85, 0.85, 0.9),
                );
            }
        }

        // Interaktions-Hinweis
        if !self.in_dialogue {
            if let Some(npc_idx) = self.nearest_npc() {
                let npc = &self.npcs[npc_idx];
                let sx = npc.x - cam_x;
                let sy = npc.y - cam_y;
                ctx.draw_text(
                    &locale.get("interact_prompt"),
                    sx - 9.0,
                    sy + FEET - FIGURE - 21.0,
                    Color::new(1.0, 0.9, 0.4, 1.0),
                );
            }
        }

        // Die Karte füllt das ganze Bild: dunkle Streifen halten die Schrift
        // oben und unten lesbar.
        let strip = Color::new(0.0, 0.0, 0.0, 0.6);
        ctx.draw_rect(
            Rect::new(crate::VIEW_LEFT, crate::VIEW_TOP, crate::SCREEN_W, 32.0),
            strip,
        );
        if !self.in_dialogue {
            ctx.draw_rect(
                Rect::new(
                    crate::VIEW_LEFT,
                    crate::VIEW_BOTTOM - 20.0,
                    crate::SCREEN_W,
                    20.0,
                ),
                strip,
            );
        }

        // HUD
        draw_hud(ctx, player, "meridian", &Genre::Hub, locale);

        // Dialogue-Box (über allem)
        if self.in_dialogue {
            dialogue_ui::draw_dialogue_box(ctx, &self.dialogue, player, locale);
        }

        // Controls-Hinweis wenn kein Dialog aktiv
        if !self.in_dialogue {
            ctx.draw_text(
                &locale.get("meridian_controls"),
                crate::HINT_X,
                crate::HINT_Y,
                Color::new(0.4, 0.4, 0.4, 0.6),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Eingebettete Dialoge für Meridian
// ---------------------------------------------------------------------------

/// Flag, mit dem der Loom-Wächter-Dialog den Aufbruch zum Loom bestätigt
/// (siehe `loom_guard` in `MERIDIAN_DIALOGUES`).
pub const PORTAL_FLAG: &str = "used_loom_portal";

/// Eingebettete Dialogdaten des Hubs. `pub`, damit die Konsistenztests
/// (tests/consistency.rs) Knoten-IDs, Kosten und Item-/Flag-Referenzen
/// gegen die RON-Assets prüfen können.
pub const MERIDIAN_DIALOGUES: &str = r#"(
    dialogues: [
        (
            id: "orin_intro",
            speaker: "npc_orin",
            text: "Amigo! Gut, dass du da bist. Die Fäden... sie werden dünner.",
            choices: [],
            next: Some("orin_explain"),
        ),
        (
            id: "orin_explain",
            speaker: "npc_orin",
            text: "Das Loom zeigt dir die Welten. Jede hat ihren eigenen Rhythmus, ihre eigene Gefahr.",
            choices: [
                (
                    text: "Was ist mit meinem Arm?",
                    next_node: Some("orin_arm"),
                ),
                (
                    text: "Welche Welt zuerst?",
                    next_node: Some("orin_advice"),
                ),
            ],
        ),
        (
            id: "orin_arm",
            speaker: "npc_orin",
            text: "Dein Arm... er wächst. Mit jeder Welt die du durchquerst. Sei vorsichtig – der Faden gibt, aber er nimmt auch.",
            choices: [],
            next: Some("orin_farewell"),
            sets_flag: Some("talked_about_arm"),
        ),
        (
            id: "orin_advice",
            speaker: "npc_orin",
            text: "Kippfels ist nah und die Schwerkraft dort... flexibel. Oder Rostgarten – aber du brauchst einen Gravitit-Kristall dafür.",
            choices: [],
            next: Some("orin_farewell"),
        ),
        (
            id: "orin_farewell",
            speaker: "npc_orin",
            text: "Geh. Und komm zurück, wenn du Antworten brauchst.",
            choices: [],
        ),
        (
            id: "shop_intro",
            speaker: "npc_haendlerin",
            text: "Willkommen! Ich habe Waren aus allen Welten. Was brauchst du?",
            choices: [
                (
                    text: "Was hast du?",
                    next_node: Some("shop_browse"),
                ),
                (
                    text: "Nichts, danke.",
                    next_node: None,
                ),
            ],
        ),
        (
            id: "shop_browse",
            speaker: "npc_haendlerin",
            text: "Heiltränke für 10 Gold, oder seltene Karten der Welten. Komm wieder wenn du mehr Gold hast!",
            choices: [
                (
                    text: "Heiltrank kaufen (10G)",
                    next_node: Some("shop_buy_potion"),
                    cost: 10,
                ),
                (
                    text: "Vielleicht später.",
                    next_node: None,
                ),
            ],
        ),
        (
            id: "shop_buy_potion",
            speaker: "npc_haendlerin",
            text: "Hier, ein frischer Heiltrank! Pass auf dich auf da draußen.",
            choices: [],
            gives_item: Some("health_potion"),
            gold_change: -10,
        ),
        (
            id: "loom_guard",
            speaker: "npc_waechter",
            text: "Das Loom-Portal. Es bringt dich zur Weltkarte zurück. Bist du bereit zu gehen?",
            choices: [
                (
                    text: "Ja, zurück zum Loom.",
                    next_node: Some("loom_guard_exit"),
                    sets_flag: Some("used_loom_portal"),
                ),
                (
                    text: "Noch nicht.",
                    next_node: None,
                ),
            ],
        ),
        (
            id: "loom_guard_exit",
            speaker: "npc_waechter",
            text: "Mögen die Fäden dich sicher führen.",
            choices: [],
        ),
    ],
)"#;

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const TEX0: u32 = 700;
    /// Bilder im Kachelblatt.
    const TILE_FRAMES: usize = 6;

    // Die frühere Stadt, nur noch als Vergleich für die Level-Datei.
    const MAP_W: u32 = 30;
    const MAP_H: u32 = 17;
    /// Gebäude als Feldbereiche (x0, x1, y0, y1), obere Grenze ausgeschlossen.
    const HOUSE: (u32, u32, u32, u32) = (3, 8, 3, 6);
    const FOUNTAIN: (u32, u32, u32, u32) = (13, 17, 7, 10);
    const PORTAL: (u32, u32, u32, u32) = (26, 29, 7, 10);

    fn in_area(area: (u32, u32, u32, u32), x: u32, y: u32) -> bool {
        (area.0..area.1).contains(&x) && (area.2..area.3).contains(&y)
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

    fn draw_list(w: &MeridianWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    /// Stellt Amigo auf einen Punkt (in Feldern) und die Kamera direkt dazu.
    fn stand(w: &mut MeridianWorld, c: f32, r: f32) {
        w.player_x = c * TILE_SIZE;
        w.player_y = r * TILE_SIZE;
        w.camera_x = w.player_x;
        w.camera_y = w.player_y;
    }

    #[test]
    fn ac01_fields_are_32_pixels_and_everything_keeps_its_field() {
        assert_eq!(TILE_SIZE, 32.0);
        assert_eq!(PLAYER_SPEED / TILE_SIZE, 5.0);
        assert_eq!(INTERACT_DIST / TILE_SIZE, 1.5);
        assert_eq!(PLAYER_HALF / TILE_SIZE, 5.0 / 16.0);
        let w = MeridianWorld::new();
        let at = |i: usize| (w.npcs[i].x / TILE_SIZE, w.npcs[i].y / TILE_SIZE);
        assert_eq!(
            (at(0), at(1), at(2)),
            ((9.0, 4.0), (14.0, 12.0), (25.0, 8.0))
        );
        assert_eq!(
            (w.player_x / TILE_SIZE, w.player_y / TILE_SIZE),
            (15.0, 14.0)
        );
        // Gebäude sind fest, der Platz davor ist frei.
        assert!(w.is_solid(5.5 * TILE_SIZE, 4.5 * TILE_SIZE));
        assert!(w.is_solid(15.0 * TILE_SIZE, 8.5 * TILE_SIZE));
        assert!(w.is_solid(27.5 * TILE_SIZE, 8.5 * TILE_SIZE));
        assert!(!w.is_solid(15.0 * TILE_SIZE, 12.0 * TILE_SIZE));
        // Aus 1,4 Feldern Abstand ist die Händlerin ansprechbar, aus 1,6 nicht.
        let mut w = MeridianWorld::new();
        stand(&mut w, 14.0, 13.4);
        assert_eq!(w.nearest_npc(), Some(1));
        stand(&mut w, 14.0, 13.6);
        assert_eq!(w.nearest_npc(), None);
    }

    #[test]
    fn ac02_camera_never_shows_anything_outside_the_map() {
        for (c, r) in [
            (1.5, 1.5),
            (28.5, 1.5),
            (1.5, 15.5),
            (28.5, 15.5),
            (15.0, 12.0),
        ] {
            let mut w = MeridianWorld::new();
            w.player_x = c * TILE_SIZE;
            w.player_y = r * TILE_SIZE;
            for _ in 0..240 {
                w.walk(0.0, 0.0);
            }
            let (ox, oy) = w.camera_origin();
            let (mw, mh) = (w.width as f32 * TILE_SIZE, w.height as f32 * TILE_SIZE);
            assert!(ox + crate::VIEW_LEFT >= 0.0 && ox + crate::VIEW_RIGHT <= mw);
            assert!(oy + crate::VIEW_TOP >= 0.0 && oy + crate::VIEW_BOTTOM <= mh);
            let (sx, sy) = (w.player_x - ox, w.player_y - oy);
            assert!(
                (crate::VIEW_LEFT..=crate::VIEW_RIGHT).contains(&sx),
                "({c},{r})"
            );
            assert!(
                (crate::VIEW_TOP..=crate::VIEW_BOTTOM).contains(&sy),
                "({c},{r})"
            );
        }
    }

    #[test]
    fn ac03_sprites_when_loaded_rectangles_otherwise() {
        let ctx = ctx_with_sprites();
        // Vom Platz unter dem Brunnen aus: Brunnen, Händlerin, Orin, Dach.
        let mut w = MeridianWorld::new();
        stand(&mut w, 12.0, 9.0);
        let list = draw_list(&w, &ctx);
        let cobbles = tiles_of(&list, 0..FRAME_WALL);
        assert!(cobbles > 150, "{cobbles} Pflasterfelder");
        assert_eq!(tiles_of(&list, FRAME_ROOF..TILE_FRAMES), 15);
        let (ox, oy) = w.camera_origin();
        let fountain = all(&list, "meridian/brunnen");
        assert_eq!(fountain.len(), 1);
        assert_eq!(
            (fountain[0].x + ox, fountain[0].y + oy),
            (13.0 * TILE_SIZE, 7.0 * TILE_SIZE)
        );
        assert_eq!((fountain[0].width, fountain[0].height), (128.0, 96.0));
        assert_eq!(all(&list, "meridian/orin").len(), 1);
        assert_eq!(all(&list, "meridian/haendlerin").len(), 1);
        assert_eq!(all(&list, "amigo").len(), 1);

        // Am rechten Rand: Portal, Wächter, Stadtmauer.
        stand(&mut w, 24.0, 9.0);
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let portal = all(&list, "meridian/portal");
        assert_eq!(portal.len(), 1);
        assert_eq!(
            (portal[0].x + ox, portal[0].y + oy),
            (26.0 * TILE_SIZE, 7.0 * TILE_SIZE)
        );
        assert_eq!(all(&list, "meridian/waechter").len(), 1);
        let walls = tiles_of(&list, FRAME_WALL..FRAME_ROOF);
        assert!(walls >= 10, "{walls} Mauerfelder");

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 150, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac04_animation_and_mirroring_follow_the_movement() {
        let mut w = MeridianWorld::new();
        w.walk(0.0, 0.0);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        let x0 = w.player_x;
        w.walk(1.0, 0.0);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        assert!(!w.facing_left);
        assert!((w.player_x - x0 - PLAYER_SPEED * crate::TICK_DT).abs() < 1e-3);
        w.walk(-1.0, 0.0);
        assert!(w.facing_left);
        w.walk(0.0, 0.0);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        assert!(w.facing_left, "die Blickrichtung bleibt");
        let ctx = ctx_with_sprites();
        assert!(all(&draw_list(&w, &ctx), "amigo")[0].flip_x);
    }

    #[test]
    fn ac05_figures_are_64_high_sorted_by_feet_and_look_at_amigo() {
        let ctx = ctx_with_sprites();
        let index = |list: &[SpriteInstance], name: &str| {
            list.iter().position(|s| s.texture_id == tex(name)).unwrap()
        };
        // Die Händlerin steht auf (14, 12). Amigo rechts unter ihr …
        let mut w = MeridianWorld::new();
        stand(&mut w, 15.0, 13.0);
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let (a, n) = (index(&list, "amigo"), index(&list, "meridian/haendlerin"));
        assert!(a > n, "Amigo steht weiter unten und verdeckt sie");
        assert!(!list[n].flip_x, "sie schaut nach rechts zu ihm");
        for (s, x, y) in [
            (&list[a], w.player_x, w.player_y),
            (&list[n], w.npcs[1].x, w.npcs[1].y),
        ] {
            assert_eq!((s.width, s.height), (64.0, 64.0));
            assert!((s.y + s.height - (y + FEET - oy)).abs() < 0.01);
            assert!((s.x + s.width / 2.0 - (x - ox)).abs() < 0.01);
        }
        // … und links über ihr.
        stand(&mut w, 13.0, 11.0);
        let list = draw_list(&w, &ctx);
        let (a, n) = (index(&list, "amigo"), index(&list, "meridian/haendlerin"));
        assert!(a < n, "sie steht weiter unten und verdeckt ihn");
        assert!(list[n].flip_x, "sie schaut nach links zu ihm");
    }

    // --- Level aus der .amigo-Datei (Spec meridian-level-daten) ---------------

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
        assert_eq!((l.width, l.height, l.tile_size), (30, 17, 32));
        for layer in [LAYER_COBBLES, LAYER_WALLS, LAYER_ROOFS] {
            assert!(l.find_layer(layer).is_some(), "Ebene {layer}");
        }
        let kinds = [ENTITY_START, ENTITY_FOUNTAIN, ENTITY_PORTAL]
            .into_iter()
            .chain(NPC_KINDS.iter().map(|k| k.entity));
        for kind in kinds {
            assert_eq!(l.spawn_points(kind).len(), 1, "{kind}");
        }
        assert_eq!(l.entities.len(), 6);
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_town() {
        let mut w = MeridianWorld::new();
        assert_eq!((w.width, w.height), (MAP_W, MAP_H));
        assert_eq!((w.fountain, w.portal), ((13, 7), (26, 7)));
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let border = x == 0 || y == 0 || x == MAP_W - 1 || y == MAP_H - 1;
                let want = border
                    || in_area(HOUSE, x, y)
                    || in_area(FOUNTAIN, x, y)
                    || in_area(PORTAL, x, y);
                let centre = ((x as f32 + 0.5) * TILE_SIZE, (y as f32 + 0.5) * TILE_SIZE);
                assert_eq!(w.is_solid(centre.0, centre.1), want, "Feld ({x},{y})");
            }
        }
        let names: Vec<&str> = w.npcs.iter().map(|n| n.name_key).collect();
        assert_eq!(names, ["npc_orin", "npc_haendlerin", "npc_waechter"]);
        let starts: Vec<&str> = w.npcs.iter().map(|n| n.dialogue_start.as_str()).collect();
        assert_eq!(starts, ["orin_intro", "shop_intro", "loom_guard"]);
        // Das Portal löst an derselben Stelle aus wie zuvor: rechts von
        // Spalte 25, auf den Reihen 7 bis 9.
        for (c, r, want) in [
            (25.5, 8.0, true),
            (25.0, 8.0, false),
            (25.5, 6.9, false),
            (25.5, 7.0, true),
            (25.5, 9.9, true),
            (25.5, 10.0, false),
        ] {
            stand(&mut w, c, r);
            assert_eq!(w.at_portal(), want, "({c},{r})");
        }
    }

    #[test]
    fn level_ac03_frames_come_from_the_layers() {
        let l = level();
        let ctx = ctx_with_sprites();
        let mut w = MeridianWorld::new();
        let (mut cobbles, mut walls, mut roofs) = (0, 0, 0);
        for (c, r) in [(8.0, 6.0), (22.0, 10.0)] {
            stand(&mut w, c, r);
            let list = draw_list(&w, &ctx);
            let (ox, oy) = w.camera_origin();
            for s in &list {
                let Some(frame) = frame_of(s) else { continue };
                let x = ((s.x + ox) / TILE_SIZE).round() as u32;
                let y = ((s.y + oy) / TILE_SIZE).round() as u32;
                let (layer, count) = if frame == FRAME_ROOF {
                    (LAYER_ROOFS, &mut roofs)
                } else if frame >= FRAME_WALL {
                    (LAYER_WALLS, &mut walls)
                } else {
                    (LAYER_COBBLES, &mut cobbles)
                };
                assert_eq!(
                    l.tile_at_layer(layer, x, y) as usize,
                    frame + 1,
                    "{layer} ({x},{y})"
                );
                *count += 1;
            }
        }
        assert!(cobbles > 150 && walls >= 10 && roofs == 15);
        // Unter dem Brunnen liegt Pflaster.
        stand(&mut w, 12.0, 9.0);
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        assert!(list
            .iter()
            .any(|s| frame_of(s).is_some_and(|f| f < FRAME_WALL)
                && (s.x + ox, s.y + oy) == (14.0 * TILE_SIZE, 8.0 * TILE_SIZE)));
    }

    #[test]
    fn level_ac04_unusable_levels_are_rejected_with_a_reason() {
        let reason =
            |l: Result<LoadedLevel, String>| match l.and_then(|l| MeridianWorld::from_level(&l)) {
                Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
                Err(e) => e,
            };
        for kind in [
            "player_spawn",
            "orin",
            "haendlerin",
            "waechter",
            "brunnen",
            "portal",
        ] {
            let quoted = format!("\"{kind}\"");
            assert!(
                reason(changed(&quoted, "\"niemand\"")).contains(kind),
                "{kind}"
            );
        }
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        // Ohne Kennzeichen an Mauer und Dach gibt es keine feste Ebene mehr.
        let unflagged = load_level_from_str(&LEVEL_SOURCE.replace("solid: true", "solid: false"));
        assert!(reason(unflagged).contains("feste Ebene"));
    }

    #[test]
    fn level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("meridian-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("meridian.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);
        let house = (5.5 * TILE_SIZE, 4.5 * TILE_SIZE);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = MeridianWorld::new();
        w.init(&mut ctx);
        assert!(w.is_solid(house.0, house.1));

        // Mit Datei (Orins Haus ist abgerissen): die Datei gilt, ein
        // laufender Dialog endet.
        assert_eq!(LEVEL_SOURCE.matches(" 6,").count(), 15, "15 Dachfelder");
        std::fs::write(&file, LEVEL_SOURCE.replace(" 6,", " 0,")).expect("Level schreiben");
        w.dialogue.start("orin_intro");
        w.in_dialogue = true;
        w.init(&mut ctx);
        assert!(!w.is_solid(house.0, house.1));
        assert!(!w.in_dialogue && !w.dialogue.is_active());

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        w.reload_from_disk(&ctx);
        assert!(!w.is_solid(house.0, house.1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Fehlerfall: Schräg in eine Hausecke gelaufen, prüfte `try_move` beide
    /// Achsen von der alten Position aus. Jede für sich war frei, zusammen
    /// stand Amigo in der Mauer.
    #[test]
    fn walking_diagonally_into_a_house_corner_does_not_end_inside_the_wall() {
        let mut w = MeridianWorld::new();
        // Rechte untere Ecke von Orins Haus: Feld (7, 5), Pixel (256, 192).
        let (corner_x, corner_y) = (8.0 * TILE_SIZE, 6.0 * TILE_SIZE);
        w.player_x = corner_x + PLAYER_HALF + 1.5;
        w.player_y = corner_y + PLAYER_HALF + 1.5;
        assert!(!w.is_solid(w.player_x - PLAYER_HALF, w.player_y - PLAYER_HALF));
        for tick in 0..30 {
            w.walk(-1.0, -1.0);
            assert!(
                !w.is_solid(w.player_x - PLAYER_HALF, w.player_y - PLAYER_HALF),
                "Tick {tick}: Amigos Ecke steckt im Haus ({}, {})",
                w.player_x,
                w.player_y
            );
        }
        // Er gleitet an der Hauswand entlang weiter nach links.
        assert!(w.player_x < corner_x, "x = {}", w.player_x);
        assert!(w.player_y > corner_y + PLAYER_HALF, "y = {}", w.player_y);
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
            let w = MeridianWorld::from_level(l).expect("gültiges Level");
            w.solid_cell(c, r)
        };
        let (a, b) = ((0, 0), (15, 12));
        // Ausgeliefert: A ist fest, B frei.
        let l = level();
        assert!(wall(&l, a) && !wall(&l, b));
        // AC-03: Eine andere Ebene wird fest, ihr Feld B blockiert.
        let l = level_with_solid(&["mauer", "dach", "pflaster"]);
        assert!(wall(&l, a) && wall(&l, b));
        // AC-04: Die frühere Wand-Ebene ist nicht mehr fest. Wo nur sie eine
        // Kachel hat, blockiert nichts.
        let mut l = level_with_solid(&["pflaster"]);
        let i = (a.1 * l.width as i32 + a.0) as usize;
        for layer in l.layers.iter_mut().filter(|x| x.name == "pflaster") {
            layer.tiles[i] = 0;
        }
        assert!(!wall(&l, a) && wall(&l, b));
    }

    #[test]
    fn feste_ebenen_ac05_a_level_without_a_solid_layer_is_rejected() {
        match MeridianWorld::from_level(&level_with_solid(&[])) {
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
        let plain = MeridianWorld::from_level(&level()).expect("gültiges Level");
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
            ((x + ox) / TILE_SIZE).round() as usize,
            ((y + oy) / TILE_SIZE).round() as usize,
        );
        let at = |list: &[SpriteInstance]| -> Vec<usize> {
            (0..list.len())
                .filter(|&i| frame_of(&list[i]).is_some() && (list[i].x, list[i].y) == (x, y))
                .collect()
        };

        let w = MeridianWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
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
        assert_eq!(
            (list[fence].width, list[fence].height),
            (TILE_SIZE, TILE_SIZE)
        );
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
            MeridianWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }
}
