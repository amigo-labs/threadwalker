use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::story::dialogue::DialogueRunner;
use crate::systems::content_keys;
use crate::systems::localization::GameLocale;
use crate::ui::dialogue_ui;
use crate::ui::hud::draw_hud;
use crate::worlds::{World, WorldAction};

// ---------------------------------------------------------------------------
// Meridian – Die Stadt zwischen den Fäden (Hub/RPG)
// ---------------------------------------------------------------------------

const MAP_W: u32 = 30;
const MAP_H: u32 = 17;
const TILE_SIZE: f32 = 16.0;

/// Ein NPC in Meridian.
struct Npc {
    name: String,
    x: f32,
    y: f32,
    color: Color,
    dialogue_start: String,
}

pub struct MeridianWorld {
    /// Amigos Position in Pixeln.
    player_x: f32,
    player_y: f32,
    speed: f32,
    /// Kamera-Position (Mitte).
    camera_x: f32,
    camera_y: f32,
    /// Einfache Tilemap: 0 = begehbar, 1 = solid.
    tiles: Vec<u8>,
    /// NPCs.
    npcs: Vec<Npc>,
    /// Dialogue system.
    dialogue: DialogueRunner,
    /// Ob wir gerade im Dialog sind.
    in_dialogue: bool,
    /// Der Loom-Wächter-Dialog hat den Aufbruch bestätigt (`PORTAL_FLAG`):
    /// sobald der Dialog endet, geht es zurück zum Loom.
    exit_after_dialogue: bool,
}

impl Default for MeridianWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl MeridianWorld {
    pub fn new() -> Self {
        let mut tiles = vec![0u8; (MAP_W * MAP_H) as usize];

        // Ränder sind Wände
        for x in 0..MAP_W {
            tiles[x as usize] = 1;
            tiles[((MAP_H - 1) * MAP_W + x) as usize] = 1;
        }
        for y in 0..MAP_H {
            tiles[(y * MAP_W) as usize] = 1;
            tiles[(y * MAP_W + MAP_W - 1) as usize] = 1;
        }

        // Ein paar Gebäude/Hindernisse
        // Orins Haus (oben links)
        for y in 3..6 {
            for x in 3..8 {
                tiles[(y * MAP_W + x) as usize] = 1;
            }
        }
        // Marktplatz-Brunnen (Mitte)
        for y in 7..10 {
            for x in 13..17 {
                tiles[(y * MAP_W + x) as usize] = 1;
            }
        }
        // Loom-Portal (rechts)
        for y in 7..10 {
            for x in 26..29 {
                tiles[(y * MAP_W + x) as usize] = 1;
            }
        }

        let npcs = vec![
            Npc {
                name: "Orin".into(),
                x: 9.0 * TILE_SIZE,
                y: 4.0 * TILE_SIZE,
                color: Color::new(0.3, 0.6, 0.9, 1.0),
                dialogue_start: "orin_intro".into(),
            },
            Npc {
                name: "Händlerin".into(),
                x: 14.0 * TILE_SIZE,
                y: 12.0 * TILE_SIZE,
                color: Color::new(0.9, 0.7, 0.3, 1.0),
                dialogue_start: "shop_intro".into(),
            },
            Npc {
                name: "Loom-Wächter".into(),
                x: 25.0 * TILE_SIZE,
                y: 8.0 * TILE_SIZE,
                color: Color::new(0.7, 0.5, 0.9, 1.0),
                dialogue_start: "loom_guard".into(),
            },
        ];

        let mut dialogue = DialogueRunner::new();
        dialogue.load_from_str(MERIDIAN_DIALOGUES);

        Self {
            player_x: 15.0 * TILE_SIZE,
            player_y: 14.0 * TILE_SIZE,
            speed: 80.0,
            camera_x: 15.0 * TILE_SIZE,
            camera_y: 14.0 * TILE_SIZE,
            tiles,
            npcs,
            dialogue,
            in_dialogue: false,
            exit_after_dialogue: false,
        }
    }

