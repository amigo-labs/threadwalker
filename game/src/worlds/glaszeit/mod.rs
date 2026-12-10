// Welt 11: Glaszeit (Rätsel mit drei Zeitebenen)
//
// Kern-Mechanik: Amigo wechselt zwischen Vergangenheit, Gegenwart und
// Zukunft. Jede Zeit hat ihre eigenen Hindernisse; ein Samen, in der
// Vergangenheit gepflanzt, wird später zur Brücke. Am Zeitkristall wählt er,
// wen der Kristall rettet.
//
// Cross-World: verriegelt durch das Stimmsiegel aus dem Parlament.
// Belohnung: Glaserinnerung (schaltet den Inversen Meridian frei).
//
// Spec: docs/specs/glaszeit.md

use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

const TILE: f32 = 32.0;
/// Linke obere Ecke des Raums im Entwurfsbereich.
const ORIGIN: (f32, f32) = (0.0, 7.0);
const PLAYER_SPEED: f32 = 4.0 * TILE;
const PLAYER_HALF: f32 = 10.0;
const FIGURE: f32 = 64.0;
/// Nach der Wahl vergehen 3 Sekunden bis zum Abschluss (AC-06).
const CHOICE_TICKS: u32 = 180;
const NOTICE_TICKS: u32 = 120;

pub const LEVEL_NAME: &str = "glaszeit";
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/glaszeit.amigo");
const ERA_LAYERS: [&str; 3] = ["vergangenheit", "gegenwart", "zukunft"];
const ENTITIES: [&str; 6] = [
    "player_spawn",
    "samen",
    "beet",
    "bruecke",
    "kristall_kind",
    "kristall_klang",
];

const TILESET: &str = "glaszeit/tiles";
const FRAME_BRIDGE: usize = 9;
const FRAME_BEET: usize = 10;

pub const SPRITES: [(&str, u32, u32); 5] = [
    ("amigo", 64, 64),
    (TILESET, 352, 32),
    ("glaszeit/samen", 32, 32),
    ("glaszeit/kristall_kind", 32, 48),
    ("glaszeit/kristall_klang", 32, 48),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

/// Die drei Zeiten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Era {
    Past,
    Present,
    Future,
}

impl Era {
    const ALL: [Era; 3] = [Era::Past, Era::Present, Era::Future];

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Child,
    Klangwesen,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GlasInput {
    dx: f32,
    dy: f32,
    era: Option<Era>,
    cycle: bool,
    action: bool,
}

pub struct GlaszeitWorld {
    width: i32,
    height: i32,
    walls: Vec<bool>,
    /// Hindernis-Kachel je Zeit und Feld (0 = frei).
    blocks: [Vec<u16>; 3],
    seed_cell: (i32, i32),
    beet: (i32, i32),
    bridge: (i32, i32),
    kind_cell: (i32, i32),
    klang_cell: (i32, i32),

