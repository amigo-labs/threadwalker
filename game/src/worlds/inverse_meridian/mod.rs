// Welt 12: Der Inverse Meridian (Lügen durchschauen, Orin vergeben)
//
// Kern-Mechanik: Dieselbe Stadt wie Meridian, nur falsch. Fünf Bewohner
// sagen, in welcher Truhe Velas Archivar-Schlüssel liegt; zwei lügen. Das
// Knochenmark aus dem Knochenhain lässt die Lügen summen. Mit dem Schlüssel
// erzählt Orin seine volle Wahrheit, und Amigo vergibt ihm oder geht.
//
// Cross-World: verriegelt durch die Glaserinnerung aus der Glaszeit.
// Belohnung: Inverser Faden (öffnet das Archiv).
//
// Spec: docs/specs/inverser-meridian.md

use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction, NO_SOLID_LAYER};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

const TILE: f32 = 32.0;
const PLAYER_SPEED: f32 = 5.0 * TILE;
const PLAYER_HALF: f32 = 10.0;
const FIGURE: f32 = 64.0;
const FEET: f32 = 10.0;
/// Reichweite fürs Ansprechen und Öffnen (AC-03, AC-05).
const REACH: f32 = 1.5 * TILE;
const END_TICKS: u32 = 180;
const NOTICE_TICKS: u32 = 150;

pub const LEVEL_NAME: &str = "inverse_meridian";
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/inverse_meridian.amigo");
const TILESET: &str = "meridian/tiles";

/// Die fünf Bewohner: Entity-Typ, Sprite, Tönung.
const TOWNSFOLK: [(&str, &str, (f32, f32, f32)); 5] = [
    ("haendler", "meridian/haendlerin", (0.7, 0.55, 0.8)),
    ("wirtin", "meridian/haendlerin", (0.85, 0.5, 0.55)),
    ("waechter", "meridian/waechter", (0.55, 0.5, 0.75)),
    ("dieb", "meridian/orin", (0.8, 0.4, 0.4)),
    ("bettler", "meridian/orin", (0.55, 0.55, 0.6)),
];

