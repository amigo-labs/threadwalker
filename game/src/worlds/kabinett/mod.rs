// Welt 4: Das Kabinett – Die Schubladen der Vergessenen (Dungeon Crawler)
//
// Kern-Mechanik: Top-down Crawler in einem überdimensionalen Haus. Amigo ist
// winzig. Die Erinnerungen einer sterbenden Gottheit manifestieren sich als
// Monster.
//
// Arm-Mechanik (Thread-Cut): Amigos Arm IST die Waffe – ein Schnitt in
// Blickrichtung trennt die Monster auf.
//
// Cross-World: Fackeln funktionieren hier nicht. Nur der Lebend-Samen aus dem
// Rostgarten spendet Licht – deshalb ist das Kabinett ohne ihn verriegelt.
// Belohnung: Schattenschlüssel (schaltet das Meer frei).

use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::sound::{self, Cue};
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{
    draw_extra_layers, extra_layers, sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER,
};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

/// Feldgröße in Pixeln (ADR-002; Spec: docs/specs/kabinett-sprites.md).
const TILE: f32 = 32.0;
/// Name der Level-Datei unter `assets/levels/` (ADR-003; Spec:
/// docs/specs/kabinett-level-daten.md).
pub const LEVEL_NAME: &str = "kabinett";
/// Eingebettete Fassung derselben Datei: Rückfall, wenn sie nicht auf der
/// Platte liegt, und Quelle für Tests ohne Dateisystem-Kontext.
pub const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/kabinett.amigo");
/// Ebenen und Entity-Typen der Level-Datei.
const LAYER_FLOOR: &str = "boden";
const ENTITY_START: &str = "player_spawn";
const ENTITY_EXIT: &str = "ausgang";
const ENTITY_ENEMY: &str = "erinnerung";
/// Kachelblatt für Spiel und Editor: Bilder 0–3 Boden, 4 Möbel, 5 Ausgang
/// zu, 6 Ausgang offen (Kachel-Nummer in der Datei = Bild + 1).
const TILESET: &str = "kabinett/tiles";
const FRAME_WALL: usize = 4;
const FRAME_EXIT_CLOSED: usize = 5;
const FRAME_EXIT_OPEN: usize = 6;

const PLAYER_SPEED: f32 = 4.375 * TILE;
const PLAYER_HALF: f32 = 10.0;
/// Höhe und Breite von Amigos Sprite.
const FIGURE: f32 = 64.0;
/// Halbe Kantenlänge einer Erinnerung (Berührung und Sprite).
const ENEMY_HALF: f32 = 10.0;
const ENEMY_SIZE: f32 = 32.0;

const ATTACK_REACH: f32 = TILE;
const ATTACK_RADIUS: f32 = 0.8125 * TILE;
const ATTACK_COOLDOWN: f32 = 0.35;
const ATTACK_ACTIVE: f32 = 0.12;
const ATTACK_DAMAGE: f32 = 1.0;

const LIGHT_RADIUS: f32 = 5.75 * TILE;

const ENEMY_SPEED: f32 = 2.375 * TILE;
const ENEMY_TOUCH_DMG: u32 = 8;
const IFRAME_TIME: f32 = 0.8;

/// Sprites des Kabinetts mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 4] = [
    ("amigo", 64, 64),
    ("kabinett/tiles", 224, 32),
    ("kabinett/erinnerung", 32, 32),
    ("kabinett/schnitt", 32, 32),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";
/// Ticks je Bild der Erinnerung (zwei Bilder).
const ENEMY_FRAME_TICKS: u32 = 14;

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar).
#[derive(Debug, Clone, Copy, Default)]
struct KabinettInput {
    dx: f32,
    dy: f32,
    /// Leertaste oder K in diesem Tick neu gedrückt.
    attack: bool,
}

/// Zeichnet ein Bild des Sprites mit der Helligkeit `tint`. `false`, wenn es fehlt.
fn lit_frame(
    ctx: &mut DrawContext,
    name: &str,
    frame: usize,
    x: f32,
    y: f32,
    flip: bool,
    tint: Color,
) -> bool {
    let before = ctx.sprites.len();
    ctx.draw_frame_ex(name, frame, RenderVec2::new(x, y), |s| {
        s.tint = tint;
        s.flip_x = flip;
    });
    ctx.sprites.len() > before
}

const T_FLOOR: u8 = 0;
const T_WALL: u8 = 1;
const T_EXIT: u8 = 2;

struct Enemy {
    x: f32,
    y: f32,
    hp: f32,
    alive: bool,
}

pub struct KabinettWorld {
    /// Ebenen des Levels, die diese Welt nicht kennt; gezeichnet über dem
    /// Boden (Spec weitere-ebenen).
    extra: Vec<amigo_engine::amigo_core::level_loader::TileLayerData>,
    /// Kartengröße in Feldern (aus der Level-Datei).
    width: usize,
    height: usize,
    tiles: Vec<u8>,
    /// Kachel-Nummern der Ebene `boden` (0 = keine).
    floor: Vec<u16>,
    enemies: Vec<Enemy>,

    px: f32,
    py: f32,
    start_x: f32,
    start_y: f32,
    face_x: f32,
    face_y: f32,
    camera_x: f32,
    camera_y: f32,