    px: f32,
    py: f32,
    facing_left: bool,
    era: Era,
    switches: u32,
    carrying: bool,
    seed_taken: bool,
    planted: bool,
    choice: Option<(Choice, u32)>,
    notice: Option<u32>,
    action_armed: bool,
    anim: AnimPlayer,
}

impl Default for GlaszeitWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn center((c, r): (i32, i32)) -> (f32, f32) {
    (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0)
}

fn cell_of(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

impl GlaszeitWorld {
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|l| Self::from_level(&l)) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("Glaszeit: eingebettetes Level unbrauchbar ({e}), leerer Raum");
                Self::empty_room()
            }
        }
    }

    pub fn from_level(level: &LoadedLevel) -> Result<Self, String> {
        if level.tile_size as f32 != TILE {
            return Err(format!(
                "Feldgröße {} statt {}",
                level.tile_size, TILE as u32
            ));
        }
        if !level.has_solid_layers() {
            return Err(NO_SOLID_LAYER.into());
        }
        let (width, height) = (level.width as i32, level.height as i32);
        let cells = (width * height) as usize;
        let mut found = [(0, 0); 6];
        for (slot, kind) in found.iter_mut().zip(ENTITIES) {
            *slot = match level.spawn_points(kind).as_slice() {
                [(x, y)] => {
                    let (c, r) = cell_of(*x, *y);
                    (c.clamp(0, width - 1), r.clamp(0, height - 1))
                }
                [] => return Err(format!("Entity `{kind}` fehlt")),
                more => return Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            };
        }
        let era = |name: &str| match level.find_layer(name) {
            Some(l) if l.tiles.len() == cells => l.tiles.clone(),
            _ => vec![0; cells],
        };
        Ok(Self::assemble(
            (width, height),
            level.solid_grid(),
            [era(ERA_LAYERS[0]), era(ERA_LAYERS[1]), era(ERA_LAYERS[2])],
            found,
        ))
    }

    fn empty_room() -> Self {
        let (width, height) = (15, 8);
        let cells = (width * height) as usize;
        let walls = (0..cells as i32)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                c == 0 || r == 0 || c == width - 1 || r == height - 1
            })
            .collect();
        Self::assemble(
            (width, height),
            walls,
            [vec![0; cells], vec![0; cells], vec![0; cells]],
            [(1, 1), (2, 5), (8, 3), (9, 3), (12, 2), (12, 5)],
        )
    }

    fn assemble(
        (width, height): (i32, i32),
        walls: Vec<bool>,
        blocks: [Vec<u16>; 3],
        [start, seed_cell, beet, bridge, kind_cell, klang_cell]: [(i32, i32); 6],
    ) -> Self {
        let (px, py) = center(start);
        Self {
            width,
            height,
            walls,
            blocks,
            seed_cell,
            beet,
            bridge,
            kind_cell,
            klang_cell,
            px,
            py,
            facing_left: false,
            era: Era::Present,
            switches: 0,
            carrying: false,
            seed_taken: false,
            planted: false,
            choice: None,
            notice: None,
            action_armed: false,
            anim: AnimPlayer::new(ANIM_STAND),
        }
    }

    fn reload_from_disk(&mut self, ctx: &GameContext) {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|l| Self::from_level(&l))
        {
            Ok(w) => *self = w,
            Err(e) => eprintln!("Glaszeit: Level nicht übernommen ({e})"),
        }
    }

    fn index(&self, (c, r): (i32, i32)) -> Option<usize> {
        (c >= 0 && r >= 0 && c < self.width && r < self.height)
            .then(|| (r * self.width + c) as usize)
    }

    /// Die Hindernis-Kachel eines Felds in einer Zeit (0 = frei). Die
    /// gepflanzte Brücke macht ihr Feld in Gegenwart und Zukunft frei (AC-05).
    fn block_in(&self, era: Era, cell: (i32, i32)) -> u16 {
        if self.planted && cell == self.bridge && era != Era::Past {
            return 0;
        }
        self.index(cell).map_or(0, |i| self.blocks[era.index()][i])
    }

    fn blocked_in(&self, era: Era, cell: (i32, i32)) -> bool {
        match self.index(cell) {
            None => true,
            Some(i) => self.walls[i] || self.block_in(era, cell) != 0,
        }
    }

    fn box_fits(&self, era: Era) -> bool {
        !box_overlaps_solid(
            (self.px, self.py),
            (PLAYER_HALF, PLAYER_HALF),
            TILE as u32,
            |c, r| self.blocked_in(era, (c, r)),
        )
    }

    fn player_cell(&self) -> (i32, i32) {
        cell_of(self.px, self.py)
    }

    fn switch_to(&mut self, era: Era) {
        if era == self.era {
            return;
        }
        if self.box_fits(era) {
            self.era = era;
            self.switches += 1;
        } else {
            self.notice = Some(NOTICE_TICKS);
        }
    }

    fn stars(&self) -> u8 {
        match self.switches {
            0..=8 => 3,
            9..=14 => 2,
            _ => 1,
        }
    }

    fn step(&mut self, input: GlasInput, player: &mut PlayerData) -> WorldAction {
        if let Some(t) = &mut self.notice {
            *t = t.saturating_sub(1);
            if *t == 0 {
                self.notice = None;
            }
        }
        if !input.action {
            self.action_armed = true;
        }
        if let Some((choice, t)) = self.choice {
            if t + 1 >= CHOICE_TICKS {
                if !player.worlds_completed.contains("glaszeit") {
                    player.inventory.add("glass_memory", 1);
                }
                return WorldAction::Complete {
                    stars: self.stars(),
                };
            }
            self.choice = Some((choice, t + 1));
            return WorldAction::Continue;
        }

        // --- Zeitwechsel (AC-03) ---
        if let Some(era) = input.era {
            self.switch_to(era);
        } else if input.cycle {
            self.switch_to(Era::ALL[(self.era.index() + 1) % 3]);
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
            let era = self.era;
            let moved = move_box(
                (self.px, self.py),
                delta,
                (PLAYER_HALF, PLAYER_HALF),
                TILE as u32,
                |c, r| self.blocked_in(era, (c, r)),
            );
            (self.px, self.py) = (moved.x, moved.y);
        }

        // --- Samen (AC-04, AC-05) ---
        let here = self.player_cell();
        if self.era == Era::Past && !self.seed_taken && here == self.seed_cell {
            self.seed_taken = true;
            self.carrying = true;
        }
        if input.action && self.action_armed {
            let near_beet = (here.0 - self.beet.0).abs() <= 1 && (here.1 - self.beet.1).abs() <= 1;
            if self.carrying && self.era == Era::Past && near_beet {
                self.carrying = false;
                self.planted = true;
            } else if here == self.kind_cell || here == self.klang_cell {
                // --- Die Wahl am Kristall (AC-06) ---
                let choice = if here == self.kind_cell {
                    Choice::Child
                } else {
                    Choice::Klangwesen
                };
                let (flag, rival) = match choice {
                    Choice::Child => ("glaszeit_saved_child", "glaszeit_saved_klangwesen"),
                    Choice::Klangwesen => ("glaszeit_saved_klangwesen", "glaszeit_saved_child"),
                };
                player.set_choice(flag, rival);
                player.set_flag("vela_experiment_witnessed");
                player.set_flag("vela_question_4");
                self.choice = Some((choice, 0));
            }
        }
        WorldAction::Continue
    }

    fn px_of((c, r): (i32, i32)) -> (f32, f32) {
        (ORIGIN.0 + c as f32 * TILE, ORIGIN.1 + r as f32 * TILE)
    }
}