pub const SPRITES: [(&str, u32, u32); 7] = [
    ("amigo", 64, 64),
    (TILESET, 192, 32),
    ("meridian/haendlerin", 64, 64),
    ("meridian/waechter", 64, 64),
    ("meridian/orin", 64, 64),
    ("inverse_meridian/truhe", 32, 32),
    ("inverse_meridian/bank", 32, 32),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

#[derive(Clone, Debug)]
struct Townsperson {
    kind: usize,
    x: f32,
    y: f32,
    /// Die Truhe, die sie nennt: 0 = a, 1 = b, 2 = c.
    points_to: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Speech {
    Townsperson(usize),
    OrinWait,
    OrinTruth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Notice {
    Trap,
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Forgive,
    Leave,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct InverseInput {
    dx: f32,
    dy: f32,
    action: bool,
}

pub struct InverseMeridianWorld {
    width: i32,
    height: i32,
    solid: Vec<bool>,
    ground: Vec<usize>,
    start: (f32, f32),
    folk: Vec<Townsperson>,
    /// Truhen a, b, c in Weltpixeln.
    chests: [(f32, f32); 3],
    real_chest: usize,
    orin: (f32, f32),
    bench: (i32, i32),
    door: (i32, i32),

    px: f32,
    py: f32,
    camera_x: f32,
    camera_y: f32,
    facing_left: bool,
    has_key: bool,
    truth_heard: bool,
    mistakes: u32,
    speech: Option<Speech>,
    notice: Option<(Notice, u32)>,
    decision: Option<(Decision, u32)>,
    action_armed: bool,
    anim: AnimPlayer,
}

impl Default for InverseMeridianWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn cell_of(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

fn letter_index(s: &str) -> Option<usize> {
    match s {
        "a" => Some(0),
        "b" => Some(1),
        "c" => Some(2),
        _ => None,
    }
}

impl InverseMeridianWorld {
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|l| Self::from_level(&l)) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("Inverser Meridian: eingebettetes Level unbrauchbar ({e})");
                Self::empty_square()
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
        let one = |kind: &str| -> Result<(f32, f32), String> {
            match level.spawn_points(kind).as_slice() {
                [p] => Ok(*p),
                [] => Err(format!("Entity `{kind}` fehlt")),
                more => Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            }
        };
        let start = one("player_spawn")?;
        let mut folk = Vec::new();
        for (kind, (name, _, _)) in TOWNSFOLK.iter().enumerate() {
            let entity = level
                .find_entities(name)
                .first()
                .copied()
                .ok_or_else(|| format!("Entity `{name}` fehlt"))?;
            let points_to = entity
                .get("zeigt")
                .and_then(letter_index)
                .ok_or_else(|| format!("`{name}` braucht `zeigt` = a, b oder c"))?;
            folk.push(Townsperson {
                kind,
                x: entity.x,
                y: entity.y,
                points_to,
            });
        }
        let mut chests: [Option<(f32, f32)>; 3] = [None; 3];
        let mut real = Vec::new();
        for chest in level.find_entities("truhe") {
            let i = chest
                .get("name")
                .and_then(letter_index)
                .ok_or("`truhe` braucht `name` = a, b oder c")?;
            chests[i] = Some((chest.x, chest.y));
            if chest.get("echt") == Some("ja") {
                real.push(i);
            }
        }
        let chests = match chests {
            [Some(a), Some(b), Some(c)] => [a, b, c],
            _ => return Err("drei Entities `truhe` (a, b, c) erwartet".into()),
        };
        let real_chest = match real.as_slice() {
            [i] => *i,
            _ => return Err("genau eine `truhe` braucht `echt` = ja".into()),
        };
        let orin = one("orin")?;
        let bench = one("bank")?;
        let door = one("tuer")?;
        let cells = (width * height) as usize;
        let ground = match level.find_layer("pflaster") {
            Some(l) if l.tiles.len() == cells => l
                .tiles
                .iter()
                .map(|&t| (t as usize).clamp(1, 3) - 1)
                .collect(),
            _ => vec![0; cells],
        };
        Ok(Self::assemble(
            (width, height),
            (level.solid_grid(), ground),
            start,
            folk,
            (chests, real_chest),
            orin,
            (cell_of(bench.0, bench.1), cell_of(door.0, door.1)),
        ))
    }

    fn empty_square() -> Self {
        let (width, height) = (16, 10);
        let cells = (width * height) as usize;
        let solid = (0..cells as i32)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                c == 0 || r == 0 || c == width - 1 || r == height - 1
            })
            .collect();
        let at = |c: f32, r: f32| (c * TILE + TILE / 2.0, r * TILE + TILE / 2.0);
        let folk = (0..5)
            .map(|kind| Townsperson {
                kind,
                x: at(2.0 + kind as f32 * 2.0, 2.0).0,
                y: at(0.0, 2.0).1,
                points_to: 1,
            })
            .collect();
        Self::assemble(
            (width, height),
            (solid, vec![0; cells]),
            at(8.0, 7.0),
            folk,
            ([at(2.0, 8.0), at(8.0, 4.0), at(13.0, 8.0)], 1),
            at(12.0, 4.0),
            ((13, 4), (14, 7)),
        )
    }

    fn assemble(
        (width, height): (i32, i32),
        (solid, ground): (Vec<bool>, Vec<usize>),
        start: (f32, f32),
        folk: Vec<Townsperson>,
        (chests, real_chest): ([(f32, f32); 3], usize),
        orin: (f32, f32),
        (bench, door): ((i32, i32), (i32, i32)),
    ) -> Self {
        Self {
            width,
            height,
            solid,
            ground,
            start,
            folk,
            chests,
            real_chest,
            orin,
            bench,
            door,
            px: start.0,
            py: start.1,
            camera_x: start.0,
            camera_y: start.1,
            facing_left: false,
            has_key: false,
            truth_heard: false,
            mistakes: 0,
            speech: None,
            notice: None,
            decision: None,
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
            Err(e) => eprintln!("Inverser Meridian: Level nicht übernommen ({e})"),
        }
    }

    fn is_solid(&self, (c, r): (i32, i32)) -> bool {
        c < 0
            || r < 0
            || c >= self.width
            || r >= self.height
            || self.solid[(r * self.width + c) as usize]
    }

    fn near(&self, (x, y): (f32, f32)) -> bool {
        (x - self.px).hypot(y - self.py) <= REACH
    }

    fn liar(&self, i: usize) -> bool {
        self.folk[i].points_to != self.real_chest
    }

    fn stars(&self) -> u8 {
        match self.mistakes {
            0 => 3,
            1 => 2,
            _ => 1,
        }
    }

    fn step(&mut self, input: InverseInput, player: &mut PlayerData) -> WorldAction {
        if let Some((_, t)) = &mut self.notice {
            *t = t.saturating_sub(1);
            if *t == 0 {
                self.notice = None;
            }
        }
        if !input.action {
            self.action_armed = true;
        }
        if let Some((d, t)) = self.decision {
            if t + 1 >= END_TICKS {
                if !player.worlds_completed.contains("inverse_meridian") {
                    player.inventory.add("inverse_thread", 1);
                }
                return WorldAction::Complete {
                    stars: self.stars(),
                };
            }
            self.decision = Some((d, t + 1));
            return WorldAction::Continue;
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
            let moved = move_box(
                (self.px, self.py),
                delta,
                (PLAYER_HALF, PLAYER_HALF),
                TILE as u32,
                |c, r| self.is_solid((c, r)),
            );
            (self.px, self.py) = (moved.x, moved.y);
            // Wer weitergeht, lässt das Gespräch hinter sich.
            let left_behind = match self.speech {
                Some(Speech::Townsperson(i)) => !self.near((self.folk[i].x, self.folk[i].y)),
                Some(Speech::OrinWait) => !self.near(self.orin),
                // Die Wahrheit trägt den Hinweis auf Bank und Tür.
                Some(Speech::OrinTruth) | None => false,
            };
            if left_behind {
                self.speech = None;
            }
        }

        // --- Tür: Amigo geht (AC-07) ---
        let here = cell_of(self.px, self.py);
        if self.truth_heard && here == self.door {
            player.set_choice("orin_not_forgiven", "orin_forgiven");
            self.decision = Some((Decision::Leave, 0));
            return WorldAction::Continue;
        }

        if input.action && self.action_armed {
            if self.truth_heard && here == self.bench {
                player.set_choice("orin_forgiven", "orin_not_forgiven");
                self.decision = Some((Decision::Forgive, 0));
                return WorldAction::Continue;
            }
            if self.near(self.orin) {
                if self.has_key {
                    self.truth_heard = true;
                    player.set_flag("orin_full_truth");
                    self.speech = Some(Speech::OrinTruth);
                } else {
                    self.speech = Some(Speech::OrinWait);
                }
            } else if let Some(i) = (0..self.folk.len()).find(|&i| {
                let f = &self.folk[i];
                self.near((f.x, f.y))
            }) {
                self.speech = Some(Speech::Townsperson(i));
            } else if let Some(c) = (0..3).find(|&c| self.near(self.chests[c])) {
                if c == self.real_chest {
                    if !self.has_key {
                        self.has_key = true;
                        self.notice = Some((Notice::Key, NOTICE_TICKS));
                    }
                } else {
                    self.mistakes += 1;
                    (self.px, self.py) = self.start;
                    self.notice = Some((Notice::Trap, NOTICE_TICKS));
                }
            }
        }

        // Kamera folgt, auf die Karte begrenzt.
        let lerp = 5.0 * crate::TICK_DT;
        self.camera_x += (self.px - self.camera_x) * lerp;
        self.camera_y += (self.py - self.camera_y) * lerp;
        WorldAction::Continue
    }

    fn folk_name(kind: usize, locale: &GameLocale) -> String {
        match kind {
            0 => locale.get("inverse_name_haendler"),
            1 => locale.get("inverse_name_wirtin"),
            2 => locale.get("inverse_name_waechter"),
            3 => locale.get("inverse_name_dieb"),
            _ => locale.get("inverse_name_bettler"),
        }
    }

    /// Die zwei HUD-Zeilen: Schlüssel und Fehler (AC-14).
    fn hud_lines(&self, locale: &GameLocale) -> [String; 2] {
        let key = if self.has_key {
            locale.get("inverse_has_key")
        } else {
            locale.get("inverse_find_key")
        };
        let mistakes = locale.get_fmt("inverse_mistakes", &[("count", &self.mistakes.to_string())]);
        [key, mistakes]
    }

    /// Die Zeilen im Kasten: Ende, Aussage (mit summenden Knochen), Orin,
    /// Meldung (AC-03, AC-04, AC-06).
    fn box_lines(&self, player: &PlayerData, locale: &GameLocale) -> Vec<(String, Color)> {
        let mut lines: Vec<(String, Color)> = Vec::new();
        let plain = Color::new(0.95, 0.92, 0.98, 1.0);
        if let Some((d, _)) = self.decision {
            lines.push((
                match d {
                    Decision::Forgive => locale.get("inverse_forgive"),
                    Decision::Leave => locale.get("inverse_leave"),
                },
                plain,
            ));
        } else if let Some(speech) = self.speech {
            match speech {
                Speech::Townsperson(i) => {
                    let name = Self::folk_name(self.folk[i].kind, locale);
                    let chest = match self.folk[i].points_to {
                        0 => locale.get("inverse_chest_a"),
                        1 => locale.get("inverse_chest_b"),
                        _ => locale.get("inverse_chest_c"),
                    };
                    lines.push((
                        locale.get_fmt("inverse_says", &[("name", &name), ("chest", &chest)]),
                        plain,
                    ));
                    if self.liar(i) && player.inventory.has("bone_marrow") {
                        lines.push((
                            locale.get("inverse_bones_hum"),
                            Color::new(1.0, 0.45, 0.5, 1.0),
                        ));
                    }
                }
                Speech::OrinWait => lines.push((locale.get("inverse_orin_wait"), plain)),
                Speech::OrinTruth => {
                    lines.push((locale.get("inverse_orin_truth_1"), plain));
                    lines.push((locale.get("inverse_orin_truth_2"), plain));
                    lines.push((
                        locale.get("inverse_orin_choice"),
                        Color::new(0.95, 0.85, 0.5, 1.0),
                    ));
                }
            }
        }
        if let Some((n, _)) = self.notice {
            lines.push((
                match n {
                    Notice::Trap => locale.get("inverse_trap"),
                    Notice::Key => locale.get("inverse_key_found"),
                },
                Color::new(1.0, 0.85, 0.6, 1.0),
            ));
        }
        lines
    }

    fn camera_origin(&self) -> (f32, f32) {
        let (mw, mh) = (self.width as f32 * TILE, self.height as f32 * TILE);
        let (hw, hh) = (crate::SCREEN_W / 2.0, crate::SCREEN_H / 2.0);
        let cx = self.camera_x.clamp(hw, (mw - hw).max(hw));
        let cy = self.camera_y.clamp(hh, (mh - hh).max(hh));
        (cx - crate::DESIGN_CX, cy - crate::DESIGN_CY)
    }
}

impl World for InverseMeridianWorld {
    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        h.f(self.px)
            .f(self.py)
            .f(self.camera_x)
            .f(self.camera_y)
            .b(self.facing_left)
            .b(self.has_key)
            .b(self.truth_heard)
            .u(u64::from(self.mistakes))
            .dbg(&self.speech)
            .dbg(&self.notice)
            .dbg(&self.decision)
            .b(self.action_armed);
        Some(h.finish())
    }

    fn init(&mut self, ctx: &mut GameContext) {
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[
            "player_spawn",
            "haendler",
            "wirtin",
            "waechter",
            "dieb",
            "bettler",
            "truhe",
            "orin",
            "bank",
            "tuer",
        ]);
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
        player.worlds_visited.insert("inverse_meridian".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = InverseInput::default();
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
        input.action = input::pressed(ctx, act::ACTION);
        if !(input::held(ctx, act::ACTION)) {
            self.action_armed = true;
        }
        let action = self.step(input, player);
        self.anim.advance(ctx.assets.animations());
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let (cam_x, cam_y) = self.camera_origin();
        ctx.draw_rect(crate::view_rect(), Color::new(0.04, 0.02, 0.06, 1.0));
        // Die Stadt aus Meridians Kachelblatt, dunkel getönt (AC-01).
        let shade = Color::new(0.55, 0.45, 0.7, 1.0);
        for r in 0..self.height {
            for c in 0..self.width {
                let (x, y) = (c as f32 * TILE - cam_x, r as f32 * TILE - cam_y);
                if !(crate::VIEW_LEFT - TILE..=crate::VIEW_RIGHT).contains(&x)
                    || !(crate::VIEW_TOP - TILE..=crate::VIEW_BOTTOM).contains(&y)
                {
                    continue;
                }
                let i = (r * self.width + c) as usize;
                let frame = if self.solid[i] { 3 } else { self.ground[i] };
                let before = ctx.sprites.len();
                ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |s| s.tint = shade);
                if ctx.sprites.len() == before {
                    let col = if self.solid[i] {
                        Color::new(0.16, 0.1, 0.2, 1.0)
                    } else {
                        Color::new(0.22, 0.17, 0.26, 1.0)
                    };
                    ctx.draw_rect(Rect::new(x, y, TILE - 1.0, TILE - 1.0), col);
                }
            }
        }
        // Truhen und Bank.
        for (k, &(x, y)) in self.chests.iter().enumerate() {
            let (sx, sy) = (x - cam_x - TILE / 2.0, y - cam_y - TILE / 2.0);
            let opened = self.has_key && k == self.real_chest;
            sprite_or(ctx, "inverse_meridian/truhe", sx, sy, false, |ctx| {
                ctx.draw_rect(
                    Rect::new(sx + 4.0, sy + 8.0, 24.0, 20.0),
                    Color::new(0.35, 0.22, 0.4, 1.0),
                );
            });
            if opened {
                ctx.draw_rect(
                    Rect::new(sx + 10.0, sy - 6.0, 12.0, 4.0),
                    Color::new(0.95, 0.85, 0.4, 1.0),
                );
            }
        }
        let (bx, by) = (
            self.bench.0 as f32 * TILE - cam_x,
            self.bench.1 as f32 * TILE - cam_y,
        );
        sprite_or(ctx, "inverse_meridian/bank", bx, by, false, |ctx| {
            ctx.draw_rect(
                Rect::new(bx + 2.0, by + 12.0, 28.0, 8.0),
                Color::new(0.4, 0.3, 0.22, 1.0),
            );
        });
        let (dx, dy) = (
            self.door.0 as f32 * TILE - cam_x,
            self.door.1 as f32 * TILE - cam_y,
        );
        ctx.draw_rect(
            Rect::new(dx + 4.0, dy, 24.0, TILE),
            Color::new(0.1, 0.05, 0.15, 1.0),
        );

        // Figuren nach der Fußlinie.
        let mut figures: Vec<(f32, Option<usize>, bool)> = self
            .folk
            .iter()
            .enumerate()
            .map(|(i, f)| (f.y, Some(i), false))
            .collect();
        figures.push((self.orin.1, None, false));
        figures.push((self.py, None, true));
        figures.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (y, who, amigo) in figures {
            if amigo {
                let pos =
                    RenderVec2::new(self.px - cam_x - FIGURE / 2.0, y - cam_y + FEET - FIGURE);
                let flip = self.facing_left;
                let before = ctx.sprites.len();
                ctx.draw_animated_ex("amigo", &self.anim, pos, |s| s.flip_x = flip);
                if ctx.sprites.len() == before {
                    ctx.draw_frame_ex("amigo", 0, pos, |s| s.flip_x = flip);
                }
                if ctx.sprites.len() == before {
                    ctx.draw_rect(
                        Rect::new(
                            self.px - cam_x - PLAYER_HALF,
                            y - cam_y - PLAYER_HALF,
                            20.0,
                            20.0,
                        ),
                        Color::new(0.9, 0.85, 0.7, 1.0),
                    );
                }
                continue;
            }
            let (x, sprite, (r, g, b)) = match who {
                Some(i) => {
                    let (_, sprite, tint) = TOWNSFOLK[self.folk[i].kind];
                    (self.folk[i].x, sprite, tint)
                }
                None => (self.orin.0, "meridian/orin", (0.85, 0.85, 0.95)),
            };
            let pos = RenderVec2::new(x - cam_x - FIGURE / 2.0, y - cam_y + FEET - FIGURE);
            let flip = self.px < x;
            let before = ctx.sprites.len();
            ctx.draw_frame_ex(sprite, 0, pos, |s| {
                s.flip_x = flip;
                s.tint = Color::new(r, g, b, 1.0);
            });
            if ctx.sprites.len() == before {
                ctx.draw_rect(
                    Rect::new(x - cam_x - 10.0, y - cam_y - 10.0, 20.0, 20.0),
                    Color::new(r, g, b, 1.0),
                );
            }
            // Name über dem Kopf, nicht in den HUD-Zeilen.
            let label_y = y - cam_y + FEET - FIGURE - 10.0;
            if let Some(i) = who.filter(|_| label_y >= crate::VIEW_TOP + 32.0) {
                let name = Self::folk_name(self.folk[i].kind, locale);
                let lx = x - cam_x - name.chars().count() as f32 * 3.0;
                ctx.draw_text(&name, lx, label_y, Color::new(0.85, 0.8, 0.9, 0.9));
            }
        }

        // --- HUD ---
        let strip = Color::new(0.02, 0.01, 0.03, 0.65);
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
        draw_hud(ctx, player, "Inverser Meridian", &Genre::StoryRPG, locale);
        let text = Color::new(0.9, 0.86, 0.95, 0.95);
        let [key, mistakes] = self.hud_lines(locale);
        ctx.draw_text(&key, 140.0, crate::HUD_ROW1, text);
        ctx.draw_text(
            &mistakes,
            140.0,
            crate::HUD_ROW2,
            Color::new(0.8, 0.75, 0.85, 0.9),
        );

        // Kasten für Aussagen, Orins Worte und das Ende.
        let lines = self.box_lines(player, locale);
        if !lines.is_empty() {
            let h = 10.0 + lines.len() as f32 * 12.0;
            ctx.draw_rect(
                Rect::new(10.0, 200.0, 460.0, h),
                Color::new(0.03, 0.02, 0.05, 0.85),
            );
            for (k, (line, col)) in lines.iter().enumerate() {
                ctx.draw_text(line, 18.0, 206.0 + k as f32 * 12.0, *col);
            }
        }
        ctx.draw_text(
            &locale.get("inverse_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.5, 0.46, 0.55, 0.75),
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
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use std::collections::{HashMap, VecDeque};

    fn idle() -> InverseInput {
        InverseInput::default()
    }

    fn act() -> InverseInput {
        InverseInput {
            action: true,
            ..idle()
        }
    }

    fn place_at(w: &mut InverseMeridianWorld, (x, y): (f32, f32)) {
        (w.px, w.py) = (x, y + TILE);
    }

    #[test]
    fn ac01_ac02_start_and_walk_five_fields_a_second() {
        let mut w = InverseMeridianWorld::new();
        let mut p = PlayerData::default();
        assert_eq!(cell_of(w.px, w.py), (15, 14));
        let x0 = w.px;
        for _ in 0..30 {
            w.step(InverseInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert!((w.px - x0 - 2.5 * TILE).abs() < 0.5);
        assert!(w.is_solid((5, 4)), "Orins Haus ist fest");
        // Eine feste Ebene hält Amigo beim Laufen auf.
        let w0 = InverseMeridianWorld::new();
        let cell = (0..w0.height)
            .flat_map(|r| (0..w0.width).map(move |c| (c, r)))
            .find(|&(c, r)| !w0.is_solid((c, r)) && w0.is_solid((c + 1, r)))
            .expect("ein freies Feld vor einer Wand");
        let mut w = InverseMeridianWorld::new();
        (w.px, w.py) = ((cell.0 as f32 + 0.5) * TILE, (cell.1 as f32 + 0.5) * TILE);
        for _ in 0..60 {
            w.step(InverseInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert_eq!(cell_of(w.px, w.py), cell, "die Wand hält");
    }

    #[test]
    fn ac03_ac04_ac10_statements_majority_and_humming_bones() {
        let w = InverseMeridianWorld::new();
        let liars: Vec<usize> = (0..5).filter(|&i| w.liar(i)).collect();
        assert_eq!(liars.len(), 2);
        assert_ne!(w.folk[liars[0]].points_to, w.folk[liars[1]].points_to);
        let mut votes = [0; 3];
        for f in &w.folk {
            votes[f.points_to] += 1;
        }
        assert_eq!(votes[w.real_chest], 3, "die Mehrheit stimmt");

        let mut w = InverseMeridianWorld::new();
        let mut p = PlayerData::default();
        let locale = GameLocale::load_embedded();
        w.step(idle(), &mut p);
        let liar = liars[0];
        let spot = (w.folk[liar].x, w.folk[liar].y);
        place_at(&mut w, spot);
        w.step(act(), &mut p);
        assert_eq!(w.speech, Some(Speech::Townsperson(liar)));
        let hum = locale.get("inverse_bones_hum");
        let has_hum = |w: &InverseMeridianWorld, p: &PlayerData| {
            w.box_lines(p, &locale).iter().any(|(l, _)| *l == hum)
        };
        assert!(!has_hum(&w, &p), "ohne Knochenmark kein Summen");
        p.inventory.add("bone_marrow", 1);
        assert!(has_hum(&w, &p));
        let honest = (0..5).find(|&i| !w.liar(i)).unwrap();
        w.speech = Some(Speech::Townsperson(honest));
        assert!(!has_hum(&w, &p), "wer die Wahrheit sagt, summt nicht");
    }

    #[test]
    fn ac05_wrong_chest_traps_right_chest_gives_the_key() {
        let mut w = InverseMeridianWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        let wrong = (w.real_chest + 1) % 3;
        let spot = w.chests[wrong];
        place_at(&mut w, spot);
        w.step(act(), &mut p);
        assert_eq!((w.mistakes, (w.px, w.py)), (1, w.start));
        assert!(matches!(w.notice, Some((Notice::Trap, _))));
        let spot = w.chests[w.real_chest];
        place_at(&mut w, spot);
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert!(w.has_key);
        assert_eq!(w.mistakes, 1);
    }

    /// Orins „komm mit dem Schlüssel wieder“ blieb stehen, bis ein anderer
    /// Bewohner sprach, auch wenn Amigo längst durch die Stadt lief.
    #[test]
    fn orins_wait_line_ends_when_amigo_walks_away() {
        let mut w = InverseMeridianWorld::new();
        let mut p = PlayerData::default();
        w.step(idle(), &mut p);
        let orin = w.orin;
        place_at(&mut w, orin);
        w.step(act(), &mut p);
        assert_eq!(w.speech, Some(Speech::OrinWait));

        // Weit weg von Orin, einen Schritt gehen.
        (w.px, w.py) = (orin.0 + REACH * 4.0, orin.1 + REACH * 4.0);
        assert!(!w.near(orin));
        w.step(InverseInput { dx: 1.0, ..idle() }, &mut p);
        assert_eq!(w.speech, None);
    }

    /// Die erste Entscheidung über Orin bleibt, auch wenn Amigo die Welt
    /// noch einmal spielt und anders wählt.
    #[test]
    fn a_second_visit_does_not_overturn_the_decision_about_orin() {
        let mut p = PlayerData::default();
        p.set_flag("orin_not_forgiven");
        let mut w = InverseMeridianWorld::new();
        w.step(idle(), &mut p);
        w.truth_heard = true;
        (w.px, w.py) = (
            (w.bench.0 as f32 + 0.5) * TILE,
            (w.bench.1 as f32 + 0.5) * TILE,
        );
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.decision.map(|d| d.0), Some(Decision::Forgive));
        assert!(p.has_flag("orin_not_forgiven"));
        assert!(!p.has_flag("orin_forgiven"));
    }

    #[test]
    fn ac06_ac07_orin_tells_the_truth_with_the_key_then_the_choice() {
        for forgive in [true, false] {
            let mut w = InverseMeridianWorld::new();
            let mut p = PlayerData::default();
            w.step(idle(), &mut p);
            let orin = w.orin;
            place_at(&mut w, orin);
            w.step(act(), &mut p);
            assert_eq!(w.speech, Some(Speech::OrinWait));
            assert!(!p.has_flag("orin_full_truth"));
            // Die Tür wirkt noch nicht.
            (w.px, w.py) = (
                (w.door.0 as f32 + 0.5) * TILE,
                (w.door.1 as f32 + 0.5) * TILE,
            );
            w.step(idle(), &mut p);
            assert!(w.decision.is_none());
            w.has_key = true;
            place_at(&mut w, orin);
            w.step(idle(), &mut p);
            w.step(act(), &mut p);
            assert!(p.has_flag("orin_full_truth") && w.truth_heard);
            if forgive {
                (w.px, w.py) = (
                    (w.bench.0 as f32 + 0.5) * TILE,
                    (w.bench.1 as f32 + 0.5) * TILE,
                );
                w.step(idle(), &mut p);
                w.step(act(), &mut p);
                assert!(p.has_flag("orin_forgiven") && !p.has_flag("orin_not_forgiven"));
            } else {
                (w.px, w.py) = (
                    (w.door.0 as f32 + 0.5) * TILE,
                    (w.door.1 as f32 + 0.5) * TILE,
                );
                w.step(idle(), &mut p);
                assert!(p.has_flag("orin_not_forgiven") && !p.has_flag("orin_forgiven"));
            }
            // Nur die erste Entscheidung zählt: Bank und Tür danach setzen nichts mehr.
            for spot in [w.bench, w.door] {
                (w.px, w.py) = ((spot.0 as f32 + 0.5) * TILE, (spot.1 as f32 + 0.5) * TILE);
                w.step(idle(), &mut p);
                w.step(act(), &mut p);
            }
            assert_ne!(
                p.has_flag("orin_forgiven"),
                p.has_flag("orin_not_forgiven"),
                "genau eine Entscheidung"
            );
            assert_eq!(p.has_flag("orin_forgiven"), forgive);
            let mut result = WorldAction::Continue;
            for _ in 0..END_TICKS {
                result = w.step(act(), &mut p);
            }
            assert_eq!(result, WorldAction::Complete { stars: 3 });
            assert!(p.inventory.has("inverse_thread"));
        }
    }

    #[test]
    fn ac03_ac05_reach_is_one_and_a_half_fields_and_the_box_names_the_chest() {
        let locale = GameLocale::load_embedded();
        let mut p = PlayerData::default();
        for i in 0..5 {
            for (dist, heard) in [(1.4, true), (1.6, false)] {
                let mut w = InverseMeridianWorld::new();
                w.step(idle(), &mut p);
                let f = w.folk[i].clone();
                (w.px, w.py) = (f.x, f.y + dist * TILE);
                w.step(act(), &mut p);
                assert_eq!(
                    w.speech == Some(Speech::Townsperson(i)),
                    heard,
                    "Bewohner {i} bei {dist} Feldern"
                );
                if heard {
                    let chest = match f.points_to {
                        0 => locale.get("inverse_chest_a"),
                        1 => locale.get("inverse_chest_b"),
                        _ => locale.get("inverse_chest_c"),
                    };
                    let name = InverseMeridianWorld::folk_name(f.kind, &locale);
                    let says =
                        locale.get_fmt("inverse_says", &[("name", &name), ("chest", &chest)]);
                    let lines = w.box_lines(&p, &locale);
                    assert_eq!(lines[0].0, says, "der Kasten nennt die Truhe");
                    assert!(says.contains(&chest) && says.contains(&name));
                }
            }
        }
        // Truhen: 1,4 Felder öffnen, 1,6 Felder nicht.
        for (dist, opens) in [(1.4, true), (1.6, false)] {
            let mut w = InverseMeridianWorld::new();
            w.step(idle(), &mut p);
            let (x, y) = w.chests[w.real_chest];
            (w.px, w.py) = (x, y + dist * TILE);
            w.step(act(), &mut p);
            assert_eq!(w.has_key, opens, "echte Truhe bei {dist} Feldern");
            let mut w = InverseMeridianWorld::new();
            w.step(idle(), &mut p);
            let (x, y) = w.chests[(w.real_chest + 1) % 3];
            (w.px, w.py) = (x, y + dist * TILE);
            w.step(act(), &mut p);
            assert_eq!(
                w.mistakes,
                u32::from(opens),
                "falsche Truhe bei {dist} Feldern"
            );
        }
    }

    #[test]
    fn ac07_the_world_completes_three_seconds_after_the_choice_with_its_line() {
        let locale = GameLocale::load_embedded();
        for (forgive, key) in [(true, "inverse_forgive"), (false, "inverse_leave")] {
            let mut w = InverseMeridianWorld::new();
            let mut p = PlayerData::default();
            w.step(idle(), &mut p);
            w.truth_heard = true;
            let spot = if forgive { w.bench } else { w.door };
            (w.px, w.py) = ((spot.0 as f32 + 0.5) * TILE, (spot.1 as f32 + 0.5) * TILE);
            let first = w.step(if forgive { act() } else { idle() }, &mut p);
            assert_eq!(first, WorldAction::Continue);
            assert!(w.decision.is_some(), "entschieden");
            assert_eq!(w.box_lines(&p, &locale)[0].0, locale.get(key));
            for tick in 1..END_TICKS {
                assert_eq!(
                    w.step(idle(), &mut p),
                    WorldAction::Continue,
                    "noch nicht nach {tick} Ticks"
                );
            }
            assert!(matches!(
                w.step(idle(), &mut p),
                WorldAction::Complete { .. }
            ));
        }
        assert_eq!(END_TICKS, 3 * 60, "drei Sekunden");
    }

    #[test]
    fn ac08_ac09_stars_by_mistakes_and_the_thread_once() {
        for (m, stars) in [(0, 3), (1, 2), (2, 1)] {
            let mut w = InverseMeridianWorld::new();
            w.mistakes = m;
            assert_eq!(w.stars(), stars);
        }
        let mut p = PlayerData::default();
        p.record_world_completion("inverse_meridian", 3);
        let mut w = InverseMeridianWorld::new();
        w.decision = Some((Decision::Forgive, END_TICKS - 1));
        w.step(idle(), &mut p);
        assert!(!p.inventory.has("inverse_thread"));
    }

    // --- AC-11: Referenzspieler -------------------------------------------

    fn steer(w: &InverseMeridianWorld, goal: (i32, i32)) -> (f32, f32) {
        let from = cell_of(w.px, w.py);
        let mut prev = HashMap::from([(from, from)]);
        let mut queue = VecDeque::from([from]);
        while let Some(c) = queue.pop_front() {
            if c == goal {
                break;
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + dc, c.1 + dr);
                if !prev.contains_key(&n) && !w.is_solid(n) {
                    prev.insert(n, c);
                    queue.push_back(n);
                }
            }
        }
        if !prev.contains_key(&goal) {
            return (0.0, 0.0);
        }
        let mut step = goal;
        while step != from && prev[&step] != from {
            step = prev[&step];
        }
        let (tx, ty) = ((step.0 as f32 + 0.5) * TILE, (step.1 as f32 + 0.5) * TILE);
        let (dx, dy) = (tx - w.px, ty - w.py);
        (
            if dx.abs() > 2.5 { dx.signum() } else { 0.0 },
            if dy.abs() > 2.5 { dy.signum() } else { 0.0 },
        )
    }

    impl crate::replay::ReplayWorld for InverseMeridianWorld {
        type Input = InverseInput;

        fn replay_step(&mut self, input: InverseInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    /// AC-11: Der Referenzspieler; seine Eingaben laufen über das Band
    /// (Spec replays).
    fn reference_run() -> crate::replay::Recording<InverseInput> {
        let mut w = InverseMeridianWorld::new();
        let mut p = PlayerData::default();
        let mut tape = crate::replay::Tape::new(&p);
        let below = |(x, y): (f32, f32)| cell_of(x, y + TILE);
        let mut heard: Vec<usize> = Vec::new();
        let mut chest: Option<usize> = None;
        // Schritte: 0–4 die Bewohner, 5 die Truhe der Mehrheit, 6 Orin, 7 die Bank.
        let mut step = 0usize;
        for tick in 0..20_000 {
            if step == 5 && chest.is_none() {
                let mut votes = [0; 3];
                for &i in &heard {
                    votes[w.folk[i].points_to] += 1;
                }
                chest = (0..3).max_by_key(|&c| votes[c]);
            }
            let goal = match step {
                0..=4 => below((w.folk[step].x, w.folk[step].y)),
                5 => below(w.chests[chest.unwrap()]),
                6 => below(w.orin),
                _ => w.bench,
            };
            let (dx, dy) = steer(&w, goal);
            let arrived = (dx, dy) == (0.0, 0.0) && cell_of(w.px, w.py) == goal;
            let input = InverseInput {
                dx,
                dy,
                action: arrived && tick % 2 == 0,
            };
            if let WorldAction::Complete { stars } = tape.step(&mut w, input, &mut p) {
                assert_eq!((stars, w.mistakes), (3, 0));
                assert!(p.has_flag("orin_forgiven") && p.inventory.has("inverse_thread"));
                assert_eq!(heard.len(), 5);
                return tape.finish();
            }
            match (step, w.speech) {
                (0..=4, Some(Speech::Townsperson(i))) if i == step => {
                    heard.push(i);
                    step += 1;
                }
                (5, _) if w.has_key => step = 6,
                (6, _) if w.truth_heard => step = 7,
                _ => {}
            }
        }
        panic!(
            "nicht fertig: Schritt {step}, Schlüssel {}, Fehler {}",
            w.has_key, w.mistakes
        );
    }

    #[test]
    fn ac11_a_reference_player_follows_the_majority_and_forgives() {
        reference_run();
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_inverse_meridian_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("inverse_meridian", &fresh, InverseMeridianWorld::new);
    }

    #[test]
    fn ac13_the_level_file_is_valid_and_bad_ones_are_rejected() {
        amigo_engine::amigo_core::level::level_from_str(LEVEL_SOURCE).expect("Editor liest sie");
        let reason = |src: String| match load_level_from_str(&src)
            .and_then(|l| InverseMeridianWorld::from_level(&l))
        {
            Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
            Err(e) => e,
        };
        for kind in [
            "haendler", "wirtin", "waechter", "dieb", "bettler", "orin", "bank", "tuer",
        ] {
            let src = LEVEL_SOURCE.replacen(&format!("\"{kind}\""), "\"niemand\"", 1);
            assert!(reason(src).contains(kind), "{kind}");
        }
        assert!(reason(LEVEL_SOURCE.replacen("\"truhe\"", "\"kiste\"", 1)).contains("truhe"));
        assert!(
            reason(LEVEL_SOURCE.replacen("\"echt\": \"ja\"", "\"echt\": \"nein\"", 1))
                .contains("echt")
        );
        assert!(
            reason(LEVEL_SOURCE.replacen("solid: true", "solid: false", 2)).contains("feste Ebene")
        );
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "kein-ordner");
        InverseMeridianWorld::new().init(&mut ctx);
        assert_eq!(ctx.editor_hints().level.as_deref(), Some(LEVEL_NAME));
        let types = &ctx.editor_hints().entity_types;
        for kind in [
            "player_spawn",
            "haendler",
            "wirtin",
            "waechter",
            "dieb",
            "bettler",
            "truhe",
            "orin",
            "bank",
            "tuer",
        ] {
            assert!(types.iter().any(|t| t == kind), "{kind}");
        }
    }

    #[test]
    fn ac14_town_figures_and_props_are_drawn_tinted() {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        for (k, (name, w, h)) in SPRITES.iter().enumerate() {
            ctx.register_sprite_texture(name.to_string(), TextureId(1100 + k as u32), *w, *h);
        }
        let mut w = InverseMeridianWorld::new();
        (w.px, w.py) = (15.0 * TILE, 8.0 * TILE);
        (w.camera_x, w.camera_y) = (w.px, w.py);
        let draw = |w: &InverseMeridianWorld, ctx: &GameContext| {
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
        let sprites = draw(&w, &ctx);
        let tiles: Vec<_> = sprites
            .iter()
            .filter(|s| s.texture_id == TextureId(1101))
            .collect();
        assert!(
            tiles.len() > 150 && tiles.iter().all(|s| s.tint.b > s.tint.g),
            "dunkel getönt"
        );
        let figures = sprites
            .iter()
            .filter(|s| (1102..=1104).contains(&s.texture_id.0))
            .count();
        assert!(figures >= 3);
        assert!(
            sprites
                .iter()
                .filter(|s| (1102..=1104).contains(&s.texture_id.0))
                .all(|s| s.tint.r < 1.0 || s.tint.g < 1.0 || s.tint.b < 1.0),
            "Figuren getönt"
        );
        assert!(
            sprites.iter().any(|s| s.texture_id == TextureId(1105)),
            "eine Truhe im Bild"
        );
        // Die Bank, wenn sie im Bild ist.
        (w.px, w.py) = (
            (w.bench.0 as f32 + 0.5) * TILE,
            (w.bench.1 as f32 + 0.5) * TILE,
        );
        (w.camera_x, w.camera_y) = (w.px, w.py);
        assert!(
            draw(&w, &ctx)
                .iter()
                .any(|s| s.texture_id == TextureId(1106)),
            "die Bank als Sprite"
        );
        // HUD: Schlüssel und Fehler.
        let locale = GameLocale::load_embedded();
        let mut h = InverseMeridianWorld::new();
        assert_eq!(h.hud_lines(&locale)[0], locale.get("inverse_find_key"));
        h.has_key = true;
        h.mistakes = 2;
        let [key, mistakes] = h.hud_lines(&locale);
        assert_eq!(key, locale.get("inverse_has_key"));
        assert_eq!(
            mistakes,
            locale.get_fmt("inverse_mistakes", &[("count", "2")])
        );
        assert!(mistakes.contains('2'));
        // Aussagen und Orins Worte stehen in einem Kasten.
        let boxed = |l: &[SpriteInstance]| {
            l.iter().any(|s| {
                s.texture_id == TextureId(0)
                    && (s.x - 10.0).abs() < 0.5
                    && (s.y - 200.0).abs() < 0.5
                    && (s.width - 460.0).abs() < 0.5
            })
        };
        assert!(!boxed(&draw(&w, &ctx)), "ohne Rede kein Kasten");
        for speech in [Speech::Townsperson(0), Speech::OrinWait, Speech::OrinTruth] {
            w.speech = Some(speech);
            assert!(boxed(&draw(&w, &ctx)), "{speech:?} im Kasten");
        }
        w.speech = None;
        // Ohne Sprites nur Rechtecke.
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let fallback = draw(&w, &bare);
        assert!(fallback.len() > 150);
        assert!(fallback.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(w.companion_pos(&PlayerData::default()).is_some());
    }
}
