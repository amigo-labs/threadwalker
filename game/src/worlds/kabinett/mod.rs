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
use crate::worlds::{Genre, World, WorldAction};

const TILE: f32 = 16.0;
const MAP_W: usize = 40;
const MAP_H: usize = 28;

const PLAYER_SPEED: f32 = 70.0;
const PLAYER_HALF: f32 = 5.0;

const ATTACK_REACH: f32 = 16.0;
const ATTACK_RADIUS: f32 = 13.0;
const ATTACK_COOLDOWN: f32 = 0.35;
const ATTACK_ACTIVE: f32 = 0.12;
const ATTACK_DAMAGE: f32 = 1.0;

const LIGHT_RADIUS: f32 = 92.0;

const ENEMY_SPEED: f32 = 38.0;
const ENEMY_TOUCH_DMG: u32 = 8;
const IFRAME_TIME: f32 = 0.8;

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

    /// Helligkeit (0..1) eines Weltpunkts abhängig von der Distanz zu Amigo.
    fn light_at(&self, wx: f32, wy: f32) -> f32 {
        let d = ((wx - self.px).powi(2) + (wy - self.py).powi(2)).sqrt();
        (1.0 - d / LIGHT_RADIUS).clamp(0.0, 1.0)
    }
}

impl World for KabinettWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        player.worlds_visited.insert("kabinett".into());
        self.remember_entry_hp(player);

        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }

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
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        if ctx.input.held(KeyCode::ArrowLeft) || ctx.input.held(KeyCode::KeyA) {
            dx -= 1.0;
        }
        if ctx.input.held(KeyCode::ArrowRight) || ctx.input.held(KeyCode::KeyD) {
            dx += 1.0;
        }
        if ctx.input.held(KeyCode::ArrowUp) || ctx.input.held(KeyCode::KeyW) {
            dy -= 1.0;
        }
        if ctx.input.held(KeyCode::ArrowDown) || ctx.input.held(KeyCode::KeyS) {
            dy += 1.0;
        }
        let len = (dx * dx + dy * dy).sqrt();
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
        // K statt J: J öffnet das Journal-Overlay.
        if (ctx.input.pressed(KeyCode::Space) || ctx.input.pressed(KeyCode::KeyK))
            && self.attack_cd <= 0.0
        {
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
            if dist <= PLAYER_HALF + 5.0 {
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

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let cam_x = self.camera_x - 240.0;
        let cam_y = self.camera_y - 135.0;

        // Dunkler Grund
        ctx.draw_rect(crate::view_rect(), Color::new(0.02, 0.02, 0.03, 1.0));

        // Tiles, abhängig vom lebenden Licht gedimmt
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
                let base = match t {
                    T_WALL => (0.30, 0.22, 0.28),
                    T_EXIT => {
                        if self.cleared() {
                            (0.4, 0.8, 0.5)
                        } else {
                            (0.25, 0.18, 0.22)
                        }
                    }
                    _ => (0.16, 0.13, 0.15),
                };
                ctx.draw_rect(
                    Rect::new(x, y, TILE, TILE),
                    Color::new(base.0 * l, base.1 * l, base.2 * l, 1.0),
                );
            }
        }

        // Gegner (nur im Licht sichtbar)
        for e in &self.enemies {
            if !e.alive {
                continue;
            }
            let l = self.light_at(e.x, e.y);
            if l <= 0.05 {
                continue;
            }
            let x = e.x - cam_x;
            let y = e.y - cam_y;
            ctx.draw_rect(
                Rect::new(x - 4.0, y - 4.0, 8.0, 8.0),
                Color::new(0.6 * l, 0.2 * l, 0.5 * l, 1.0),
            );
            // "zu viele Augen"
            ctx.draw_rect(
                Rect::new(x - 2.0, y - 1.0, 1.5, 1.5),
                Color::new(0.9 * l, 0.9 * l, 0.3 * l, 1.0),
            );
            ctx.draw_rect(
                Rect::new(x + 1.0, y - 1.0, 1.5, 1.5),
                Color::new(0.9 * l, 0.9 * l, 0.3 * l, 1.0),
            );
        }

        // Amigo
        let sx = self.px - cam_x;
        let sy = self.py - cam_y;
        let body = if self.iframe > 0.0 && (self.iframe * 20.0) as i32 % 2 == 0 {
            Color::new(1.0, 0.6, 0.6, 1.0)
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

        // Arm-Schnitt-Visual
        if self.attack_active > 0.0 {
            let hx = sx + self.face_x * ATTACK_REACH;
            let hy = sy + self.face_y * ATTACK_REACH;
            ctx.draw_rect(
                Rect::new(
                    hx - ATTACK_RADIUS / 2.0,
                    hy - ATTACK_RADIUS / 2.0,
                    ATTACK_RADIUS,
                    ATTACK_RADIUS,
                ),
                Color::new(0.95, 0.6, 0.3, 0.5),
            );
        }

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
        let cam_x = self.camera_x - 240.0;
        let cam_y = self.camera_y - 135.0;
        Some((self.px - cam_x + 10.0, self.py - cam_y - 8.0))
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
}
