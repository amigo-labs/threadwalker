use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::story::dialogue::DialogueRunner;
use crate::systems::localization::GameLocale;
use crate::ui::dialogue_ui;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction};

// ---------------------------------------------------------------------------
// Meridian – Die Stadt zwischen den Fäden (Hub/RPG)
// ---------------------------------------------------------------------------

const MAP_W: u32 = 30;
const MAP_H: u32 = 17;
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

/// Gebäude als Feldbereiche (x0, x1, y0, y1), obere Grenze ausgeschlossen.
const HOUSE: (u32, u32, u32, u32) = (3, 8, 3, 6);
const FOUNTAIN: (u32, u32, u32, u32) = (13, 17, 7, 10);
const PORTAL: (u32, u32, u32, u32) = (26, 29, 7, 10);

fn in_area(area: (u32, u32, u32, u32), x: u32, y: u32) -> bool {
    (area.0..area.1).contains(&x) && (area.2..area.3).contains(&y)
}

/// Sprites von Meridian mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 12] = [
    ("amigo", 64, 64),
    ("meridian/pflaster_0", 32, 32),
    ("meridian/pflaster_1", 32, 32),
    ("meridian/pflaster_2", 32, 32),
    ("meridian/mauer_0", 32, 32),
    ("meridian/mauer_1", 32, 32),
    ("meridian/dach", 32, 32),
    ("meridian/brunnen", 128, 96),
    ("meridian/portal", 96, 96),
    ("meridian/orin", 64, 64),
    ("meridian/haendlerin", 64, 64),
    ("meridian/waechter", 64, 64),
];
const PFLASTER: [&str; 3] = [
    "meridian/pflaster_0",
    "meridian/pflaster_1",
    "meridian/pflaster_2",
];
const MAUER: [&str; 2] = ["meridian/mauer_0", "meridian/mauer_1"];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

/// Ein NPC in Meridian.
struct Npc {
    name: String,
    /// Sprite-Name unter `assets/sprites/`.
    sprite: &'static str,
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
        // Marktplatz-Brunnen (Mitte), Loom-Portal (rechts)
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                if in_area(HOUSE, x, y) || in_area(FOUNTAIN, x, y) || in_area(PORTAL, x, y) {
                    tiles[(y * MAP_W + x) as usize] = 1;
                }
            }
        }

        let npcs = vec![
            Npc {
                name: "Orin".into(),
                sprite: "meridian/orin",
                x: 9.0 * TILE_SIZE,
                y: 4.0 * TILE_SIZE,
                color: Color::new(0.3, 0.6, 0.9, 1.0),
                dialogue_start: "orin_intro".into(),
            },
            Npc {
                name: "Händlerin".into(),
                sprite: "meridian/haendlerin",
                x: 14.0 * TILE_SIZE,
                y: 12.0 * TILE_SIZE,
                color: Color::new(0.9, 0.7, 0.3, 1.0),
                dialogue_start: "shop_intro".into(),
            },
            Npc {
                name: "Loom-Wächter".into(),
                sprite: "meridian/waechter",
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
            speed: PLAYER_SPEED,
            camera_x: 15.0 * TILE_SIZE,
            camera_y: 14.0 * TILE_SIZE,
            tiles,
            npcs,
            dialogue,
            in_dialogue: false,
            exit_after_dialogue: false,
            anim: AnimPlayer::new(ANIM_STAND),
            facing_left: false,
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
        let half = PLAYER_HALF;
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
        let (mw, mh) = (MAP_W as f32 * TILE_SIZE, MAP_H as f32 * TILE_SIZE);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }
}

impl World for MeridianWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        self.anim.advance(ctx.assets.animations());

        // Dialog-Input hat Priorität
        if self.in_dialogue {
            self.set_anim(ANIM_STAND);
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

        self.walk(dx, dy);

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

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();

        // Hintergrund
        ctx.draw_rect(crate::view_rect(), Color::new(0.12, 0.10, 0.08, 1.0));

        // Felder zeichnen
        for ty in 0..MAP_H {
            for tx in 0..MAP_W {
                let px = tx as f32 * TILE_SIZE - cam_x;
                let py = ty as f32 * TILE_SIZE - cam_y;

                // Nur sichtbare Felder zeichnen
                if !(crate::VIEW_LEFT - TILE_SIZE..=crate::VIEW_RIGHT).contains(&px)
                    || !(crate::VIEW_TOP - TILE_SIZE..=crate::VIEW_BOTTOM).contains(&py)
                {
                    continue;
                }
                let rect = Rect::new(px, py, TILE_SIZE, TILE_SIZE);
                let variant = (tx * 7 + ty * 13) as usize;
                let solid = self.tiles[(ty * MAP_W + tx) as usize] != 0;
                if in_area(HOUSE, tx, ty) {
                    sprite_or(ctx, "meridian/dach", px, py, false, |ctx| {
                        ctx.draw_rect(rect, Color::new(0.2, 0.25, 0.35, 1.0));
                    });
                } else if solid && !in_area(FOUNTAIN, tx, ty) && !in_area(PORTAL, tx, ty) {
                    sprite_or(ctx, MAUER[variant % MAUER.len()], px, py, false, |ctx| {
                        ctx.draw_rect(rect, Color::new(0.25, 0.20, 0.18, 1.0));
                    });
                } else {
                    // Pflaster, auch unter Brunnen und Portal.
                    sprite_or(
                        ctx,
                        PFLASTER[variant % PFLASTER.len()],
                        px,
                        py,
                        false,
                        |ctx| {
                            ctx.draw_rect(rect, Color::new(0.18, 0.15, 0.12, 1.0));
                            ctx.draw_rect(
                                Rect::new(px, py, TILE_SIZE, 1.0),
                                Color::new(0.22, 0.18, 0.15, 0.3),
                            );
                            ctx.draw_rect(
                                Rect::new(px, py, 1.0, TILE_SIZE),
                                Color::new(0.22, 0.18, 0.15, 0.3),
                            );
                        },
                    );
                }
            }
        }

        // Brunnen und Loom-Portal: je ein Sprite über ihren Feldbereich
        for (area, name, color) in [
            (
                FOUNTAIN,
                "meridian/brunnen",
                Color::new(0.25, 0.20, 0.18, 1.0),
            ),
            (PORTAL, "meridian/portal", Color::new(0.3, 0.2, 0.5, 0.8)),
        ] {
            let x = area.0 as f32 * TILE_SIZE - cam_x;
            let y = area.2 as f32 * TILE_SIZE - cam_y;
            let w = (area.1 - area.0) as f32 * TILE_SIZE;
            let h = (area.3 - area.2) as f32 * TILE_SIZE;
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
                let label = &self.npcs[i].name;
                ctx.draw_text(
                    label,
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
        draw_hud(ctx, player, "Meridian", &Genre::Hub, locale);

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

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    const TEX0: u32 = 700;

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
            let (mw, mh) = (MAP_W as f32 * TILE_SIZE, MAP_H as f32 * TILE_SIZE);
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
        let cobbles: usize = PFLASTER.iter().map(|n| all(&list, n).len()).sum();
        assert!(cobbles > 150, "{cobbles} Pflasterfelder");
        assert_eq!(all(&list, "meridian/dach").len(), 15);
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
        let walls: usize = MAUER.iter().map(|n| all(&list, n).len()).sum();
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
}
