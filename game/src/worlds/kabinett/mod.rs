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

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction};

/// Feldgröße in Pixeln (ADR-002; Spec: docs/specs/kabinett-sprites.md).
const TILE: f32 = 32.0;
const MAP_W: usize = 40;
const MAP_H: usize = 28;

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
pub const SPRITES: [(&str, u32, u32); 10] = [
    ("amigo", 64, 64),
    ("kabinett/boden_0", 32, 32),
    ("kabinett/boden_1", 32, 32),
    ("kabinett/boden_2", 32, 32),
    ("kabinett/boden_3", 32, 32),
    ("kabinett/moebel", 32, 32),
    ("kabinett/ausgang_zu", 32, 32),
    ("kabinett/ausgang_offen", 32, 32),
    ("kabinett/erinnerung", 32, 32),
    ("kabinett/schnitt", 32, 32),
];
const FLOOR: [&str; 4] = [
    "kabinett/boden_0",
    "kabinett/boden_1",
    "kabinett/boden_2",
    "kabinett/boden_3",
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
    tiles: Vec<u8>,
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
    pub fn new() -> Self {
        let (tiles, exit_cell, enemy_spots) = build_dungeon();
        let start_x = 3.0 * TILE + TILE / 2.0;
        let start_y = (MAP_H as f32 - 3.0) * TILE;
        let enemies = enemy_spots
            .into_iter()
            .map(|(c, r)| Enemy {
                x: c as f32 * TILE + TILE / 2.0,
                y: r as f32 * TILE + TILE / 2.0,
                hp: 2.0,
                alive: true,
            })
            .collect();
        Self {
            tiles,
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
        if tx < 0 || ty < 0 || tx >= MAP_W as i32 || ty >= MAP_H as i32 {
            return T_WALL;
        }
        self.tiles[ty as usize * MAP_W + tx as usize]
    }

    fn is_solid(&self, x: f32, y: f32) -> bool {
        let tx = (x / TILE).floor() as i32;
        let ty = (y / TILE).floor() as i32;
        self.tile_at(tx, ty) == T_WALL
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        let h = PLAYER_HALF;
        let nx = x + dx;
        let can_x = !self.is_solid(nx - h, y - h)
            && !self.is_solid(nx + h, y - h)
            && !self.is_solid(nx - h, y + h)
            && !self.is_solid(nx + h, y + h);
        let rx = if can_x { nx } else { x };
        let ny = y + dy;
        let can_y = !self.is_solid(rx - h, ny - h)
            && !self.is_solid(rx + h, ny - h)
            && !self.is_solid(rx - h, ny + h)
            && !self.is_solid(rx + h, ny + h);
        (rx, if can_y { ny } else { y })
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
        let mut touched = false;
        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            let dx = ppx - e.x;
            let dy = ppy - e.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 0.5 {
                let step = ENEMY_SPEED * dt;
                let nx = e.x + dx / dist * step;
                let ny = e.y + dy / dist * step;
                // Gegner respektieren Wände grob (Punkt-Check).
                if !tile_solid(tiles, nx, e.y) {
                    e.x = nx;
                }
                if !tile_solid(tiles, e.x, ny) {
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
        let (mw, mh) = (MAP_W as f32 * TILE, MAP_H as f32 * TILE);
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
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        player.worlds_visited.insert("kabinett".into());
        self.remember_entry_hp(player);

        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let mut input = KabinettInput::default();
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
        // K statt J: J öffnet das Journal-Overlay.
        input.attack = ctx.input.pressed(KeyCode::Space) || ctx.input.pressed(KeyCode::KeyK);
        self.anim.advance(ctx.assets.animations());
        self.step(input, player)
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();

        // Schwarzer Grund: Farben aus `Color::new` erscheinen heller als
        // gesetzt, ein „fast schwarz“ wäre heller als die dunkelsten Felder.
        ctx.draw_rect(crate::view_rect(), Color::new(0.0, 0.0, 0.0, 1.0));

        // Felder, abhängig vom lebenden Licht gedimmt
        for ty in 0..MAP_H {
            for tx in 0..MAP_W {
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
                let t = self.tiles[ty * MAP_W + tx];
                let (name, base) = match t {
                    T_WALL => ("kabinett/moebel", (0.30, 0.22, 0.28)),
                    T_EXIT if self.cleared() => ("kabinett/ausgang_offen", (0.4, 0.8, 0.5)),
                    T_EXIT => ("kabinett/ausgang_zu", (0.25, 0.18, 0.22)),
                    _ => (FLOOR[(tx * 7 + ty * 13) % FLOOR.len()], (0.16, 0.13, 0.15)),
                };
                if !lit_frame(ctx, name, 0, x, y, false, Color::new(l, l, l, 1.0)) {
                    ctx.draw_rect(
                        Rect::new(x, y, TILE, TILE),
                        Color::new(base.0 * l, base.1 * l, base.2 * l, 1.0),
                    );
                }
            }
        }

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
        draw_hud(ctx, player, "Kabinett", &Genre::DungeonCrawler, locale);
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
fn tile_solid(tiles: &[u8], x: f32, y: f32) -> bool {
    let tx = (x / TILE).floor() as i32;
    let ty = (y / TILE).floor() as i32;
    if tx < 0 || ty < 0 || tx >= MAP_W as i32 || ty >= MAP_H as i32 {
        return true;
    }
    tiles[ty as usize * MAP_W + tx as usize] == T_WALL
}

/// (Tiles, Ausgangs-Zelle, Gegner-Startzellen)
type DungeonLayout = (Vec<u8>, (usize, usize), Vec<(usize, usize)>);

/// Baut ein begehbares Kabinett: Rand-Wände, ein paar "Möbel"-Blöcke als
/// Hindernisse, Gegner verstreut, Ausgang oben rechts.
fn build_dungeon() -> DungeonLayout {
    let mut t = vec![T_FLOOR; MAP_W * MAP_H];
    let set = |t: &mut Vec<u8>, x: usize, y: usize, v: u8| {
        if x < MAP_W && y < MAP_H {
            t[y * MAP_W + x] = v;
        }
    };

    // Rand
    for x in 0..MAP_W {
        set(&mut t, x, 0, T_WALL);
        set(&mut t, x, MAP_H - 1, T_WALL);
    }
    for y in 0..MAP_H {
        set(&mut t, 0, y, T_WALL);
        set(&mut t, MAP_W - 1, y, T_WALL);
    }

    // Möbel-Blöcke (Hindernisse) – bewusst NICHT um Start/Ausgang.
    let furniture = [
        (8, 6, 4, 2),
        (16, 10, 3, 4),
        (26, 6, 4, 3),
        (12, 18, 5, 2),
        (24, 18, 3, 4),
        (30, 12, 2, 6),
    ];
    for (fx, fy, fw, fh) in furniture {
        for yy in fy..fy + fh {
            for xx in fx..fx + fw {
                set(&mut t, xx, yy, T_WALL);
            }
        }
    }

    // Ausgang oben rechts
    let exit_cell = (MAP_W - 4, 2);
    set(&mut t, exit_cell.0, exit_cell.1, T_EXIT);

    // Gegner-Positionen (auf Boden)
    let enemy_spots = vec![(14, 7), (22, 8), (10, 14), (28, 14), (18, 22), (32, 20)];

    (t, exit_cell, enemy_spots)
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

    // --- ADR-002 Schritt 3 (docs/specs/kabinett-sprites.md) ---

    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    const TEX0: u32 = 500;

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
            let (mw, mh) = (MAP_W as f32 * TILE, MAP_H as f32 * TILE);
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
        let floors: usize = FLOOR.iter().map(|n| all(&list, n).len()).sum();
        assert!(floors > 40, "{floors} Bodenfelder");
        assert!(all(&list, "kabinett/moebel").len() >= 6);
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
        let tiles: Vec<&SpriteInstance> = list
            .iter()
            .filter(|s| FLOOR.iter().any(|n| s.texture_id == tex(n)))
            .collect();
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
        assert_eq!(all(&list, "kabinett/ausgang_zu").len(), 1);
        assert_eq!(all(&list, "kabinett/ausgang_offen").len(), 0);
        only_enemies(&mut w, &[]);
        let list = draw_list(&w, &ctx);
        assert_eq!(all(&list, "kabinett/ausgang_zu").len(), 0);
        assert_eq!(all(&list, "kabinett/ausgang_offen").len(), 1);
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
}