    fn is_solid(&self, x: f32, y: f32) -> bool {
        let tx = (x / TILE_SIZE).floor() as i32;
        let ty = (y / TILE_SIZE).floor() as i32;
        if tx < 0 || ty < 0 || tx >= MAP_W as i32 || ty >= MAP_H as i32 {
            return true;
        }
        self.tiles[(ty as u32 * MAP_W + tx as u32) as usize] != 0
    }

    fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        let half = 5.0; // halbe Spieler-Größe für Collision
        let nx = x + dx;
        let ny = y + dy;

        let can_x = !self.is_solid(nx - half, y - half)
            && !self.is_solid(nx + half, y - half)
            && !self.is_solid(nx - half, y + half)
            && !self.is_solid(nx + half, y + half);

        let can_y = !self.is_solid(x - half, ny - half)
            && !self.is_solid(x + half, ny - half)
            && !self.is_solid(x - half, ny + half)
            && !self.is_solid(x + half, ny + half);

        (if can_x { nx } else { x }, if can_y { ny } else { y })
    }

    fn nearest_npc(&self) -> Option<usize> {
        let interact_dist = 24.0;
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

impl World for MeridianWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;

        // Dialog-Input hat Priorität
        if self.in_dialogue {
            dialogue_ui::handle_dialogue_input(&ctx.input, &mut self.dialogue, player);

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
        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }

        // Bewegung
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

        // Diagonal normalisieren
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            dx /= len;
            dy /= len;
        }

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

        // NPC-Interaktion. Der Interaktionsradius des Loom-Wächters überlappt
        // mit den Portal-Tiles – derselbe Tastendruck darf nicht erst den
        // Dialog starten und dann sofort das Portal auslösen.
        let interact = ctx.input.pressed(KeyCode::Enter) || ctx.input.pressed(KeyCode::KeyE);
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
        if interact
            && self.player_x > 25.0 * TILE_SIZE
            && (7.0..10.0).contains(&(self.player_y / TILE_SIZE))
        {
            return WorldAction::ExitToLoom;
        }

        // Mark als besucht
        player.worlds_visited.insert("meridian".into());

        WorldAction::Continue
    }

    fn localize(&mut self, locale: &GameLocale) {
        self.dialogue.localize(locale);
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let cam_x = self.camera_x - 240.0;
        let cam_y = self.camera_y - 135.0;

        // Hintergrund
        ctx.draw_rect(
            Rect::new(0.0, 0.0, 480.0, 270.0),
            Color::new(0.12, 0.10, 0.08, 1.0),
        );

        // Tilemap zeichnen
        for ty in 0..MAP_H {
            for tx in 0..MAP_W {
                let px = tx as f32 * TILE_SIZE - cam_x;
                let py = ty as f32 * TILE_SIZE - cam_y;

                // Nur sichtbare Tiles zeichnen
                if !(-TILE_SIZE..=480.0).contains(&px) || !(-TILE_SIZE..=270.0).contains(&py) {
                    continue;
                }

                let tile = self.tiles[(ty * MAP_W + tx) as usize];
                let color = match tile {
                    1 => Color::new(0.25, 0.20, 0.18, 1.0), // Wände
                    _ => Color::new(0.18, 0.15, 0.12, 1.0), // Boden
                };
                ctx.draw_rect(Rect::new(px, py, TILE_SIZE, TILE_SIZE), color);

                // Boden-Gitter (subtil)
                if tile == 0 {
                    ctx.draw_rect(
                        Rect::new(px, py, TILE_SIZE, 0.5),
                        Color::new(0.22, 0.18, 0.15, 0.3),
                    );
                    ctx.draw_rect(
                        Rect::new(px, py, 0.5, TILE_SIZE),
                        Color::new(0.22, 0.18, 0.15, 0.3),
                    );
                }
            }
        }

        // Loom-Portal zeichnen
        for y in 7..10 {
            for x in 26..29 {
                let px = x as f32 * TILE_SIZE - cam_x;
                let py = y as f32 * TILE_SIZE - cam_y;
                ctx.draw_rect(
                    Rect::new(px, py, TILE_SIZE, TILE_SIZE),
                    Color::new(0.3, 0.2, 0.5, 0.8),
                );
            }
        }

        // Orins Haus hervorheben
        for y in 3..6 {
            for x in 3..8 {
                let px = x as f32 * TILE_SIZE - cam_x;
                let py = y as f32 * TILE_SIZE - cam_y;
                ctx.draw_rect(
                    Rect::new(px, py, TILE_SIZE, TILE_SIZE),
                    Color::new(0.2, 0.25, 0.35, 1.0),
                );
            }
        }

        // NPCs zeichnen
        for npc in &self.npcs {
            let sx = npc.x - cam_x;
            let sy = npc.y - cam_y;
            if sx > -16.0 && sx < 496.0 && sy > -16.0 && sy < 286.0 {
                // NPC-Körper
                ctx.draw_rect(Rect::new(sx - 5.0, sy - 5.0, 10.0, 10.0), npc.color);
                // Name über dem Kopf
                ctx.draw_text(
                    &locale.content(
                        &content_keys::dialog_speaker(&npc.dialogue_start),
                        &npc.name,
                    ),
                    sx - 12.0,
                    sy - 14.0,
                    Color::new(0.8, 0.8, 0.8, 0.7),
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
                    sx - 6.0,
                    sy - 22.0,
                    Color::new(1.0, 0.9, 0.4, 1.0),
                );
            }
        }

        // Spieler zeichnen
        let px = self.player_x - cam_x;
        let py = self.player_y - cam_y;
        ctx.draw_rect(
            Rect::new(px - 5.0, py - 5.0, 10.0, 10.0),
            Color::new(0.9, 0.85, 0.7, 1.0),
        );

        // HUD
        draw_hud(ctx, player);

        // Dialogue-Box (über allem)
        if self.in_dialogue {
            dialogue_ui::draw_dialogue_box(ctx, &self.dialogue, player, locale);
        }

        // Controls-Hinweis wenn kein Dialog aktiv
        if !self.in_dialogue {
            ctx.draw_text(
                &locale.get("meridian_controls"),
                8.0,
                258.0,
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
            speaker: "Orin",
            text: "Amigo! Gut, dass du da bist. Die Fäden... sie werden dünner.",
            choices: [],
            next: Some("orin_explain"),
        ),
        (
            id: "orin_explain",
            speaker: "Orin",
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
            speaker: "Orin",
            text: "Dein Arm... er wächst. Mit jeder Welt die du durchquerst. Sei vorsichtig – der Faden gibt, aber er nimmt auch.",
            choices: [],
            next: Some("orin_farewell"),
            sets_flag: Some("talked_about_arm"),
        ),
        (
            id: "orin_advice",
            speaker: "Orin",
            text: "Kippfels ist nah und die Schwerkraft dort... flexibel. Oder Rostgarten – aber du brauchst einen Gravitit-Kristall dafür.",
            choices: [],
            next: Some("orin_farewell"),
        ),
        (
            id: "orin_farewell",
            speaker: "Orin",
            text: "Geh. Und komm zurück, wenn du Antworten brauchst.",
            choices: [],
        ),
        (
            id: "shop_intro",
            speaker: "Händlerin",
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
            speaker: "Händlerin",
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
            speaker: "Händlerin",
            text: "Hier, ein frischer Heiltrank! Pass auf dich auf da draußen.",
            choices: [],
            gives_item: Some("health_potion"),
            gold_change: -10,
        ),
        (
            id: "loom_guard",
            speaker: "Loom-Wächter",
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
            speaker: "Loom-Wächter",
            text: "Mögen die Fäden dich sicher führen.",
            choices: [],
        ),
    ],
)"#;