    attack_cd: f32,
    attack_active: f32,
    iframe: f32,

    exit_cell: (usize, usize),
    completed: bool,
    deaths: u32,
    /// HP beim Betreten (im ersten Update gemerkt). Ein Tod setzt darauf
    /// zurück statt voll zu heilen – sonst wäre Sterben eine Gratis-Heilung.
    entry_hp: Option<u32>,

    /// Amigos Animation und Blickrichtung (nur Darstellung).
    anim: AnimPlayer,
    facing_left: bool,
    /// Tick-Zähler für die Bilder der Erinnerungen.
    ticks: u32,
}

impl Default for KabinettWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl KabinettWorld {
    /// Die Welt aus der eingebetteten Level-Datei. Die Datei wird beim
    /// Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
    /// passen, entsteht ein leerer Raum statt einer Panic.
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Kabinett: eingebettetes Level unbrauchbar ({e}), leerer Raum");
                Self::empty_room()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level. Lehnt Level ab, aus denen
    /// sich kein spielbares Kabinett bauen lässt, und nennt den Grund.
    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE as u32
            ));
        }
        let (width, height) = (level.width as usize, level.height as usize);
        // Wand ist, was das Level als fest kennzeichnet (Spec feste-ebenen).
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let mut tiles: Vec<u8> = level
            .solid_grid()
            .iter()
            .map(|&s| if s { T_WALL } else { T_FLOOR })
            .collect();
        let floor = match level.find_layer(LAYER_FLOOR) {
            Some(layer) if layer.tiles.len() == width * height => layer.tiles.clone(),
            _ => vec![1; width * height],
        };

        let one = |kind: &str| -> Result<(f32, f32), String> {
            match level.spawn_points(kind).as_slice() {
                [p] => Ok(*p),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let (start_x, start_y) = one(ENTITY_START)?;
        let (exit_x, exit_y) = one(ENTITY_EXIT)?;
        let exit_cell = (
            ((exit_x / TILE).floor().max(0.0) as usize).min(width.saturating_sub(1)),
            ((exit_y / TILE).floor().max(0.0) as usize).min(height.saturating_sub(1)),
        );
        if let Some(t) = tiles.get_mut(exit_cell.1 * width + exit_cell.0) {
            *t = T_EXIT;
        }
        let enemies = level
            .spawn_points(ENTITY_ENEMY)
            .into_iter()
            .map(|(x, y)| Enemy {
                x,
                y,
                hp: 2.0,
                alive: true,
            })
            .collect();
        Ok(Self {
            extra: extra_layers(level, &["boden", "moebel"]),
            width,
            height,
            tiles,
            floor,
            enemies,
            px: start_x,
            py: start_y,
            start_x,
            start_y,
            face_x: 0.0,
            face_y: 1.0,
            camera_x: start_x,
            camera_y: start_y,
            attack_cd: 0.0,
            attack_active: 0.0,
            iframe: 0.0,
            exit_cell,
            completed: false,
            deaths: 0,
            entry_hp: None,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
            ticks: 0,
        })
    }

    /// Leerer, ummauerter Raum mit Start und Ausgang: nur der Rückfall von `new`.
    fn empty_room() -> Self {
        let (width, height) = (12usize, 8usize);
        let mut tiles = vec![T_FLOOR; width * height];
        for x in 0..width {
            tiles[x] = T_WALL;
            tiles[(height - 1) * width + x] = T_WALL;
        }
        for y in 0..height {
            tiles[y * width] = T_WALL;
            tiles[y * width + width - 1] = T_WALL;
        }
        let exit_cell = (width - 2, 1);
        tiles[exit_cell.1 * width + exit_cell.0] = T_EXIT;
        let (start_x, start_y) = (1.5 * TILE, (height as f32 - 1.5) * TILE);
        let enemies = Vec::new();
        Self {
            extra: Vec::new(),
            width,
            height,
            tiles,
            floor: vec![1; width * height],
            enemies,
            px: start_x,
            py: start_y,
            start_x,
            start_y,
            face_x: 0.0,
            face_y: 1.0,
            camera_x: start_x,
            camera_y: start_y,
            attack_cd: 0.0,
            attack_active: 0.0,
            iframe: 0.0,
            exit_cell,
            completed: false,
            deaths: 0,
            entry_hp: None,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
            ticks: 0,
        }
    }

    /// Baut die Welt aus der Level-Datei auf der Platte neu. Schlägt das
    /// Laden oder Bauen fehl, bleibt die bisherige Welt (AC-05, AC-06).
    fn reload_from_disk(&mut self, ctx: &GameContext) {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|level| Self::from_level(&level))
        {
            Ok(world) => *self = world,
            Err(e) => eprintln!("Kabinett: Level nicht übernommen ({e})"),
        }
    }

    /// Merkt sich die HP beim Betreten (nur beim ersten Aufruf).
    fn remember_entry_hp(&mut self, player: &PlayerData) {
        if self.entry_hp.is_none() {
            self.entry_hp = Some(player.hp.max(1));
        }
    }

    /// Gegnerkontakt: Schaden, bei 0 HP Tod mit Rücksetzen an den Eingang
    /// und auf die HP beim Betreten.
    fn take_hit(&mut self, player: &mut PlayerData) {
        self.iframe = IFRAME_TIME;
        player.hp = player.hp.saturating_sub(ENEMY_TOUCH_DMG);
        if player.hp == 0 {
            self.deaths += 1;
            player.hp = self.entry_hp.unwrap_or(player.max_hp).max(1);
            self.px = self.start_x;
            self.py = self.start_y;
            self.iframe = IFRAME_TIME;
        }
    }

    fn tile_at(&self, tx: i32, ty: i32) -> u8 {
        if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
            return T_WALL;
        }
        self.tiles[ty as usize * self.width + tx as usize]
    }

    #[cfg(test)]
    fn is_solid(&self, x: f32, y: f32) -> bool {
        let tx = (x / TILE).floor() as i32;
        let ty = (y / TILE).floor() as i32;
        self.tile_at(tx, ty) == T_WALL
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        // Kachel-Kollision der Engine: erst x, dann y.
        let half = (PLAYER_HALF, PLAYER_HALF);
        let moved = move_box((x, y), (dx, dy), half, TILE as u32, |c, r| {
            self.tile_at(c, r) == T_WALL
        });
        (moved.x, moved.y)
    }

    fn cleared(&self) -> bool {
        self.enemies.iter().all(|e| !e.alive)
    }

    /// Ein Simulationsschritt ohne Tastatur.
    fn step(&mut self, input: KabinettInput, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        self.ticks = self.ticks.wrapping_add(1);

        if self.attack_cd > 0.0 {
            self.attack_cd -= dt;
        }
        if self.attack_active > 0.0 {
            self.attack_active -= dt;
        }
        if self.iframe > 0.0 {
            self.iframe -= dt;
        }

        // --- Bewegung ---
        let (mut dx, mut dy) = (input.dx, input.dy);
        let len = (dx * dx + dy * dy).sqrt();
        if dx != 0.0 {
            self.facing_left = dx < 0.0;
        }
        let want = if len > 0.0 { ANIM_LAUF } else { ANIM_STAND };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
        if len > 0.0 {
            dx /= len;
            dy /= len;
            self.face_x = dx;
            self.face_y = dy;
            let (nx, ny) = self.try_move(
                self.px,
                self.py,
                dx * PLAYER_SPEED * dt,
                dy * PLAYER_SPEED * dt,
            );
            self.px = nx;
            self.py = ny;
        }

        // --- Angriff (Thread-Cut) ---
        if input.attack && self.attack_cd <= 0.0 {
            self.attack_cd = ATTACK_COOLDOWN;
            self.attack_active = ATTACK_ACTIVE;
            let hx = self.px + self.face_x * ATTACK_REACH;
            let hy = self.py + self.face_y * ATTACK_REACH;
            for e in &mut self.enemies {
                if !e.alive {
                    continue;
                }
                let d = ((e.x - hx).powi(2) + (e.y - hy).powi(2)).sqrt();
                if d <= ATTACK_RADIUS {
                    e.hp -= ATTACK_DAMAGE;
                    if e.hp <= 0.0 {
                        e.alive = false;
                    }
                }
            }
        }

        // --- Gegner-KI ---
        let (ppx, ppy) = (self.px, self.py);
        let tiles = &self.tiles;
        let size = (self.width, self.height);
        let mut touched = false;
        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            let dx = ppx - e.x;
            let dy = ppy - e.y;
            let dist = (dx * dx + dy * dy).sqrt();
            // Auf Berührung bleibt sie stehen: Näher heran läge sie hinter
            // dem Trefferkreis, der vor Amigo sitzt.
            if dist > PLAYER_HALF + ENEMY_HALF {
                let step = ENEMY_SPEED * dt;
                let nx = e.x + dx / dist * step;
                let ny = e.y + dy / dist * step;
                // Gegner respektieren Wände grob (Punkt-Check).
                if !tile_solid(tiles, size, nx, e.y) {
                    e.x = nx;
                }
                if !tile_solid(tiles, size, e.x, ny) {
                    e.y = ny;
                }
            }
            if dist <= PLAYER_HALF + ENEMY_HALF {
                touched = true;
            }
        }

        if touched && self.iframe <= 0.0 {
            self.take_hit(player);
        }

        // Kamera folgen
        let lerp = 6.0 * dt;
        self.camera_x += (self.px - self.camera_x) * lerp;
        self.camera_y += (self.py - self.camera_y) * lerp;

        // --- Ziel: Ausgang (offen, wenn alle Erinnerungen geschnitten) ---
        if self.cleared() {
            let (ex, ey) = (
                self.exit_cell.0 as f32 * TILE + TILE / 2.0,
                self.exit_cell.1 as f32 * TILE + TILE / 2.0,
            );
            let d = ((self.px - ex).powi(2) + (self.py - ey).powi(2)).sqrt();
            if d <= TILE && !self.completed {
                self.completed = true;
                // Belohnung nur beim Erstabschluss (kein Item-Farming).
                if !player.inventory.has("shadow_key") {
                    player.inventory.add("shadow_key", 1);
                }
                let stars = if self.deaths == 0 {
                    3
                } else if self.deaths <= 2 {
                    2
                } else {
                    1
                };
                return WorldAction::Complete { stars };
            }
        }

        WorldAction::Continue
    }

    /// Linke obere Ecke des Bildausschnitts in Weltpixeln. Der Bildrand
    /// bleibt in der Karte; der Kamerapunkt liegt an der Bildmitte.
    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (self.width as f32 * TILE, self.height as f32 * TILE);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }

    /// Helligkeit (0..1) eines Weltpunkts abhängig von der Distanz zu Amigo.
    fn light_at(&self, wx: f32, wy: f32) -> f32 {
        let d = ((wx - self.px).powi(2) + (wy - self.py).powi(2)).sqrt();
        (1.0 - d / LIGHT_RADIUS).clamp(0.0, 1.0)
    }
}