impl World for GlaszeitWorld {
    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        h.f(self.px)
            .f(self.py)
            .b(self.facing_left)
            .dbg(&self.era)
            .u(u64::from(self.switches))
            .b(self.carrying)
            .b(self.seed_taken)
            .b(self.planted)
            .dbg(&self.choice)
            .dbg(&self.notice)
            .b(self.action_armed);
        Some(h.finish())
    }

    fn init(&mut self, ctx: &mut GameContext) {
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&ENTITIES);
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
        player.worlds_visited.insert("glaszeit".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = GlasInput::default();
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
        input.era = if input::pressed(ctx, act::SLOT_1) {
            Some(Era::Past)
        } else if input::pressed(ctx, act::SLOT_2) {
            Some(Era::Present)
        } else if input::pressed(ctx, act::SLOT_3) {
            Some(Era::Future)
        } else {
            None
        };
        input.cycle = input::pressed(ctx, act::NEXT);
        input.action = input::pressed(ctx, act::ACTION);
        if !(input::held(ctx, act::ACTION)) {
            self.action_armed = true;
        }
        let action = self.step(input, player);
        self.anim.advance(ctx.assets.animations());
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let bg = match self.era {
            Era::Past => Color::new(0.16, 0.12, 0.08, 1.0),
            Era::Present => Color::new(0.08, 0.1, 0.14, 1.0),
            Era::Future => Color::new(0.06, 0.06, 0.09, 1.0),
        };
        ctx.draw_rect(crate::view_rect(), bg);
        for r in 0..self.height {
            for c in 0..self.width {
                let (x, y) = Self::px_of((c, r));
                let i = (r * self.width + c) as usize;
                let block = self.block_in(self.era, (c, r));
                let frame = if self.walls[i] {
                    3
                } else if block != 0 {
                    (block as usize).saturating_sub(1).clamp(3, 8)
                } else if self.planted && (c, r) == self.bridge && self.era != Era::Past {
                    FRAME_BRIDGE
                } else if (c, r) == self.beet && self.era == Era::Past {
                    FRAME_BEET
                } else {
                    self.era.index()
                };
                let before = ctx.sprites.len();
                ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |_| {});
                if ctx.sprites.len() == before {
                    let col = if self.walls[i] || block != 0 {
                        Color::new(0.3, 0.32, 0.4, 1.0)
                    } else {
                        Color::new(0.55, 0.6, 0.66, 1.0)
                    };
                    ctx.draw_rect(Rect::new(x, y, TILE - 1.0, TILE - 1.0), col);
                }
            }
        }
        // Samen (nur in der Vergangenheit, solange er liegt).
        if self.era == Era::Past && !self.seed_taken {
            let (x, y) = Self::px_of(self.seed_cell);
            sprite_or(ctx, "glaszeit/samen", x, y, false, |ctx| {
                ctx.draw_rect(
                    Rect::new(x + 11.0, y + 12.0, 10.0, 12.0),
                    Color::new(0.6, 0.4, 0.2, 1.0),
                );
            });
        }
        for (cell, name) in [
            (self.kind_cell, "glaszeit/kristall_kind"),
            (self.klang_cell, "glaszeit/kristall_klang"),
        ] {
            let (x, y) = Self::px_of(cell);
            sprite_or(ctx, name, x, y + TILE - 48.0, false, |ctx| {
                ctx.draw_rect(
                    Rect::new(x + 8.0, y - 10.0, 16.0, 40.0),
                    Color::new(0.7, 0.85, 1.0, 1.0),
                );
            });
        }
        // Amigo.
        let (x, foot) = (ORIGIN.0 + self.px, ORIGIN.1 + self.py + PLAYER_HALF);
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
                    foot - 2.0 * PLAYER_HALF,
                    2.0 * PLAYER_HALF,
                    2.0 * PLAYER_HALF,
                ),
                Color::new(0.9, 0.85, 0.7, 1.0),
            );
        }
        if self.carrying {
            sprite_or(
                ctx,
                "glaszeit/samen",
                x - 16.0,
                foot - FIGURE - 24.0,
                false,
                |ctx| {
                    ctx.draw_rect(
                        Rect::new(x - 5.0, foot - FIGURE - 12.0, 10.0, 10.0),
                        Color::new(0.6, 0.4, 0.2, 1.0),
                    );
                },
            );
        }

        // --- HUD ---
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
        draw_hud(ctx, player, "Glaszeit", &Genre::PuzzleAdventure, locale);
        let text = Color::new(0.9, 0.92, 0.98, 0.95);
        let era = match self.era {
            Era::Past => locale.get("glaszeit_era_past"),
            Era::Present => locale.get("glaszeit_era_present"),
            Era::Future => locale.get("glaszeit_era_future"),
        };
        ctx.draw_text(&era, 120.0, crate::HUD_ROW1, text);
        let mut line = locale.get_fmt(
            "glaszeit_switches",
            &[("count", &self.switches.to_string())],
        );
        if self.carrying {
            line = format!("{line}  {}", locale.get("glaszeit_seed"));
        }
        ctx.draw_text(
            &line,
            120.0,
            crate::HUD_ROW2,
            Color::new(0.8, 0.84, 0.9, 0.9),
        );
        if let Some((choice, _)) = self.choice {
            let msg = match choice {
                Choice::Child => locale.get("glaszeit_chose_child"),
                Choice::Klangwesen => locale.get("glaszeit_chose_klang"),
            };
            ctx.draw_rect(
                Rect::new(20.0, 108.0, 440.0, 26.0),
                Color::new(0.02, 0.03, 0.06, 0.8),
            );
            ctx.draw_text(&msg, 28.0, 116.0, Color::new(1.0, 0.95, 0.8, 1.0));
        } else if self.notice.is_some() {
            ctx.draw_text(
                &locale.get("glaszeit_blocked"),
                100.0,
                116.0,
                Color::new(1.0, 0.85, 0.7, 1.0),
            );
        }
        ctx.draw_text(
            &locale.get("glaszeit_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.5, 0.5, 0.56, 0.75),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        let side = if self.facing_left { 22.0 } else { -22.0 };
        Some((ORIGIN.0 + self.px + side, ORIGIN.1 + self.py - 40.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;
    use std::collections::{HashMap, VecDeque};

    fn idle() -> GlasInput {
        GlasInput::default()
    }

    fn era(e: Era) -> GlasInput {
        GlasInput {
            era: Some(e),
            ..idle()
        }
    }

    fn act() -> GlasInput {
        GlasInput {
            action: true,
            ..idle()
        }
    }

    fn place(w: &mut GlaszeitWorld, cell: (i32, i32)) {
        (w.px, w.py) = center(cell);
    }

    #[test]
    fn ac01_start_in_the_present_on_the_spawn() {
        let w = GlaszeitWorld::new();
        assert_eq!(
            (w.player_cell(), w.era, w.switches),
            ((1, 1), Era::Present, 0)
        );
        assert!(!w.carrying && !w.planted);
    }

    #[test]
    fn ac02_each_era_has_its_own_obstacles() {
        let w = GlaszeitWorld::new();
        // Die Lücke in der Mauer: Tür heute, Geröll später, frei früher.
        assert!(w.blocked_in(Era::Present, (4, 3)));
        assert!(w.blocked_in(Era::Future, (4, 3)));
        assert!(!w.blocked_in(Era::Past, (4, 3)));
        // Der Fluss: früher und heute Wasser, später trocken.
        assert!(w.blocked_in(Era::Past, (7, 2)) && w.blocked_in(Era::Present, (7, 2)));
        assert!(!w.blocked_in(Era::Future, (7, 2)));
        // Mauern überall.
        for e in Era::ALL {
            assert!(w.blocked_in(e, (4, 1)));
        }
    }

    #[test]
    fn ac02_amigo_walks_four_fields_a_second_and_obstacles_stop_him() {
        let mut p = PlayerData::default();
        let down = GlasInput { dy: 1.0, ..idle() };
        let mut w = GlaszeitWorld::new();
        let y0 = w.py;
        for _ in 0..30 {
            w.step(down, &mut p);
        }
        assert!(
            (w.py - y0 - 2.0 * TILE).abs() < 0.5,
            "eine halbe Sekunde = zwei Felder, war {}",
            w.py - y0
        );
        // Heute versperrt die Tür (4, 3) den Weg nach rechts, früher nicht.
        let right = GlasInput { dx: 1.0, ..idle() };
        let mut w = GlaszeitWorld::new();
        place(&mut w, (3, 3));
        for _ in 0..60 {
            w.step(right, &mut p);
        }
        assert_eq!(w.player_cell(), (3, 3), "die Tür hält Amigo auf");
        let mut w = GlaszeitWorld::new();
        place(&mut w, (3, 3));
        w.era = Era::Past;
        for _ in 0..30 {
            w.step(right, &mut p);
        }
        assert!(w.player_cell().0 >= 5, "früher ist die Lücke offen");
    }

    #[test]
    fn ac03_switching_needs_a_free_box_and_counts() {
        let mut w = GlaszeitWorld::new();
        let mut p = PlayerData::default();
        w.step(era(Era::Future), &mut p);
        assert_eq!((w.era, w.switches), (Era::Future, 1));
        w.step(
            GlasInput {
                cycle: true,
                ..idle()
            },
            &mut p,
        );
        assert_eq!(w.era, Era::Past, "Tab: nach der Zukunft die Vergangenheit");
        // Im trockenen Flussbett der Zukunft stehend kein Wechsel zurück.
        w.era = Era::Future;
        place(&mut w, (7, 2));
        w.step(era(Era::Present), &mut p);
        assert_eq!((w.era, w.switches), (Era::Future, 2));
        assert!(w.notice.is_some());
        // Dieselbe Zeit noch einmal: zählt nicht.
        w.step(era(Era::Future), &mut p);
        assert_eq!(w.switches, 2);
    }

    #[test]
    fn ac04_ac05_the_seed_lies_in_the_past_and_grows_into_a_bridge() {
        let mut w = GlaszeitWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        let seed = w.seed_cell;
        place(&mut w, seed);
        w.step(idle(), &mut p);
        assert!(!w.carrying, "in der Gegenwart liegt dort nichts");
        w.era = Era::Past;
        w.step(idle(), &mut p);
        assert!(w.carrying);
        assert!(w.blocked_in(Era::Present, w.bridge));
        // Pflanzen geht nur in der Vergangenheit neben dem Beet.
        let beet = w.beet;
        place(&mut w, beet);
        w.era = Era::Present;
        w.step(act(), &mut p);
        assert!(!w.planted);
        w.era = Era::Past;
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert!(w.planted && !w.carrying);
        assert!(!w.blocked_in(Era::Present, w.bridge));
        assert!(!w.blocked_in(Era::Future, w.bridge));
        assert!(
            w.blocked_in(Era::Past, w.bridge),
            "früher wächst dort die Hecke"
        );
    }

    /// Nur die erste Wahl zählt, auch über Besuche hinweg: Wer beim zweiten
    /// Mal den anderen Sockel nimmt, hatte vorher beide Flags, und das
    /// Archiv wertete dann immer das Kind.
    #[test]
    fn a_second_visit_does_not_overturn_the_first_choice() {
        let mut p = PlayerData::default();
        for first in [true, false] {
            let mut w = GlaszeitWorld::new();
            w.step(idle(), &mut p);
            let target = if first { w.klang_cell } else { w.kind_cell };
            place(&mut w, target);
            w.step(act(), &mut p);
        }
        assert!(p.has_flag("glaszeit_saved_klangwesen"));
        assert!(!p.has_flag("glaszeit_saved_child"));
    }

    #[test]
    fn ac06_ac07_ac08_the_choice_sets_flags_and_completes_with_stars() {
        for (switches, stars, cell_of_choice) in [(4, 3, true), (12, 2, false), (15, 1, true)] {
            let mut w = GlaszeitWorld::new();
            let mut p = PlayerData::default();
            w.switches = switches;
            w.step(idle(), &mut p);
            let target = if cell_of_choice {
                w.kind_cell
            } else {
                w.klang_cell
            };
            place(&mut w, target);
            w.step(act(), &mut p);
            let flag = if cell_of_choice {
                "glaszeit_saved_child"
            } else {
                "glaszeit_saved_klangwesen"
            };
            assert!(p.has_flag(flag) && p.has_flag("vela_question_4"));
            assert!(p.has_flag("vela_experiment_witnessed"));
            let mut result = WorldAction::Continue;
            for _ in 0..CHOICE_TICKS {
                result = w.step(act(), &mut p);
            }
            assert_eq!(result, WorldAction::Complete { stars });
            assert_eq!(p.inventory.count("glass_memory"), 1);
            let other = if cell_of_choice {
                "glaszeit_saved_klangwesen"
            } else {
                "glaszeit_saved_child"
            };
            assert!(!p.has_flag(other), "nur die erste Wahl zählt");
        }
        let mut p = PlayerData::default();
        p.record_world_completion("glaszeit", 3);
        let mut w = GlaszeitWorld::new();
        w.step(idle(), &mut p);
        let kind = w.kind_cell;
        place(&mut w, kind);
        w.step(act(), &mut p);
        for _ in 0..CHOICE_TICKS {
            w.step(idle(), &mut p);
        }
        assert!(
            !p.inventory.has("glass_memory"),
            "keine zweite Glaserinnerung"
        );
    }

    // --- AC-09: Referenzspieler -------------------------------------------

    fn steer(w: &GlaszeitWorld, goal: (i32, i32)) -> (f32, f32) {
        let from = w.player_cell();
        if from == goal {
            let (tx, ty) = center(goal);
            let (dx, dy) = (tx - w.px, ty - w.py);
            return (
                if dx.abs() > 2.5 { dx.signum() } else { 0.0 },
                if dy.abs() > 2.5 { dy.signum() } else { 0.0 },
            );
        }
        let mut prev = HashMap::from([(from, from)]);
        let mut queue = VecDeque::from([from]);
        while let Some(c) = queue.pop_front() {
            if c == goal {
                break;
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + dc, c.1 + dr);
                if !prev.contains_key(&n) && !w.blocked_in(w.era, n) {
                    prev.insert(n, c);
                    queue.push_back(n);
                }
            }
        }
        let Some(mut step) = prev.get(&goal).map(|_| goal) else {
            return (0.0, 0.0);
        };
        while prev[&step] != from {
            step = prev[&step];
        }
        let (tx, ty) = center(step);
        let (dx, dy) = (tx - w.px, ty - w.py);
        (
            if dx.abs() > 2.5 { dx.signum() } else { 0.0 },
            if dy.abs() > 2.5 { dy.signum() } else { 0.0 },
        )
    }

    enum Goal {
        Era(Era),
        Walk((i32, i32)),
        Act,
    }

    impl crate::replay::ReplayWorld for GlaszeitWorld {
        type Input = GlasInput;

        fn replay_step(&mut self, input: GlasInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    /// AC-09: Der Referenzspieler; seine Eingaben laufen über das Band
    /// (Spec replays).
    fn reference_run() -> crate::replay::Recording<GlasInput> {
        let mut w = GlaszeitWorld::new();
        let mut p = PlayerData::default();
        let mut tape = crate::replay::Tape::new(&p);
        let plan = [
            Goal::Era(Era::Past),
            Goal::Walk(w.seed_cell),
            Goal::Walk((6, 3)),
            Goal::Era(Era::Future),
            Goal::Walk((8, 3)),
            Goal::Era(Era::Past),
            Goal::Act,
            Goal::Era(Era::Future),
            Goal::Walk(w.kind_cell),
            Goal::Act,
        ];
        let mut i = 0;
        for tick in 0..6000 {
            let input = match plan.get(i) {
                Some(Goal::Era(e)) => {
                    i += 1;
                    era(*e)
                }
                Some(Goal::Walk(goal)) => {
                    let (dx, dy) = steer(&w, *goal);
                    if (dx, dy) == (0.0, 0.0) && w.player_cell() == *goal {
                        i += 1;
                    }
                    GlasInput { dx, dy, ..idle() }
                }
                Some(Goal::Act) if tick % 2 == 0 => {
                    i += 1;
                    act()
                }
                _ => idle(),
            };
            if let WorldAction::Complete { stars } = tape.step(&mut w, input, &mut p) {
                assert_eq!((stars, w.switches), (3, 4));
                assert!(p.inventory.has("glass_memory"));
                return tape.finish();
            }
        }
        panic!(
            "nicht gelöst: Schritt {i}, Feld {:?}, Zeit {:?}",
            w.player_cell(),
            w.era
        );
    }

    #[test]
    fn ac09_a_reference_player_solves_the_room_with_four_shifts() {
        reference_run();
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_glaszeit_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("glaszeit", &fresh, GlaszeitWorld::new);
    }

    #[test]
    fn ac09_without_shifting_the_pedestals_stay_out_of_reach() {
        let w = GlaszeitWorld::new();
        let mut seen = std::collections::HashSet::from([w.player_cell()]);
        let mut queue = VecDeque::from([w.player_cell()]);
        while let Some(c) = queue.pop_front() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + dc, c.1 + dr);
                if !w.blocked_in(Era::Present, n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        assert!(!seen.contains(&w.kind_cell) && !seen.contains(&w.klang_cell));
    }

    // --- AC-11, AC-12 ------------------------------------------------------

    #[test]
    fn ac11_the_level_file_is_valid_and_bad_ones_are_rejected() {
        amigo_engine::amigo_core::level::level_from_str(LEVEL_SOURCE).expect("Editor liest sie");
        let reason = |src: String| match load_level_from_str(&src)
            .and_then(|l| GlaszeitWorld::from_level(&l))
        {
            Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
            Err(e) => e,
        };
        for kind in ENTITIES {
            let src = LEVEL_SOURCE.replacen(&format!("\"{kind}\""), "\"niemand\"", 1);
            assert!(reason(src).contains(kind), "{kind}");
        }
        assert!(
            reason(LEVEL_SOURCE.replacen("solid: true", "solid: false", 1)).contains("feste Ebene")
        );
        assert!(
            reason(LEVEL_SOURCE.replacen("tile_size: 32", "tile_size: 16", 1))
                .contains("Feldgröße")
        );
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "kein-ordner");
        GlaszeitWorld::new().init(&mut ctx);
        assert_eq!(ctx.editor_hints().level.as_deref(), Some(LEVEL_NAME));
        assert_eq!(ctx.editor_hints().entity_types.len(), ENTITIES.len());
    }

    #[test]
    fn ac12_eras_draw_differently_and_fall_back_to_rectangles() {
        let draw = |w: &GlaszeitWorld, ctx: &GameContext| {
            let mut sprites: Vec<SpriteInstance> = Vec::new();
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
        };
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        for (k, (name, w, h)) in SPRITES.iter().enumerate() {
            ctx.register_sprite_texture(name.to_string(), TextureId(990 + k as u32), *w, *h);
        }
        let mut w = GlaszeitWorld::new();
        let present = draw(&w, &ctx);
        w.era = Era::Past;
        let past = draw(&w, &ctx);
        assert_ne!(present[0].tint.r, past[0].tint.r, "andere Grundfarbe");
        let seeds =
            |l: &[SpriteInstance]| l.iter().filter(|s| s.texture_id == TextureId(992)).count();
        assert_eq!(
            (seeds(&present), seeds(&past)),
            (0, 1),
            "der Samen liegt nur früher"
        );
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        assert!(draw(&w, &bare).iter().all(|s| s.texture_id == TextureId(0)));

        // Kacheln aus glaszeit/tiles: Bild je Feld nach Zeit (AC-12).
        let frames = SPRITES[1].1 as f32 / TILE;
        let strip = (0..frames as u32)
            .map(|i| SpriteFrame {
                x: i * 32,
                y: 0,
                w: 32,
                h: 32,
                uv: Rect::new(i as f32 / frames, 0.0, 1.0 / frames, 1.0),
                origin: [0.0, 0.0],
            })
            .collect();
        ctx.register_sprite(
            TILESET.to_string(),
            SpriteEntry {
                texture: TextureId(991),
                size: (SPRITES[1].1, SPRITES[1].2),
                frames: strip,
                atlas: false,
            },
        );
        let frame_at = |l: &[SpriteInstance], cell: (i32, i32)| {
            let (x, y) = GlaszeitWorld::px_of(cell);
            l.iter()
                .find(|s| {
                    s.texture_id == TextureId(991) && (s.x - x).abs() < 0.5 && (s.y - y).abs() < 0.5
                })
                .map(|s| (s.uv_x * frames).round() as usize)
        };
        let mut w = GlaszeitWorld::new();
        let mut by_era = Vec::new();
        for e in Era::ALL {
            w.era = e;
            by_era.push(draw(&w, &ctx));
        }
        let floors: Vec<_> = by_era.iter().map(|l| frame_at(l, (1, 1))).collect();
        assert_eq!(floors, vec![Some(0), Some(1), Some(2)], "Boden je Zeit");
        let door = frame_at(&by_era[1], (4, 3)).expect("Tür gezeichnet");
        assert!((3..=8).contains(&door), "heute steht die Tür");
        assert_eq!(frame_at(&by_era[0], (4, 3)), Some(0), "früher frei");
        assert_eq!(
            frame_at(&by_era[0], w.beet),
            Some(FRAME_BEET),
            "Beet früher"
        );
        assert_ne!(frame_at(&by_era[1], w.beet), Some(FRAME_BEET));
        w.planted = true;
        w.era = Era::Present;
        let planted = draw(&w, &ctx);
        assert_eq!(frame_at(&planted, w.bridge), Some(FRAME_BRIDGE), "Brücke");
        // Amigo und die beiden Kristall-Sockel als Sprites.
        for id in [990, 993, 994] {
            assert_eq!(
                planted
                    .iter()
                    .filter(|s| s.texture_id == TextureId(id))
                    .count(),
                1,
                "Sprite {id}"
            );
        }
        assert!(w.companion_pos(&PlayerData::default()).is_some());
    }
}