impl World for KabinettWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        // Dem Editor der Engine sagen, welches Level gespielt wird und welche
        // Entity-Typen diese Welt daraus liest (nur mit `--features editor`
        // von Belang).
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[ENTITY_START, ENTITY_EXIT, ENTITY_ENEMY]);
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
        player.worlds_visited.insert("kabinett".into());
        self.remember_entry_hp(player);

        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = KabinettInput::default();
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
        // K statt J: J öffnet das Journal-Overlay.
        input.attack = input::pressed(ctx, act::ATTACK);
        self.anim.advance(ctx.assets.animations());
        // Ton (Spec `ton`): ein Schnitt, der ausgelöst wurde, nicht jeder
        // Tastendruck in der Abklingzeit.
        let swing_before = self.attack_active;
        let action = self.step(input, player);
        if self.attack_active > swing_before {
            sound::cue(ctx, Cue::Cut);
        }
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();

        // Schwarzer Grund: Farben aus `Color::new` erscheinen heller als
        // gesetzt, ein „fast schwarz“ wäre heller als die dunkelsten Felder.
        ctx.draw_rect(crate::view_rect(), Color::new(0.0, 0.0, 0.0, 1.0));

        // Felder, abhängig vom lebenden Licht gedimmt
        for ty in 0..self.height {
            for tx in 0..self.width {
                let wx = tx as f32 * TILE + TILE / 2.0;
                let wy = ty as f32 * TILE + TILE / 2.0;
                let l = self.light_at(wx, wy);
                if l <= 0.02 {
                    continue;
                }
                let x = tx as f32 * TILE - cam_x;
                let y = ty as f32 * TILE - cam_y;
                if !(crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x)
                    || !(crate::VIEW_TOP - TILE..=crate::VIEW_BOTTOM).contains(&y)
                {
                    continue;
                }
                let i = ty * self.width + tx;
                let (frame, base) = match self.tiles[i] {
                    T_WALL => (FRAME_WALL, (0.30, 0.22, 0.28)),
                    T_EXIT if self.cleared() => (FRAME_EXIT_OPEN, (0.4, 0.8, 0.5)),
                    T_EXIT => (FRAME_EXIT_CLOSED, (0.25, 0.18, 0.22)),
                    // Welches Bodenfeld hier liegt, sagt die Ebene `boden`.
                    _ => (
                        (self.floor[i].max(1) as usize - 1).min(FRAME_WALL - 1),
                        (0.16, 0.13, 0.15),
                    ),
                };
                if !lit_frame(ctx, TILESET, frame, x, y, false, Color::new(l, l, l, 1.0)) {
                    ctx.draw_rect(
                        Rect::new(x, y, TILE, TILE),
                        Color::new(base.0 * l, base.1 * l, base.2 * l, 1.0),
                    );
                }
            }
        }

        // Ebenen, die die Welt nicht kennt: über dem Boden, unter den Figuren.
        draw_extra_layers(ctx, &self.extra, TILE, TILESET, (cam_x, cam_y));

        // Erinnerungen (nur im Licht sichtbar) und Amigo, nach der Fußlinie
        // sortiert: `None` ist Amigo.
        let mut figures: Vec<(f32, Option<usize>)> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && self.light_at(e.x, e.y) > 0.05)
            .map(|(i, e)| (e.y + ENEMY_SIZE / 2.0, Some(i)))
            .collect();
        figures.push((self.py + PLAYER_HALF, None));
        figures.sort_by(|a, b| a.0.total_cmp(&b.0));

        let sx = self.px - cam_x;
        let sy = self.py - cam_y;
        for (feet, figure) in figures {
            if let Some(i) = figure {
                let e = &self.enemies[i];
                let l = self.light_at(e.x, e.y);
                let x = e.x - cam_x;
                let y = e.y - cam_y;
                let frame = (self.ticks / ENEMY_FRAME_TICKS % 2) as usize;
                if lit_frame(
                    ctx,
                    "kabinett/erinnerung",
                    frame,
                    x - ENEMY_SIZE / 2.0,
                    y - ENEMY_SIZE / 2.0,
                    e.x > self.px,
                    Color::new(l, l, l, 1.0),
                ) {
                    continue;
                }
                ctx.draw_rect(
                    Rect::new(x - 8.0, y - 8.0, 16.0, 16.0),
                    Color::new(0.6 * l, 0.2 * l, 0.5 * l, 1.0),
                );
                // "zu viele Augen"
                for ex in [-4.0, 2.0] {
                    ctx.draw_rect(
                        Rect::new(x + ex, y - 2.0, 3.0, 3.0),
                        Color::new(0.9 * l, 0.9 * l, 0.3 * l, 1.0),
                    );
                }
                continue;
            }
            // Amigo; nach einem Treffer blinkt er rötlich.
            let hurt = self.iframe > 0.0 && (self.iframe * 20.0) as i32 % 2 == 0;
            let tint = if hurt {
                Color::new(1.0, 0.6, 0.6, 1.0)
            } else {
                Color::WHITE
            };
            let pos = RenderVec2::new(sx - FIGURE / 2.0, feet - cam_y - FIGURE);
            let flip = self.facing_left;
            let before = ctx.sprites.len();
            ctx.draw_animated_ex("amigo", &self.anim, pos, |s| {
                s.flip_x = flip;
                s.tint = tint;
            });
            if ctx.sprites.len() == before && !lit_frame(ctx, "amigo", 0, pos.x, pos.y, flip, tint)
            {
                let body = if hurt {
                    tint
                } else {
                    Color::new(0.9, 0.85, 0.7, 1.0)
                };
                ctx.draw_rect(
                    Rect::new(
                        sx - PLAYER_HALF,
                        sy - PLAYER_HALF,
                        PLAYER_HALF * 2.0,
                        PLAYER_HALF * 2.0,
                    ),
                    body,
                );
            }
        }

        // Arm-Schnitt-Visual
        if self.attack_active > 0.0 {
            let hx = sx + self.face_x * ATTACK_REACH;
            let hy = sy + self.face_y * ATTACK_REACH;
            sprite_or(
                ctx,
                "kabinett/schnitt",
                hx - 16.0,
                hy - 16.0,
                self.face_x < 0.0,
                |ctx| {
                    ctx.draw_rect(
                        Rect::new(
                            hx - ATTACK_RADIUS / 2.0,
                            hy - ATTACK_RADIUS / 2.0,
                            ATTACK_RADIUS,
                            ATTACK_RADIUS,
                        ),
                        Color::new(0.95, 0.6, 0.3, 0.5),
                    );
                },
            );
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

        // HUD
        draw_hud(ctx, player, "kabinett", &Genre::DungeonCrawler, locale);
        let remaining = self.enemies.iter().filter(|e| e.alive).count();
        if remaining > 0 {
            ctx.draw_text(
                &locale.get_fmt("kabinett_memories", &[("count", &remaining.to_string())]),
                150.0,
                crate::HUD_ROW1,
                Color::new(0.7, 0.5, 0.7, 0.9),
            );
        } else {
            ctx.draw_text(
                &locale.get("kabinett_exit_open"),
                150.0,
                crate::HUD_ROW1,
                Color::new(0.4, 0.9, 0.5, 0.9),
            );
        }
        ctx.draw_text(
            &locale.get("kabinett_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.45, 0.45, 0.5, 0.7),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        let (cam_x, cam_y) = self.camera_origin();
        Some((self.px - cam_x + 24.0, self.py - cam_y - 34.0))
    }
}

/// Freie Wand-Prüfung (für Kontexte, in denen `&self` nicht ausleihbar ist).
/// `size` ist die Kartengröße in Feldern.
fn tile_solid(tiles: &[u8], size: (usize, usize), x: f32, y: f32) -> bool {
    let tx = (x / TILE).floor() as i32;
    let ty = (y / TILE).floor() as i32;
    if tx < 0 || ty < 0 || tx >= size.0 as i32 || ty >= size.1 as i32 {
        return true;
    }
    tiles[ty as usize * size.0 + tx as usize] == T_WALL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn death_restores_entry_hp_instead_of_full_heal() {
        let mut w = KabinettWorld::new();
        let mut player = PlayerData {
            hp: 40,
            ..PlayerData::default()
        };
        w.remember_entry_hp(&player);
        // Späterer Aufruf (z. B. nach Schaden) ändert den Eintrittswert nicht.
        player.hp = 30;
        w.remember_entry_hp(&player);

        w.px += 50.0;
        while w.deaths == 0 {
            w.take_hit(&mut player);
        }
        assert_eq!(player.hp, 40, "Tod setzt auf die HP beim Betreten zurück");
        assert_ne!(player.hp, player.max_hp, "keine Gratis-Vollheilung");
        assert_eq!((w.px, w.py), (w.start_x, w.start_y));
    }

    /// Eine Erinnerung bleibt auf Berührung stehen. Vorher lief sie bis auf
    /// Amigos Mitte und war dort in keiner Blickrichtung zu treffen (der
    /// Trefferkreis liegt 32 Pixel vor ihm), machte aber weiter Schaden.
    #[test]
    fn a_memory_stops_at_touch_distance_and_can_be_hit() {
        let mut w = KabinettWorld::new();
        let mut player = PlayerData::default();
        w.enemies = vec![Enemy {
            x: w.px + 60.0,
            y: w.py,
            hp: 1.0,
            alive: true,
        }];
        let idle = || KabinettInput {
            dx: 0.0,
            dy: 0.0,
            attack: false,
        };
        for _ in 0..600 {
            w.step(idle(), &mut player);
        }
        let dist = (w.enemies[0].x - w.px).hypot(w.enemies[0].y - w.py);
        let touch = PLAYER_HALF + ENEMY_HALF;
        assert!(dist <= touch, "sie berührt Amigo ({dist})");
        assert!(dist > touch - 2.0, "und bleibt dort stehen ({dist})");

        // Amigo dreht sich zu ihr und trifft.
        (w.face_x, w.face_y) = (1.0, 0.0);
        w.attack_cd = 0.0;
        w.step(
            KabinettInput {
                attack: true,
                ..idle()
            },
            &mut player,
        );
        assert!(!w.enemies[0].alive);
    }

    // --- ADR-002 Schritt 3 (docs/specs/kabinett-sprites.md) ---

    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    const TEX0: u32 = 500;

    fn tex(name: &str) -> TextureId {
        let i = SPRITES
            .iter()
            .position(|s| s.0 == name)
            .unwrap_or(SPRITES.len());
        TextureId(TEX0 + i as u32)
    }

    /// Bilder des Kachelblatts, wie die Engine sie aus der `.aseprite`-Datei legt.
    const TILE_FRAMES: usize = 7;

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

    /// Welches Bild des Kachelblatts ein gezeichnetes Feld zeigt.
    fn frame_of(s: &SpriteInstance) -> Option<usize> {
        (s.texture_id == tex(TILESET)).then(|| (s.uv_x * TILE_FRAMES as f32).round() as usize)
    }

    fn tiles_of(list: &[SpriteInstance], frame: usize) -> Vec<&SpriteInstance> {
        list.iter().filter(|s| frame_of(s) == Some(frame)).collect()
    }

    fn floors(list: &[SpriteInstance]) -> Vec<&SpriteInstance> {
        list.iter()
            .filter(|s| frame_of(s).is_some_and(|f| f < FRAME_WALL))
            .collect()
    }

    fn draw_list(w: &KabinettWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn centre(c: usize, r: usize) -> (f32, f32) {
        (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0)
    }

    /// Stellt Amigo auf ein Feld und die Kamera direkt dazu.
    fn stand(w: &mut KabinettWorld, c: usize, r: usize) {
        (w.px, w.py) = centre(c, r);
        w.camera_x = w.px;
        w.camera_y = w.py;
    }

    /// Lässt nur die Erinnerungen `keep` leben und stellt sie auf Felder.
    fn only_enemies(w: &mut KabinettWorld, keep: &[(usize, usize)]) {
        for (i, e) in w.enemies.iter_mut().enumerate() {
            match keep.get(i) {
                Some(&(c, r)) => (e.x, e.y) = centre(c, r),
                None => e.alive = false,
            }
        }
    }

    fn idle() -> KabinettInput {
        KabinettInput::default()
    }

    #[test]
    fn ac01_fields_are_32_pixels_and_values_keep_their_field_measure() {
        assert_eq!(TILE, 32.0);
        assert_eq!(PLAYER_SPEED, 140.0);
        assert_eq!(ENEMY_SPEED, 76.0);
        assert_eq!(LIGHT_RADIUS, 184.0);
        assert_eq!(ATTACK_REACH, 32.0);
        assert_eq!(ATTACK_RADIUS, 26.0);
        assert_eq!(PLAYER_HALF / TILE, 5.0 / 16.0);
        assert_eq!((PLAYER_HALF + ENEMY_HALF) / TILE, 10.0 / 16.0);
    }

    #[test]
    fn ac02_camera_never_shows_anything_outside_the_map() {
        let mut p = PlayerData::default();
        for (c, r) in [(3, 25), (36, 2), (2, 2), (37, 25), (20, 14)] {
            let mut w = KabinettWorld::new();
            only_enemies(&mut w, &[]);
            (w.px, w.py) = centre(c, r);
            for _ in 0..180 {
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
            let (sx, sy) = (w.px - ox, w.py - oy);
            assert!((crate::VIEW_LEFT..=crate::VIEW_RIGHT).contains(&sx));
            assert!((crate::VIEW_TOP..=crate::VIEW_BOTTOM).contains(&sy));
        }
    }

    #[test]
    fn ac03_sprites_when_loaded_rectangles_otherwise() {
        let mut w = KabinettWorld::new();
        // Neben dem Möbelblock (16..19, 10..14), eine Erinnerung im Licht.
        stand(&mut w, 20, 12);
        only_enemies(&mut w, &[(22, 12)]);
        w.attack_active = ATTACK_ACTIVE;
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let floor_count = floors(&list).len();
        assert!(floor_count > 40, "{floor_count} Bodenfelder");
        assert!(tiles_of(&list, FRAME_WALL).len() >= 6);
        assert_eq!(all(&list, "kabinett/erinnerung").len(), 1);
        assert_eq!(all(&list, "kabinett/schnitt").len(), 1);
        assert_eq!(all(&list, "amigo").len(), 1);

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 50, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac04_light_tints_sprites_and_hides_what_is_out_of_reach() {
        let mut w = KabinettWorld::new();
        stand(&mut w, 20, 16);
        // Eine Erinnerung im Licht, eine weit außerhalb.
        only_enemies(&mut w, &[(22, 16), (35, 25)]);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let tiles = floors(&list);
        for s in &tiles {
            let (wx, wy) = (s.x + ox + TILE / 2.0, s.y + oy + TILE / 2.0);
            let l = w.light_at(wx, wy);
            assert!(l > 0.02, "Feld außerhalb des Lichts gezeichnet");
            assert!((s.tint.r - l).abs() < 1e-5 && (s.tint.b - l).abs() < 1e-5);
        }
        let brightest = tiles.iter().map(|s| s.tint.r).fold(0.0, f32::max);
        let darkest = tiles.iter().map(|s| s.tint.r).fold(1.0, f32::min);
        assert!(brightest > 0.9 && darkest < 0.2);

        let seen = all(&list, "kabinett/erinnerung");
        assert_eq!(seen.len(), 1, "die ferne Erinnerung bleibt unsichtbar");
        let l = w.light_at(w.enemies[0].x, w.enemies[0].y);
        assert!((seen[0].tint.r - l).abs() < 1e-5);
    }

    #[test]
    fn ac05_exit_shows_closed_until_all_memories_are_cut() {
        let mut w = KabinettWorld::new();
        let (ec, er) = w.exit_cell;
        stand(&mut w, ec - 1, er + 1);
        only_enemies(&mut w, &[(10, 20)]);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        assert_eq!(tiles_of(&list, FRAME_EXIT_CLOSED).len(), 1);
        assert_eq!(tiles_of(&list, FRAME_EXIT_OPEN).len(), 0);
        only_enemies(&mut w, &[]);
        let list = draw_list(&w, &ctx);
        assert_eq!(tiles_of(&list, FRAME_EXIT_CLOSED).len(), 0);
        assert_eq!(tiles_of(&list, FRAME_EXIT_OPEN).len(), 1);
    }

    #[test]
    fn ac06_amigo_animates_stands_on_his_box_and_is_sorted_with_the_memories() {
        let mut p = PlayerData::default();
        let mut w = KabinettWorld::new();
        only_enemies(&mut w, &[]);
        stand(&mut w, 20, 16);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        w.step(KabinettInput { dx: 1.0, ..idle() }, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_LAUF);
        assert!(!w.facing_left);
        w.step(KabinettInput { dx: -1.0, ..idle() }, &mut p);
        assert!(w.facing_left);
        w.step(idle(), &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
        assert!(w.facing_left, "die Blickrichtung bleibt");

        // Eine Erinnerung weiter oben, eine weiter unten.
        let mut w = KabinettWorld::new();
        stand(&mut w, 20, 16);
        w.facing_left = true;
        only_enemies(&mut w, &[(22, 14), (22, 18)]);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let a = list
            .iter()
            .position(|s| s.texture_id == tex("amigo"))
            .unwrap();
        let amigo = &list[a];
        assert!(amigo.flip_x);
        assert_eq!((amigo.width, amigo.height), (64.0, 64.0));
        assert!((amigo.y + amigo.height - (w.py + PLAYER_HALF - oy)).abs() < 0.01);
        assert!((amigo.x + amigo.width / 2.0 - (w.px - ox)).abs() < 0.01);
        let memories: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, s)| s.texture_id == tex("kabinett/erinnerung"))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(memories.len(), 2);
        let upper = *memories
            .iter()
            .min_by(|a, b| list[**a].y.total_cmp(&list[**b].y))
            .unwrap();
        let lower = *memories
            .iter()
            .max_by(|a, b| list[**a].y.total_cmp(&list[**b].y))
            .unwrap();
        assert!(
            upper < a && a < lower,
            "oben {upper}, Amigo {a}, unten {lower}"
        );
    }

    // --- ADR-003, Pilot (docs/specs/kabinett-level-daten.md) ---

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
        assert_eq!((l.width, l.height, l.tile_size), (40, 28, 32));
        assert!(l.find_layer(LAYER_FLOOR).is_some() && l.find_layer("moebel").is_some());
        assert_eq!(l.spawn_points(ENTITY_START).len(), 1);
        assert_eq!(l.spawn_points(ENTITY_EXIT).len(), 1);
        assert!(!l.spawn_points(ENTITY_ENEMY).is_empty());
        assert_eq!(l.metadata.get("tileset").map(String::as_str), Some(TILESET));
        // Jede Kachel-Nummer zeigt auf ein Bild des Kachelblatts.
        for layer in &l.layers {
            assert!(layer.tiles.iter().all(|&t| (t as usize) <= TILE_FRAMES));
        }
    }

    #[test]
    fn level_ac02_world_from_the_file_matches_the_former_hand_built_one() {
        let w = KabinettWorld::new();
        assert_eq!((w.width, w.height), (40, 28));
        assert_eq!((w.start_x / TILE, w.start_y / TILE), (3.5, 25.0));
        assert_eq!(w.exit_cell, (36, 2));
        let cells: Vec<(usize, usize)> = w
            .enemies
            .iter()
            .map(|e| ((e.x / TILE) as usize, (e.y / TILE) as usize))
            .collect();
        assert_eq!(
            cells,
            [(14, 7), (22, 8), (10, 14), (28, 14), (18, 22), (32, 20)]
        );
        // Feste Felder: der Rand und die sechs Möbelblöcke (x, y, Breite, Höhe).
        let furniture = [
            (8, 6, 4, 2),
            (16, 10, 3, 4),
            (26, 6, 4, 3),
            (12, 18, 5, 2),
            (24, 18, 3, 4),
            (30, 12, 2, 6),
        ];
        for y in 0..w.height {
            for x in 0..w.width {
                let border = x == 0 || y == 0 || x == w.width - 1 || y == w.height - 1;
                let block = furniture.iter().any(|&(fx, fy, fw, fh)| {
                    (fx..fx + fw).contains(&x) && (fy..fy + fh).contains(&y)
                });
                let solid = w.tile_at(x as i32, y as i32) == T_WALL;
                assert_eq!(solid, border || block, "Feld ({x}, {y})");
            }
        }
    }

    #[test]
    fn level_ac03_start_exit_and_memories_are_free_and_reachable() {
        let w = KabinettWorld::new();
        let cell = |x: f32, y: f32| ((x / TILE) as usize, (y / TILE) as usize);
        // Breitensuche über freie Felder ab dem Start.
        let start = cell(w.start_x, w.start_y - 1.0);
        let mut seen = vec![false; w.width * w.height];
        let mut queue = std::collections::VecDeque::from([start]);
        seen[start.1 * w.width + start.0] = true;
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if w.tile_at(nx, ny) == T_WALL {
                    continue;
                }
                let i = ny as usize * w.width + nx as usize;
                if !seen[i] {
                    seen[i] = true;
                    queue.push_back((nx as usize, ny as usize));
                }
            }
        }
        assert!(!w.is_solid(w.start_x, w.start_y));
        assert!(
            seen[w.exit_cell.1 * w.width + w.exit_cell.0],
            "Ausgang erreichbar"
        );
        for e in &w.enemies {
            let (c, r) = cell(e.x, e.y);
            assert!(
                seen[r * w.width + c],
                "Erinnerung auf ({c}, {r}) erreichbar"
            );
        }
    }

    #[test]
    fn level_ac04_floor_frames_come_from_the_floor_layer() {
        let l = level();
        let mut w = KabinettWorld::new();
        only_enemies(&mut w, &[]);
        stand(&mut w, 20, 16);
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let (ox, oy) = w.camera_origin();
        let drawn = floors(&list);
        assert!(drawn.len() > 40);
        for s in drawn {
            let c = ((s.x + ox) / TILE).round() as u32;
            let r = ((s.y + oy) / TILE).round() as u32;
            let id = l.tile_at_layer(LAYER_FLOOR, c, r) as usize;
            assert_eq!(frame_of(s), Some(id - 1), "Feld ({c}, {r})");
        }
    }

    #[test]
    fn level_ac05_unusable_levels_are_rejected_with_a_reason() {
        let reason =
            |l: Result<LoadedLevel, String>| match l.and_then(|l| KabinettWorld::from_level(&l)) {
                Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
                Err(e) => e,
            };
        assert!(reason(changed("\"player_spawn\"", "\"niemand\"")).contains("player_spawn"));
        assert!(reason(changed("\"ausgang\"", "\"wand\"")).contains("ausgang"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        // Ohne das Kennzeichen an der Wand-Ebene gibt es keine feste Ebene mehr.
        assert!(reason(changed("solid: true", "solid: false")).contains("feste Ebene"));
        // Zwei Starts sind genauso unbrauchbar wie keiner.
        assert!(reason(changed("\"erinnerung\"", "\"player_spawn\"")).contains("player_spawn"));
    }

    #[test]
    fn level_ac06_disk_file_wins_and_a_broken_one_keeps_the_world() {
        let dir = std::env::temp_dir().join(format!("kabinett-level-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("levels")).expect("Testordner");
        let file = dir.join("levels").join("kabinett.amigo");
        let base = dir.to_str().expect("Pfad als Text");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, base);

        // Ohne Datei: `init` lässt die eingebettete Welt stehen.
        let mut w = KabinettWorld::new();
        w.init(&mut ctx);
        assert_eq!(w.enemies.len(), 6);

        // Mit Datei (eine Erinnerung weniger): die Datei gilt.
        let fewer = LEVEL_SOURCE.replacen("\"erinnerung\"", "\"deko\"", 1);
        std::fs::write(&file, fewer).expect("Level schreiben");
        w.init(&mut ctx);
        assert_eq!(w.enemies.len(), 5);

        // Kaputte Datei: Meldung, die Welt bleibt.
        std::fs::write(&file, "( kein level").expect("Level schreiben");
        w.reload_from_disk(&ctx);
        assert_eq!(w.enemies.len(), 5);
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
            let w = KabinettWorld::from_level(l).expect("gültiges Level");
            w.tile_at(c, r) == T_WALL
        };
        let (a, b) = ((0, 0), (20, 16));
        // Ausgeliefert: A ist fest, B frei.
        let l = level();
        assert!(wall(&l, a) && !wall(&l, b));
        // AC-03: Eine andere Ebene wird fest, ihr Feld B blockiert.
        let l = level_with_solid(&["moebel", "boden"]);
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
        match KabinettWorld::from_level(&level_with_solid(&[])) {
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
        let plain = KabinettWorld::from_level(&level()).expect("gültiges Level");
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

        let w = KabinettWorld::from_level(&level_with_fence(c, r, true)).expect("gültiges Level");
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
            KabinettWorld::from_level(&level_with_fence(c, r, false)).expect("gültiges Level");
        assert_eq!(draw_list(&hidden, &ctx).len(), base.len());
    }
}
