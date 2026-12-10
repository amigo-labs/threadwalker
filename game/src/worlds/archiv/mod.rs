// Welt 13: Archiv der Gelöschten (Roguelike-Finale und Enden)
//
// Kern-Mechanik: Ein Lauf führt durch drei Fragment-Räume gelöschter Welten
// (Sprung, Flucht, Wacht), deren Reihenfolge sich mit jedem Lauf ändert.
// Leben gelten je Lauf; Archiv-Splitter bleiben und geben künftigen Läufen
// ein Leben mehr. Danach: Sevra und Orin vor dem Kern, das Gespräch mit Vela,
// die Wahl zwischen Ende A („Vela öffnen“, mit Kampf) und dem geheimen Ende B
// („Weben“, Verwandlung), Epilog und Abspann.
//
// Cross-World: verriegelt durch den Inversen Faden aus dem Inversen Meridian.
// Belohnung: das Ende der Geschichte.
//
// Spec: docs/specs/archiv.md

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
const TPS: u32 = 60;
const FIGURE: f32 = 64.0;
const PLAYER_HALF: f32 = 10.0;
const PLAYER_SPEED: f32 = 4.0 * TILE;
const BASE_LIVES: u32 = 3;
const TOUCH: f32 = 18.0;
const INVULN_TICKS: u32 = 60;
const NOTICE_TICKS: u32 = 150;

// --- Sprung ---
const GRAVITY: f32 = 1400.0;
/// Sprunghöhe v²/2g ≈ 90 Pixel: knapp drei Felder (AC-03).
const JUMP_SPEED: f32 = 502.0;
const MAX_FALL: f32 = 640.0;

// --- Flucht ---
const FLUCHT_TICKS: u32 = 12 * TPS;
const FLUCHT_SPAWN: u32 = 24;
const ORB_RADIUS: f32 = 6.0;
const FLUCHT_SPLITTER: (u32, u32) = (6 * TPS, 9 * TPS);
const FLUCHT_SPLITTER_POS: (f32, f32) = (400.0, 56.0);

// --- Wacht ---
const SHADOWS: u32 = 8;
const SHADOW_FIRST: u32 = 60;
const SHADOW_INTERVAL: u32 = 75;
const SHADOW_SPEED: f32 = 1.2 * TILE;
const STRIKE_REACH: f32 = 40.0;
const GOLD_SHADOW: u32 = 4;

// --- Kampf ---
const VELA_HITS: u32 = 8;
const VELA_HITS_HARD: u32 = 10;
const FIGHT_LIVES: u32 = 5;
const ORB_SPEED: f32 = 90.0;
const KNOT_DELAY: u32 = 60;
/// Mindestabstand eines Fadenknotens von Velas Kugelquelle (Pixel).
const KNOT_CLEARANCE: f32 = 2.5 * TILE;
const KNOT_REACH: f32 = 24.0;
const TRANSFORM_TICKS: u32 = 240;

pub const LEVEL_NAME: &str = "archiv";
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/archiv.amigo");
const ENTITIES: [&str; 5] = ["player_spawn", "ausgang", "splitter", "kern", "vela"];

const TILESET: &str = "archiv/tiles";
const FRAME_BODEN: usize = 0;
const FRAME_FELS: usize = 1;
const FRAME_FLUCHT: usize = 2;
const FRAME_WACHT: usize = 3;
const FRAME_KERN: usize = 4;

pub const SPRITES: [(&str, u32, u32); 10] = [
    ("amigo", 64, 64),
    (TILESET, 160, 32),
    ("archiv/schatten", 32, 48),
    ("archiv/schatten_gold", 32, 48),
    ("archiv/kern", 48, 48),
    ("archiv/splitter", 32, 32),
    ("archiv/datenkugel", 16, 16),
    ("archiv/knoten", 32, 32),
    ("archiv/ausgang", 32, 32),
    ("archiv/vela", 96, 96),
];
const ANIM_STAND: &str = "amigo/stand";
const ANIM_LAUF: &str = "amigo/lauf";

/// Die elf Gegenstände der Welten 2–12 (AC-09).
pub const CHAIN_ITEMS: [&str; 11] = [
    "gravitit_crystal",
    "living_seed",
    "shadow_key",
    "deep_coral",
    "iron_bloom",
    "spore_echo",
    "rhythm_shard",
    "bone_marrow",
    "voting_seal",
    "glass_memory",
    "inverse_thread",
];

/// Die zwölf Welten vor dem Archiv (für `all_worlds_complete`).
const OTHER_WORLDS: [&str; 12] = [
    "meridian",
    "kippfels",
    "rostgarten",
    "kabinett",
    "meer",
    "amboss",
    "sporenwolke",
    "frequenz",
    "knochenhain",
    "parlament",
    "glaszeit",
    "inverse_meridian",
];

/// Eine Zeile: Locale-Key des Sprechers (leer = Erzähler) und des Textes.
type Line = (&'static str, &'static str);

const AMIGO: &str = "archiv_name_amigo";
const VELA: &str = "archiv_name_vela";
const SEVRA: &str = "archiv_name_sevra";
const ORIN: &str = "archiv_name_orin";
const NARRATOR: &str = "";

const SEVRA_LINES: [Line; 3] = [
    (SEVRA, "archiv_sevra_1"),
    (AMIGO, "archiv_sevra_2"),
    (SEVRA, "archiv_sevra_3"),
];
const ORIN_FORGIVEN_LINES: [Line; 2] = [(ORIN, "archiv_orin_1"), (AMIGO, "archiv_orin_2")];
const ORIN_DISTANT_LINES: [Line; 1] = [(NARRATOR, "archiv_orin_distant")];

/// Das Gespräch mit Vela, gekürzt nach dem Drehbuch (AC-07).
const VELA_LINES: [Line; 14] = [
    (VELA, "archiv_vela_01"),
    (AMIGO, "archiv_vela_02"),
    (VELA, "archiv_vela_03"),
    (AMIGO, "archiv_vela_04"),
    (VELA, "archiv_vela_05"),
    (AMIGO, "archiv_vela_06"),
    (VELA, "archiv_vela_07"),
    (AMIGO, "archiv_vela_08"),
    (VELA, "archiv_vela_09"),
    (AMIGO, "archiv_vela_10"),
    (VELA, "archiv_vela_11"),
    (VELA, "archiv_vela_12"),
    (AMIGO, "archiv_vela_13"),
    (VELA, "archiv_vela_14"),
];
const EPILOGUE_A: [Line; 6] = [
    (AMIGO, "archiv_end_a_1"),
    (VELA, "archiv_end_a_2"),
    (NARRATOR, "archiv_end_a_3"),
    (NARRATOR, "archiv_end_a_4"),
    (NARRATOR, "archiv_end_a_5"),
    (NARRATOR, "archiv_end_a_6"),
];
const EPILOGUE_B: [Line; 6] = [
    (AMIGO, "archiv_end_b_1"),
    (VELA, "archiv_end_b_2"),
    (NARRATOR, "archiv_end_b_3"),
    (NARRATOR, "archiv_end_b_4"),
    (NARRATOR, "archiv_end_b_5"),
    (NARRATOR, "archiv_end_b_6"),
];
/// Ab dieser Epilog-Zeile hat sich Bessi in Ende A aufgelöst (AC-19).
const BESSI_GONE_FROM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Sprung,
    Flucht,
    Wacht,
}

impl Room {
    fn flag(self) -> &'static str {
        match self {
            Room::Sprung => "archiv_splitter_sprung",
            Room::Flucht => "archiv_splitter_flucht",
            Room::Wacht => "archiv_splitter_wacht",
        }
    }
}

const SPLITTER_FLAGS: [&str; 3] = [
    "archiv_splitter_sprung",
    "archiv_splitter_flucht",
    "archiv_splitter_wacht",
];

/// Alle sechs Reihenfolgen; Lauf n nimmt die n-te (AC-01).
const ORDERS: [[Room; 3]; 6] = [
    [Room::Sprung, Room::Flucht, Room::Wacht],
    [Room::Wacht, Room::Sprung, Room::Flucht],
    [Room::Flucht, Room::Wacht, Room::Sprung],
    [Room::Sprung, Room::Wacht, Room::Flucht],
    [Room::Flucht, Room::Sprung, Room::Wacht],
    [Room::Wacht, Room::Flucht, Room::Sprung],
];

pub fn order_for_run(run: u32) -> [Room; 3] {
    ORDERS[(run.saturating_sub(1) % 6) as usize]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ending {
    A,
    B,
}

/// Kleiner LCG: Läufe und Kampfversuche sind reproduzierbar.
#[derive(Clone, Debug)]
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }

    /// Gleichverteilt in [0, 1).
    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

#[derive(Clone, Debug)]
struct Orb {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Clone, Debug)]
struct Shadow {
    x: f32,
    from_left: bool,
    gold: bool,
}

#[derive(Clone, Debug)]
struct RoomState {
    room: Room,
    px: f32,
    py: f32,
    vy: f32,
    grounded: bool,
    t: u32,
    orbs: Vec<Orb>,
    shadows: Vec<Shadow>,
    spawned: u32,
    invuln: u32,
}

#[derive(Clone, Debug)]
struct Fight {
    px: f32,
    py: f32,
    hp: u32,
    vela_hp: u32,
    t: u32,
    orbs: Vec<Orb>,
    knot: Option<(f32, f32)>,
    knot_wait: u32,
    invuln: u32,
    sevra_used: bool,
    orin_used: bool,
    rng: Rng,
    spiral: f32,
}

#[derive(Clone, Debug)]
enum Phase {
    Run { index: usize, room: Box<RoomState> },
    Talk { lines: Vec<Line>, line: usize },
    Choice { selected: Ending, secret: bool },
    Fight(Box<Fight>),
    Transform { t: u32 },
    Epilogue { ending: Ending, line: usize },
    Credits { ending: Ending },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ArchivInput {
    dx: f32,
    dy: f32,
    jump: bool,
    action: bool,
    pick: Option<Ending>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Notice {
    RunLost,
    Splitter,
    SecretLocked,
    Sevra,
    Orin,
    FightLost,
}

pub struct ArchivWorld {
    width: i32,
    height: i32,
    walls: Vec<bool>,
    spawn: (f32, f32),
    exit: (f32, f32),
    splitter: (f32, f32),
    kern: (f32, f32),
    vela: (f32, f32),

    run: u32,
    lives: u32,
    max_lives: u32,
    runs_lost: u32,
    fight_fails: u32,
    phase: Phase,
    facing_left: bool,
    notice: Option<(Notice, u32)>,
    action_armed: bool,
    /// `init` kennt den Spielstand nicht; der erste Tick beginnt Lauf 1.
    needs_start: bool,
    anim: AnimPlayer,
    rng: Rng,
}

impl Default for ArchivWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Abstand von `p` zu Amigos Figur: der Strecke von den Füßen (`me`) bis zum
/// Kopf. So zählt ein Knoten, den der Körper berührt, nicht nur einer an den
/// Füßen (im Fenster gefunden).
fn body_dist(me: (f32, f32), p: (f32, f32)) -> f32 {
    let head = me.1 + PLAYER_HALF - FIGURE + 16.0;
    let y = p.1.clamp(head, me.1);
    dist((me.0, y), p)
}

fn dist((ax, ay): (f32, f32), (bx, by): (f32, f32)) -> f32 {
    (ax - bx).hypot(ay - by)
}

fn room_w() -> f32 {
    15.0 * TILE
}

fn room_h() -> f32 {
    8.0 * TILE
}

/// Bricht einen Text in Zeilen von höchstens `max` Zeichen um.
fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > max {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(word);
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

impl ArchivWorld {
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|l| Self::from_level(&l)) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("Archiv: eingebettetes Level unbrauchbar ({e}), leerer Raum");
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
        let mut found = [(0.0, 0.0); 5];
        for (slot, kind) in found.iter_mut().zip(ENTITIES) {
            *slot = match level.spawn_points(kind).as_slice() {
                [p] => *p,
                [] => return Err(format!("Entity `{kind}` fehlt")),
                more => return Err(format!("{} Entities `{kind}`, erwartet eine", more.len())),
            };
        }
        Ok(Self::assemble(
            (level.width as i32, level.height as i32),
            level.solid_grid(),
            found,
        ))
    }

    fn empty_room() -> Self {
        let (width, height) = (15, 8);
        let walls = (0..width * height)
            .map(|i| {
                let (c, r) = (i % width, i / width);
                c == 0 || r == 0 || c == width - 1 || r == height - 1
            })
            .collect();
        Self::assemble(
            (width, height),
            walls,
            [
                (48.0, 208.0),
                (432.0, 208.0),
                (368.0, 80.0),
                (240.0, 144.0),
                (240.0, 48.0),
            ],
        )
    }

    fn assemble(
        (width, height): (i32, i32),
        walls: Vec<bool>,
        [spawn, exit, splitter, kern, vela]: [(f32, f32); 5],
    ) -> Self {
        let mut w = Self {
            width,
            height,
            walls,
            spawn,
            exit,
            splitter,
            kern,
            vela,
            run: 1,
            lives: BASE_LIVES,
            max_lives: BASE_LIVES,
            runs_lost: 0,
            fight_fails: 0,
            phase: Phase::Talk {
                lines: Vec::new(),
                line: 0,
            },
            facing_left: false,
            notice: None,
            action_armed: false,
            needs_start: false,
            anim: AnimPlayer::new(ANIM_STAND),
            rng: Rng(1),
        };
        w.start_run(1, &PlayerData::default());
        w
    }

    fn reload_from_disk(&mut self, ctx: &GameContext, player: &PlayerData) {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|l| Self::from_level(&l))
        {
            Ok(mut w) => {
                w.start_run(1, player);
                *self = w;
            }
            Err(e) => eprintln!("Archiv: Level nicht übernommen ({e})"),
        }
    }

    fn splitters(player: &PlayerData) -> u32 {
        SPLITTER_FLAGS.iter().filter(|f| player.has_flag(f)).count() as u32
    }

    /// Beginnt Lauf `run` im ersten Raum mit voller Lebenszahl (AC-01, AC-02).
    fn start_run(&mut self, run: u32, player: &PlayerData) {
        self.run = run;
        self.max_lives = BASE_LIVES + Self::splitters(player);
        self.lives = self.max_lives;
        self.rng = Rng(run.wrapping_mul(7919).wrapping_add(13));
        let room = self.enter_room(order_for_run(run)[0]);
        self.phase = Phase::Run { index: 0, room };
    }

    fn enter_room(&self, room: Room) -> Box<RoomState> {
        let (px, py) = match room {
            Room::Sprung => self.spawn,
            Room::Flucht => (64.0, room_h() / 2.0),
            Room::Wacht => (self.kern.0, self.kern.1 + 2.5 * TILE),
        };
        Box::new(RoomState {
            room,
            px,
            py,
            vy: 0.0,
            grounded: false,
            t: 0,
            orbs: Vec::new(),
            shadows: Vec::new(),
            spawned: 0,
            invuln: 0,
        })
    }

    fn solid(&self, (c, r): (i32, i32)) -> bool {
        if c < 0 || c >= self.width || r < 0 {
            return true;
        }
        if r >= self.height {
            // Unter dem Raum ist nichts: Wer in eine Grube fällt, fällt hinaus.
            return false;
        }
        self.walls[(r * self.width + c) as usize]
    }

    fn notify(&mut self, notice: Notice) {
        self.notice = Some((notice, NOTICE_TICKS));
    }

    /// Verliert ein Leben im Lauf; bei 0 beginnt der nächste Lauf (AC-02).
    /// Gibt `true` zurück, wenn der Lauf damit endet.
    fn lose_life(&mut self, player: &PlayerData) -> bool {
        self.lives = self.lives.saturating_sub(1);
        if self.lives == 0 {
            self.runs_lost += 1;
            self.start_run(self.run + 1, player);
            self.notify(Notice::RunLost);
            return true;
        }
        false
    }

    fn find_splitter(&mut self, room: Room, player: &mut PlayerData) {
        if !player.has_flag(room.flag()) {
            player.set_flag(room.flag());
            self.notify(Notice::Splitter);
        }
    }

    pub fn secret_open(player: &PlayerData) -> bool {
        CHAIN_ITEMS.iter().all(|i| player.inventory.has(i)) && Self::splitters(player) == 3
    }

    fn stars(&self) -> u8 {
        match self.runs_lost + self.fight_fails {
            0 => 3,
            1..=2 => 2,
            _ => 1,
        }
    }

    fn scene_lines(player: &PlayerData) -> Vec<Line> {
        let mut lines = Vec::new();
        if player.has_flag("sevra_allied") {
            lines.extend(SEVRA_LINES);
        }
        if player.has_flag("orin_forgiven") {
            lines.extend(ORIN_FORGIVEN_LINES);
        } else if player.has_flag("orin_not_forgiven") {
            lines.extend(ORIN_DISTANT_LINES);
        }
        lines.extend(VELA_LINES);
        lines
    }

    fn new_fight(&self, player: &PlayerData) -> Box<Fight> {
        let vela_hp = if player.has_flag("four_worlds_lost") {
            VELA_HITS_HARD
        } else {
            VELA_HITS
        };
        Box::new(Fight {
            px: room_w() / 2.0,
            py: room_h() - 2.0 * TILE,
            hp: FIGHT_LIVES,
            vela_hp,
            t: 0,
            orbs: Vec::new(),
            knot: None,
            knot_wait: KNOT_DELAY,
            invuln: 0,
            sevra_used: !player.has_flag("sevra_allied"),
            orin_used: !player.has_flag("orin_forgiven"),
            rng: Rng(self.fight_fails.wrapping_mul(104_729).wrapping_add(77)),
            spiral: 0.0,
        })
    }

    fn orb_speed(player: &PlayerData) -> f32 {
        if player.has_flag("glaszeit_saved_child") {
            ORB_SPEED * 0.8
        } else if player.has_flag("glaszeit_saved_klangwesen") {
            ORB_SPEED * 1.2
        } else {
            ORB_SPEED
        }
    }

    /// Blickrichtung und Lauf-Animation. Amigo geht nur im Lauf und im
    /// Kampf; im Sprung-Raum ist „hoch“ der Sprung, kein Schritt.
    fn walk(&mut self, input: &ArchivInput) {
        let (dx, dy) = match &self.phase {
            Phase::Run { room, .. } if room.room == Room::Sprung => (input.dx, 0.0),
            Phase::Run { .. } | Phase::Fight(_) => (input.dx, input.dy),
            _ => (0.0, 0.0),
        };
        if dx != 0.0 {
            self.facing_left = dx < 0.0;
        }
        let moving = dx != 0.0 || dy != 0.0;
        let want = if moving { ANIM_LAUF } else { ANIM_STAND };
        if self.anim.current_animation != want {
            self.anim.play(want, PlayMode::Loop);
        }
    }

    fn step(&mut self, input: ArchivInput, player: &mut PlayerData) -> WorldAction {
        if let Some((_, t)) = &mut self.notice {
            *t = t.saturating_sub(1);
            if *t == 0 {
                self.notice = None;
            }
        }
        let action = input.action && self.action_armed;
        if !input.action && !input.jump {
            self.action_armed = true;
        }
        self.walk(&input);
        let phase = std::mem::replace(
            &mut self.phase,
            Phase::Talk {
                lines: Vec::new(),
                line: 0,
            },
        );
        let (next, result) = match phase {
            Phase::Run { index, room } => self.step_run(index, room, input, action, player),
            Phase::Talk { lines, line } => {
                if !action {
                    (Phase::Talk { lines, line }, WorldAction::Continue)
                } else if line + 1 < lines.len() {
                    (
                        Phase::Talk {
                            lines,
                            line: line + 1,
                        },
                        WorldAction::Continue,
                    )
                } else {
                    // --- Die Wahl (AC-08, AC-09) ---
                    let secret = Self::secret_open(player);
                    if secret {
                        player.set_flag("secret_ending_available");
                    }
                    (
                        Phase::Choice {
                            selected: Ending::A,
                            secret,
                        },
                        WorldAction::Continue,
                    )
                }
            }
            Phase::Choice { selected, secret } => {
                let selected = input.pick.unwrap_or(selected);
                if !action {
                    (Phase::Choice { selected, secret }, WorldAction::Continue)
                } else {
                    match selected {
                        Ending::A => {
                            player.set_flag("ending_a_chosen");
                            (Phase::Fight(self.new_fight(player)), WorldAction::Continue)
                        }
                        Ending::B if secret => {
                            player.set_flag("ending_b_chosen");
                            (Phase::Transform { t: 0 }, WorldAction::Continue)
                        }
                        Ending::B => {
                            self.notify(Notice::SecretLocked);
                            (Phase::Choice { selected, secret }, WorldAction::Continue)
                        }
                    }
                }
            }
            Phase::Fight(fight) => self.step_fight(fight, input, action, player),
            Phase::Transform { t } => {
                if t + 1 >= TRANSFORM_TICKS {
                    (
                        Phase::Epilogue {
                            ending: Ending::B,
                            line: 0,
                        },
                        WorldAction::Continue,
                    )
                } else {
                    (Phase::Transform { t: t + 1 }, WorldAction::Continue)
                }
            }
            Phase::Epilogue { ending, line } => {
                let len = match ending {
                    Ending::A => EPILOGUE_A.len(),
                    Ending::B => EPILOGUE_B.len(),
                };
                let next = if !action {
                    Phase::Epilogue { ending, line }
                } else if line + 1 < len {
                    Phase::Epilogue {
                        ending,
                        line: line + 1,
                    }
                } else {
                    Phase::Credits { ending }
                };
                (next, WorldAction::Continue)
            }
            Phase::Credits { ending } => {
                if action {
                    // --- Abschluss (AC-13) ---
                    if OTHER_WORLDS
                        .iter()
                        .all(|w| player.worlds_completed.contains(*w))
                    {
                        player.set_flag("all_worlds_complete");
                    }
                    (
                        Phase::Credits { ending },
                        WorldAction::Complete {
                            stars: self.stars(),
                        },
                    )
                } else {
                    (Phase::Credits { ending }, WorldAction::Continue)
                }
            }
        };
        self.phase = next;
        result
    }

    fn step_run(
        &mut self,
        index: usize,
        mut room: Box<RoomState>,
        input: ArchivInput,
        action: bool,
        player: &mut PlayerData,
    ) -> (Phase, WorldAction) {
        let dt = crate::TICK_DT;
        room.t += 1;
        room.invuln = room.invuln.saturating_sub(1);
        let cleared = match room.room {
            Room::Sprung => {
                // --- Sprung (AC-03) ---
                let jump = input.jump && self.action_armed;
                if jump && room.grounded {
                    room.vy = -JUMP_SPEED;
                    room.grounded = false;
                }
                room.vy = (room.vy + GRAVITY * dt).min(MAX_FALL);
                let moved = move_box(
                    (room.px, room.py),
                    (input.dx * PLAYER_SPEED * dt, room.vy * dt),
                    (PLAYER_HALF, PLAYER_HALF),
                    TILE as u32,
                    |c, r| self.solid((c, r)),
                );
                (room.px, room.py) = (moved.x, moved.y);
                if moved.blocked_y {
                    room.grounded = room.vy > 0.0;
                    room.vy = 0.0;
                } else {
                    room.grounded = false;
                }
                if room.py > room_h() + TILE {
                    if self.lose_life(player) {
                        return (self.phase.clone(), WorldAction::Continue);
                    }
                    (room.px, room.py, room.vy) = (self.spawn.0, self.spawn.1, 0.0);
                }
                if !player.has_flag(Room::Sprung.flag())
                    && dist((room.px, room.py), self.splitter) < TOUCH
                {
                    self.find_splitter(Room::Sprung, player);
                }
                dist((room.px, room.py), self.exit) < TOUCH
            }
            Room::Flucht => {
                // --- Flucht (AC-04) ---
                Self::move_free(&mut room.px, &mut room.py, &input);
                if room.t.is_multiple_of(FLUCHT_SPAWN) {
                    let y = 20.0 + self.rng.unit() * (room_h() - 40.0);
                    let vx = -(150.0 + self.rng.unit() * 80.0);
                    room.orbs.push(Orb {
                        x: room_w(),
                        y,
                        vx,
                        vy: 0.0,
                    });
                }
                for o in &mut room.orbs {
                    o.x += o.vx * dt;
                }
                room.orbs.retain(|o| o.x >= 0.0);
                let me = (room.px, room.py);
                if room.invuln == 0
                    && room
                        .orbs
                        .iter()
                        .any(|o| dist(me, (o.x, o.y)) < PLAYER_HALF + ORB_RADIUS)
                {
                    room.invuln = INVULN_TICKS;
                    if self.lose_life(player) {
                        return (self.phase.clone(), WorldAction::Continue);
                    }
                }
                if (FLUCHT_SPLITTER.0..FLUCHT_SPLITTER.1).contains(&room.t)
                    && dist(me, FLUCHT_SPLITTER_POS) < TOUCH
                {
                    self.find_splitter(Room::Flucht, player);
                }
                room.t >= FLUCHT_TICKS
            }
            Room::Wacht => {
                // --- Wacht (AC-05) ---
                Self::move_free(&mut room.px, &mut room.py, &input);
                if room.spawned < SHADOWS
                    && room.t >= SHADOW_FIRST
                    && (room.t - SHADOW_FIRST).is_multiple_of(SHADOW_INTERVAL)
                {
                    let from_left = self.rng.next().is_multiple_of(2);
                    let gold = room.spawned == GOLD_SHADOW && !player.has_flag(Room::Wacht.flag());
                    room.shadows.push(Shadow {
                        x: if from_left { 16.0 } else { room_w() - 16.0 },
                        from_left,
                        gold,
                    });
                    room.spawned += 1;
                }
                let step = SHADOW_SPEED * dt;
                for s in &mut room.shadows {
                    s.x += if s.from_left { step } else { -step };
                }
                let kx = self.kern.0;
                let reached = room
                    .shadows
                    .iter()
                    .filter(|s| (s.x - kx).abs() < 20.0)
                    .count();
                room.shadows.retain(|s| (s.x - kx).abs() >= 20.0);
                for _ in 0..reached {
                    if self.lose_life(player) {
                        return (self.phase.clone(), WorldAction::Continue);
                    }
                }
                if action {
                    let me = (room.px, room.py);
                    let ky = self.kern.1;
                    let nearest = room
                        .shadows
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, dist(me, (s.x, ky))))
                        .filter(|(_, d)| *d <= STRIKE_REACH)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(i, _)| i);
                    if let Some(i) = nearest {
                        if room.shadows.remove(i).gold {
                            self.find_splitter(Room::Wacht, player);
                        }
                    }
                }
                room.spawned == SHADOWS && room.shadows.is_empty()
            }
        };
        if !cleared {
            return (Phase::Run { index, room }, WorldAction::Continue);
        }
        if index + 1 < 3 {
            let next = self.enter_room(order_for_run(self.run)[index + 1]);
            (
                Phase::Run {
                    index: index + 1,
                    room: next,
                },
                WorldAction::Continue,
            )
        } else {
            // --- Vor dem Kern und das Gespräch (AC-07) ---
            player.set_flag("vela_first_seen");
            (
                Phase::Talk {
                    lines: Self::scene_lines(player),
                    line: 0,
                },
                WorldAction::Continue,
            )
        }
    }

    fn move_free(px: &mut f32, py: &mut f32, input: &ArchivInput) {
        let len = input.dx.hypot(input.dy);
        if len > 0.0 {
            let dt = crate::TICK_DT;
            *px = (*px + input.dx / len * PLAYER_SPEED * dt).clamp(16.0, room_w() - 16.0);
            *py = (*py + input.dy / len * PLAYER_SPEED * dt).clamp(16.0, room_h() - 16.0);
        }
    }

    fn step_fight(
        &mut self,
        mut f: Box<Fight>,
        input: ArchivInput,
        action: bool,
        player: &mut PlayerData,
    ) -> (Phase, WorldAction) {
        // --- Kampf (AC-10, AC-11) ---
        let dt = crate::TICK_DT;
        f.t += 1;
        f.invuln = f.invuln.saturating_sub(1);
        Self::move_free(&mut f.px, &mut f.py, &input);
        let speed = Self::orb_speed(player);
        let (vx0, vy0) = (self.vela.0, self.vela.1 + TILE);
        let max = if player.has_flag("four_worlds_lost") {
            VELA_HITS_HARD
        } else {
            VELA_HITS
        };
        let stage = if f.vela_hp * 3 > max * 2 {
            0
        } else if f.vela_hp * 3 > max {
            1
        } else {
            2
        };
        // Ring aus acht Kugeln in jeder Stufe, dazu gezielte Salven bzw. eine
        // Spirale in den späteren Stufen. In der letzten Stufe kommt der Ring
        // seltener, damit die Spirale Lücken zu den Knoten lässt.
        let ring = if stage == 2 { 140 } else { 70 };
        if f.t.is_multiple_of(ring) {
            let turn = f.rng.unit() * std::f32::consts::TAU;
            for i in 0..8 {
                let a = turn + i as f32 * std::f32::consts::TAU / 8.0;
                f.orbs.push(Orb {
                    x: vx0,
                    y: vy0,
                    vx: a.cos() * speed,
                    vy: a.sin() * speed,
                });
            }
        }
        if stage >= 1 && f.t % 70 == 35 {
            let (dx, dy) = (f.px - vx0, f.py - vy0);
            let len = dx.hypot(dy).max(1.0);
            f.orbs.push(Orb {
                x: vx0,
                y: vy0,
                vx: dx / len * speed * 1.3,
                vy: dy / len * speed * 1.3,
            });
        }
        if stage == 2 && f.t.is_multiple_of(16) {
            f.spiral += 0.5;
            f.orbs.push(Orb {
                x: vx0,
                y: vy0,
                vx: f.spiral.cos() * speed,
                vy: f.spiral.sin().abs() * speed,
            });
        }
        for o in &mut f.orbs {
            o.x += o.vx * dt;
            o.y += o.vy * dt;
        }
        let (w, h) = (room_w(), room_h());
        f.orbs
            .retain(|o| o.x >= 0.0 && o.x <= w && o.y >= 0.0 && o.y <= h);

        let me = (f.px, f.py);
        if f.invuln == 0
            && f.orbs
                .iter()
                .any(|o| dist(me, (o.x, o.y)) < PLAYER_HALF + ORB_RADIUS)
        {
            f.invuln = INVULN_TICKS;
            f.hp = f.hp.saturating_sub(1);
            if !f.sevra_used {
                f.sevra_used = true;
                f.orbs.clear();
                self.notify(Notice::Sevra);
            }
            if f.hp == 1 && !f.orin_used {
                f.orin_used = true;
                f.hp = 3;
                self.notify(Notice::Orin);
            }
            if f.hp == 0 {
                self.fight_fails += 1;
                self.notify(Notice::FightLost);
                return (Phase::Fight(self.new_fight(player)), WorldAction::Continue);
            }
        }

        // Fadenknoten: einer zur Zeit, ziehen trifft Vela.
        if f.knot.is_none() {
            f.knot_wait = f.knot_wait.saturating_sub(1);
            if f.knot_wait == 0 {
                // Nie direkt an Velas Kugelquelle (im Fenster gefunden).
                let mut knot = (0.0, 0.0);
                for _ in 0..16 {
                    let c = 1 + (f.rng.next() % 13) as i32;
                    let r = 3 + (f.rng.next() % 4) as i32;
                    knot = (c as f32 * TILE + TILE / 2.0, r as f32 * TILE + TILE / 2.0);
                    if dist(knot, (vx0, vy0)) >= KNOT_CLEARANCE {
                        break;
                    }
                }
                if dist(knot, (vx0, vy0)) < KNOT_CLEARANCE {
                    // Rückfall: das Feld am Rand, unten links.
                    knot = (1.5 * TILE, 6.5 * TILE);
                }
                f.knot = Some(knot);
            }
        }
        if let Some(k) = f.knot {
            if action && body_dist(me, k) <= KNOT_REACH {
                f.knot = None;
                f.knot_wait = KNOT_DELAY;
                f.vela_hp = f.vela_hp.saturating_sub(1);
                if f.vela_hp == 0 {
                    return (
                        Phase::Epilogue {
                            ending: Ending::A,
                            line: 0,
                        },
                        WorldAction::Continue,
                    );
                }
            }
        }
        (Phase::Fight(f), WorldAction::Continue)
    }

    fn px_of((x, y): (f32, f32)) -> (f32, f32) {
        (ORIGIN.0 + x, ORIGIN.1 + y)
    }

    /// Spielerposition im Raum (Mitte des Kastens), falls es eine gibt.
    fn player_pos(&self) -> Option<(f32, f32)> {
        match &self.phase {
            Phase::Run { room, .. } => Some((room.px, room.py)),
            Phase::Fight(f) => Some((f.px, f.py)),
            // Links unter Vela, über dem Textkasten.
            Phase::Talk { .. } | Phase::Choice { .. } | Phase::Transform { .. } => {
                Some((room_w() / 2.0 - 2.5 * TILE, 4.3 * TILE))
            }
            Phase::Epilogue { .. } | Phase::Credits { .. } => None,
        }
    }

    fn draw_tiles(&self, ctx: &mut DrawContext, frame_of: impl Fn(usize) -> usize) {
        for r in 0..self.height {
            for c in 0..self.width {
                let i = (r * self.width + c) as usize;
                let (x, y) = Self::px_of((c as f32 * TILE, r as f32 * TILE));
                let frame = frame_of(i);
                let before = ctx.sprites.len();
                ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |_| {});
                if ctx.sprites.len() == before {
                    let col = match frame {
                        FRAME_FELS => Color::new(0.45, 0.35, 0.4, 1.0),
                        FRAME_FLUCHT => Color::new(0.05, 0.08, 0.18, 1.0),
                        FRAME_WACHT => Color::new(0.18, 0.14, 0.14, 1.0),
                        FRAME_KERN => Color::new(0.04, 0.02, 0.07, 1.0),
                        _ => Color::new(0.11, 0.09, 0.14, 1.0),
                    };
                    ctx.draw_rect(Rect::new(x, y, TILE - 1.0, TILE - 1.0), col);
                }
            }
        }
    }

    fn draw_amigo(&self, ctx: &mut DrawContext, (px, py): (f32, f32), blink: bool) {
        if blink {
            return;
        }
        let (x, foot) = Self::px_of((px, py + PLAYER_HALF));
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
    }

    fn draw_orbs(ctx: &mut DrawContext, orbs: &[Orb]) {
        for o in orbs {
            let (x, y) = Self::px_of((o.x, o.y));
            sprite_or(ctx, "archiv/datenkugel", x - 8.0, y - 8.0, false, |ctx| {
                ctx.draw_rect(
                    Rect::new(x - 5.0, y - 5.0, 10.0, 10.0),
                    Color::new(1.0, 0.45, 0.6, 1.0),
                );
            });
        }
    }

    fn draw_vela(&self, ctx: &mut DrawContext, fade: f32) {
        let (x, y) = Self::px_of(self.vela);
        let before = ctx.sprites.len();
        ctx.draw_sprite_ex("archiv/vela", RenderVec2::new(x - 48.0, y - 40.0), |s| {
            s.tint = Color::new(1.0, 1.0, 1.0, fade);
        });
        if ctx.sprites.len() == before {
            ctx.draw_rect(
                Rect::new(x - 30.0, y - 30.0, 60.0, 70.0),
                Color::new(0.5, 0.4, 0.75, fade),
            );
        }
    }

    fn draw_splitter(ctx: &mut DrawContext, (sx, sy): (f32, f32)) {
        let (x, y) = Self::px_of((sx, sy));
        sprite_or(ctx, "archiv/splitter", x - 16.0, y - 16.0, false, |ctx| {
            ctx.draw_rect(
                Rect::new(x - 7.0, y - 9.0, 14.0, 18.0),
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        });
    }

    fn draw_box(ctx: &mut DrawContext, speaker: &str, text: &str) {
        let (x, y, w) = (20.0, 176.0, 440.0);
        let rows = wrap(text, 66);
        let h = 22.0 + rows.len() as f32 * 12.0;
        ctx.draw_rect(Rect::new(x, y, w, h), Color::new(0.02, 0.02, 0.05, 0.88));
        ctx.draw_rect(Rect::new(x, y, w, 1.0), Color::new(0.75, 0.65, 1.0, 0.8));
        if !speaker.is_empty() {
            ctx.draw_text(speaker, x + 8.0, y + 5.0, Color::new(1.0, 0.85, 0.55, 1.0));
        }
        for (i, row) in rows.iter().enumerate() {
            ctx.draw_text(
                row,
                x + 8.0,
                y + 18.0 + i as f32 * 12.0,
                Color::new(0.95, 0.95, 1.0, 1.0),
            );
        }
    }

    fn speaker(locale: &GameLocale, key: &str) -> String {
        if key.is_empty() {
            String::new()
        } else {
            locale.get(key)
        }
    }
}

impl World for ArchivWorld {
    fn state_hash(&self) -> Option<u64> {
        let mut h = crate::replay::StateHash::new();
        // Die Phase trägt Lauf, Kampf und Gespräch samt ihren Zufallszahlen.
        h.u(u64::from(self.run))
            .u(u64::from(self.lives))
            .u(u64::from(self.max_lives))
            .u(u64::from(self.runs_lost))
            .u(u64::from(self.fight_fails))
            .dbg(&self.phase)
            .b(self.facing_left)
            .dbg(&self.notice)
            .b(self.action_armed)
            .b(self.needs_start)
            .dbg(&self.rng);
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
            self.reload_from_disk(ctx, &PlayerData::default());
        }
        self.needs_start = true;
    }

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        if ctx.level_reloaded(LEVEL_NAME) {
            self.reload_from_disk(ctx, player);
        }
        // Der erste Tick beginnt Lauf 1 mit den gefundenen Splittern (AC-02).
        if self.needs_start {
            self.needs_start = false;
            self.start_run(1, player);
        }
        player.worlds_visited.insert("archiv".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let mut input = ArchivInput::default();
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
        let sprung = matches!(&self.phase, Phase::Run { room, .. } if room.room == Room::Sprung);
        // Auch ein Tipp, der zwischen zwei Ticks schon wieder losgelassen ist,
        // springt (bei niedriger Bildrate sonst verloren).
        input.jump = sprung && (input::held(ctx, act::JUMP) || input::pressed(ctx, act::JUMP));
        input.action = input::pressed(ctx, act::ACTION);
        input.pick = if input::pressed(ctx, act::SLOT_1) || input::pressed(ctx, act::LEFT) {
            Some(Ending::A)
        } else if input::pressed(ctx, act::SLOT_2) || input::pressed(ctx, act::RIGHT) {
            Some(Ending::B)
        } else {
            None
        };
        if !(input::held(ctx, act::ACTION)) {
            self.action_armed = true;
        }
        let action = self.step(input, player);
        self.anim.advance(ctx.assets.animations());
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        ctx.draw_rect(crate::view_rect(), Color::new(0.03, 0.02, 0.05, 1.0));
        let text = Color::new(0.92, 0.9, 0.98, 0.95);
        let dim = Color::new(0.8, 0.78, 0.88, 0.9);
        match &self.phase {
            Phase::Run { room, .. } => {
                match room.room {
                    Room::Sprung => {
                        self.draw_tiles(ctx, |i| {
                            if self.walls[i] {
                                FRAME_FELS
                            } else {
                                FRAME_BODEN
                            }
                        });
                        let (x, y) = Self::px_of(self.exit);
                        sprite_or(ctx, "archiv/ausgang", x - 16.0, y - 16.0, false, |ctx| {
                            ctx.draw_rect(
                                Rect::new(x - 10.0, y - 14.0, 20.0, 28.0),
                                Color::new(0.8, 0.75, 1.0, 1.0),
                            );
                        });
                        if !player.has_flag(Room::Sprung.flag()) {
                            Self::draw_splitter(ctx, self.splitter);
                        }
                    }
                    Room::Flucht => {
                        self.draw_tiles(ctx, |_| FRAME_FLUCHT);
                        if (FLUCHT_SPLITTER.0..FLUCHT_SPLITTER.1).contains(&room.t)
                            && !player.has_flag(Room::Flucht.flag())
                        {
                            Self::draw_splitter(ctx, FLUCHT_SPLITTER_POS);
                        }
                        Self::draw_orbs(ctx, &room.orbs);
                    }
                    Room::Wacht => {
                        self.draw_tiles(ctx, |_| FRAME_WACHT);
                        let (kx, ky) = Self::px_of(self.kern);
                        sprite_or(ctx, "archiv/kern", kx - 24.0, ky - 24.0, false, |ctx| {
                            ctx.draw_rect(
                                Rect::new(kx - 14.0, ky - 14.0, 28.0, 28.0),
                                Color::new(0.7, 0.9, 1.0, 1.0),
                            );
                        });
                        for s in &room.shadows {
                            let (x, y) = Self::px_of((s.x, self.kern.1));
                            let name = if s.gold {
                                "archiv/schatten_gold"
                            } else {
                                "archiv/schatten"
                            };
                            sprite_or(ctx, name, x - 16.0, y - 32.0, !s.from_left, |ctx| {
                                ctx.draw_rect(
                                    Rect::new(x - 10.0, y - 28.0, 20.0, 40.0),
                                    Color::new(0.25, 0.2, 0.4, 1.0),
                                );
                            });
                        }
                    }
                }
                let blink = room.invuln > 0 && (room.invuln / 6) % 2 == 0;
                self.draw_amigo(ctx, (room.px, room.py), blink);
            }
            Phase::Talk { .. } | Phase::Choice { .. } | Phase::Transform { .. } => {
                self.draw_tiles(ctx, |_| FRAME_KERN);
                let fade = match &self.phase {
                    Phase::Transform { t } => 1.0 - *t as f32 / TRANSFORM_TICKS as f32,
                    _ => 1.0,
                };
                self.draw_vela(ctx, fade);
                if let Some(p) = self.player_pos() {
                    self.draw_amigo(ctx, p, false);
                }
            }
            Phase::Fight(f) => {
                self.draw_tiles(ctx, |_| FRAME_KERN);
                self.draw_vela(ctx, 1.0);
                if let Some((kx, ky)) = f.knot {
                    let (x, y) = Self::px_of((kx, ky));
                    sprite_or(ctx, "archiv/knoten", x - 16.0, y - 16.0, false, |ctx| {
                        ctx.draw_rect(
                            Rect::new(x - 8.0, y - 8.0, 16.0, 16.0),
                            Color::new(1.0, 0.65, 0.3, 1.0),
                        );
                    });
                }
                Self::draw_orbs(ctx, &f.orbs);
                let blink = f.invuln > 0 && (f.invuln / 6) % 2 == 0;
                self.draw_amigo(ctx, (f.px, f.py), blink);
            }
            Phase::Epilogue { ending, .. } | Phase::Credits { ending } => {
                // Ende A: die Leere, in der sich die Daten verstreuen. Ende B:
                // die neue Flickwerk-Welt, abgedunkelt für den Text.
                let frame = match ending {
                    Ending::A => FRAME_KERN,
                    Ending::B => FRAME_FELS,
                };
                self.draw_tiles(ctx, |_| frame);
                if *ending == Ending::B {
                    ctx.draw_rect(
                        Rect::new(ORIGIN.0, ORIGIN.1, room_w(), room_h()),
                        Color::new(0.02, 0.02, 0.05, 0.55),
                    );
                }
            }
        }

        // Regenbogen der Verwandlung (AC-12).
        if let Phase::Transform { t } = &self.phase {
            let bands = [
                (1.0, 0.35, 0.35),
                (1.0, 0.7, 0.25),
                (0.95, 0.95, 0.35),
                (0.35, 0.85, 0.45),
                (0.35, 0.6, 1.0),
                (0.7, 0.45, 1.0),
            ];
            let a = (*t as f32 / TRANSFORM_TICKS as f32).min(1.0) * 0.5;
            for (i, (r, g, b)) in bands.iter().enumerate() {
                ctx.draw_rect(
                    Rect::new(0.0, 7.0 + i as f32 * 43.0, 480.0, 43.0),
                    Color::new(*r, *g, *b, a),
                );
            }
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
        draw_hud(ctx, player, "archiv", &Genre::Roguelike, locale);
        let splitters = Self::splitters(player).to_string();
        let controls = match &self.phase {
            Phase::Run { room, .. } => {
                let name = match room.room {
                    Room::Sprung => locale.get("archiv_room_sprung"),
                    Room::Flucht => locale.get("archiv_room_flucht"),
                    Room::Wacht => locale.get("archiv_room_wacht"),
                };
                ctx.draw_text(
                    &locale.get_fmt(
                        "archiv_hud_run",
                        &[
                            ("run", &self.run.to_string()),
                            ("lives", &self.lives.to_string()),
                            ("max", &self.max_lives.to_string()),
                        ],
                    ),
                    120.0,
                    crate::HUD_ROW1,
                    text,
                );
                ctx.draw_text(
                    &format!(
                        "{name}  {}",
                        locale.get_fmt("archiv_hud_splitter", &[("count", &splitters)])
                    ),
                    120.0,
                    crate::HUD_ROW2,
                    dim,
                );
                match room.room {
                    Room::Sprung => locale.get("archiv_controls_sprung"),
                    Room::Flucht => locale.get("archiv_controls_flucht"),
                    Room::Wacht => locale.get("archiv_controls_wacht"),
                }
            }
            Phase::Talk { lines, line } => {
                if let Some((speaker, key)) = lines.get(*line) {
                    Self::draw_box(ctx, &Self::speaker(locale, speaker), &locale.get(key));
                }
                locale.get("archiv_controls_talk")
            }
            Phase::Choice { selected, secret } => {
                ctx.draw_rect(
                    Rect::new(20.0, 160.0, 440.0, 70.0),
                    Color::new(0.02, 0.02, 0.05, 0.88),
                );
                ctx.draw_text(
                    &locale.get("archiv_choice_title"),
                    32.0,
                    168.0,
                    Color::new(1.0, 0.85, 0.55, 1.0),
                );
                let mark = |on: bool| if on { "> " } else { "  " };
                ctx.draw_text(
                    &format!(
                        "{}{}",
                        mark(*selected == Ending::A),
                        locale.get("archiv_choice_a")
                    ),
                    32.0,
                    188.0,
                    text,
                );
                let b = if *secret {
                    locale.get("archiv_choice_b")
                } else {
                    locale.get("archiv_choice_b_locked")
                };
                let b_col = if *secret {
                    text
                } else {
                    Color::new(0.5, 0.5, 0.56, 0.8)
                };
                ctx.draw_text(
                    &format!("{}{b}", mark(*selected == Ending::B)),
                    32.0,
                    204.0,
                    b_col,
                );
                locale.get("archiv_controls_choice")
            }
            Phase::Fight(f) => {
                ctx.draw_text(
                    &locale.get_fmt(
                        "archiv_hud_fight",
                        &[
                            ("lives", &f.hp.to_string()),
                            ("vela", &f.vela_hp.to_string()),
                        ],
                    ),
                    120.0,
                    crate::HUD_ROW1,
                    text,
                );
                // Velas Balken.
                let max = if player.has_flag("four_worlds_lost") {
                    VELA_HITS_HARD
                } else {
                    VELA_HITS
                };
                let w = 160.0 * f.vela_hp as f32 / max as f32;
                ctx.draw_rect(
                    Rect::new(120.0, crate::HUD_ROW2 + 2.0, 160.0, 6.0),
                    Color::new(0.2, 0.15, 0.25, 0.9),
                );
                ctx.draw_rect(
                    Rect::new(120.0, crate::HUD_ROW2 + 2.0, w, 6.0),
                    Color::new(0.8, 0.5, 1.0, 1.0),
                );
                locale.get("archiv_controls_fight")
            }
            Phase::Transform { .. } => {
                Self::draw_box(ctx, "", &locale.get("archiv_transform"));
                String::new()
            }
            Phase::Epilogue { ending, line } => {
                let lines: &[Line] = match ending {
                    Ending::A => &EPILOGUE_A,
                    Ending::B => &EPILOGUE_B,
                };
                if let Some((speaker, key)) = lines.get(*line) {
                    Self::draw_box(ctx, &Self::speaker(locale, speaker), &locale.get(key));
                }
                locale.get("archiv_controls_talk")
            }
            Phase::Credits { ending } => {
                let gold = Color::new(1.0, 0.85, 0.55, 1.0);
                // Mittig: Die Schrift ist etwa 6 Pixel je Zeichen breit.
                let centred = |ctx: &mut DrawContext, t: &str, y: f32, c: Color| {
                    let x = room_w() / 2.0 - t.chars().count() as f32 * 3.0;
                    ctx.draw_text(t, x, y, c);
                };
                ctx.draw_rect(
                    Rect::new(60.0, 86.0, 360.0, 92.0),
                    Color::new(0.02, 0.02, 0.05, 0.88),
                );
                centred(ctx, &locale.get("archiv_credits_title"), 100.0, gold);
                let end = match ending {
                    Ending::A => locale.get("archiv_credits_end_a"),
                    Ending::B => locale.get("archiv_credits_end_b"),
                };
                centred(ctx, &end, 124.0, text);
                centred(ctx, &locale.get("archiv_credits_thanks"), 160.0, dim);
                locale.get("archiv_controls_talk")
            }
        };
        if let Some((notice, _)) = self.notice {
            let msg = match notice {
                Notice::RunLost => locale.get("archiv_run_lost"),
                Notice::Splitter => locale.get("archiv_splitter_found"),
                Notice::SecretLocked => locale.get("archiv_secret_locked"),
                Notice::Sevra => locale.get("archiv_sevra_help"),
                Notice::Orin => locale.get("archiv_orin_help"),
                Notice::FightLost => locale.get("archiv_fight_lost"),
            };
            ctx.draw_rect(
                Rect::new(20.0, 120.0, 440.0, 22.0),
                Color::new(0.02, 0.03, 0.06, 0.8),
            );
            ctx.draw_text(&msg, 28.0, 126.0, Color::new(1.0, 0.92, 0.75, 1.0));
        }
        if !controls.is_empty() {
            ctx.draw_text(
                &controls,
                crate::HINT_X,
                crate::HINT_Y,
                Color::new(0.5, 0.5, 0.56, 0.75),
            );
        }
    }

    fn heal_with_salve(&mut self, _player: &PlayerData) -> bool {
        // Leben des Laufs bzw. im Kampf (Spec mark-salbe, AC-05).
        match &mut self.phase {
            Phase::Run { .. } if self.lives < self.max_lives => {
                self.lives = self.max_lives;
                true
            }
            Phase::Fight(f) if f.hp < FIGHT_LIVES => {
                f.hp = FIGHT_LIVES;
                true
            }
            _ => false,
        }
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        match &self.phase {
            Phase::Epilogue {
                ending: Ending::A,
                line,
            } if *line >= BESSI_GONE_FROM => None,
            Phase::Credits { ending: Ending::A } => None,
            Phase::Epilogue { .. } | Phase::Credits { .. } => {
                Some((ORIGIN.0 + room_w() / 2.0, ORIGIN.1 + 60.0))
            }
            _ => {
                let (px, py) = self.player_pos()?;
                let side = if self.facing_left { 22.0 } else { -22.0 };
                Some((ORIGIN.0 + px + side, ORIGIN.1 + py - 40.0))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    fn idle() -> ArchivInput {
        ArchivInput::default()
    }

    fn act() -> ArchivInput {
        ArchivInput {
            action: true,
            ..idle()
        }
    }

    fn in_room(room: Room) -> ArchivWorld {
        let mut w = ArchivWorld::new();
        w.action_armed = true;
        w.phase = Phase::Run {
            index: 0,
            room: w.enter_room(room),
        };
        w
    }

    fn room(w: &ArchivWorld) -> &RoomState {
        match &w.phase {
            Phase::Run { room, .. } => room,
            other => panic!("kein Raum, sondern {other:?}"),
        }
    }

    fn room_mut(w: &mut ArchivWorld) -> &mut RoomState {
        match &mut w.phase {
            Phase::Run { room, .. } => room,
            other => panic!("kein Raum, sondern {other:?}"),
        }
    }

    fn index(w: &ArchivWorld) -> usize {
        match &w.phase {
            Phase::Run { index, .. } => *index,
            other => panic!("kein Raum, sondern {other:?}"),
        }
    }

    fn fight(w: &mut ArchivWorld) -> &mut Fight {
        match &mut w.phase {
            Phase::Fight(f) => f,
            other => panic!("kein Kampf, sondern {other:?}"),
        }
    }

    fn in_fight(p: &PlayerData) -> ArchivWorld {
        let mut w = ArchivWorld::new();
        w.action_armed = true;
        w.phase = Phase::Fight(w.new_fight(p));
        w
    }

    fn all_items(p: &mut PlayerData) {
        for i in CHAIN_ITEMS {
            p.inventory.add(i, 1);
        }
    }

    // --- Referenzspieler ----------------------------------------------------

    /// Wählt die Richtung, die in den nächsten Ticks den größten Abstand zu
    /// allen Kugeln hält, und unter gleich sicheren die zum Ziel.
    fn dodge(me: (f32, f32), orbs: &[Orb], goal: (f32, f32)) -> ArchivInput {
        let dt = crate::TICK_DT;
        let mut best = (f32::MIN, idle());
        for dx in [-1.0f32, 0.0, 1.0] {
            for dy in [-1.0f32, 0.0, 1.0] {
                let len = dx.hypot(dy);
                let mut p = me;
                let mut safe = f32::MAX;
                for k in 1..=24 {
                    if len > 0.0 {
                        p.0 = (p.0 + dx / len * PLAYER_SPEED * dt).clamp(16.0, room_w() - 16.0);
                        p.1 = (p.1 + dy / len * PLAYER_SPEED * dt).clamp(16.0, room_h() - 16.0);
                    }
                    for o in orbs {
                        let t = k as f32 * dt;
                        let d = dist(p, (o.x + o.vx * t, o.y + o.vy * t));
                        safe = safe.min(d - k as f32 * 0.4);
                    }
                }
                let score = safe.min(26.0) * 10.0 - dist(p, goal);
                if score > best.0 {
                    best = (score, ArchivInput { dx, dy, ..idle() });
                }
            }
        }
        best.1
    }

    fn bot(w: &ArchivWorld) -> ArchivInput {
        match &w.phase {
            Phase::Run { room, .. } => match room.room {
                Room::Sprung => {
                    let edge =
                        (108.0..128.0).contains(&room.px) || (236.0..256.0).contains(&room.px);
                    ArchivInput {
                        dx: 1.0,
                        jump: room.grounded && edge,
                        ..idle()
                    }
                }
                Room::Flucht => dodge((room.px, room.py), &room.orbs, (80.0, room_h() / 2.0)),
                Room::Wacht => {
                    let (kx, ky) = w.kern;
                    let Some(s) = room
                        .shadows
                        .iter()
                        .min_by(|a, b| (a.x - kx).abs().total_cmp(&(b.x - kx).abs()))
                    else {
                        return idle();
                    };
                    let target = (s.x.clamp(16.0, room_w() - 16.0), ky);
                    let me = (room.px, room.py);
                    if dist(me, (s.x, ky)) <= STRIKE_REACH - 4.0 {
                        return act();
                    }
                    let (dx, dy) = (target.0 - me.0, target.1 - me.1);
                    ArchivInput {
                        dx: if dx.abs() > 2.0 { dx.signum() } else { 0.0 },
                        dy: if dy.abs() > 2.0 { dy.signum() } else { 0.0 },
                        ..idle()
                    }
                }
            },
            Phase::Fight(f) => {
                let me = (f.px, f.py);
                if let Some(k) = f.knot {
                    if dist(me, k) <= KNOT_REACH - 4.0 {
                        return act();
                    }
                }
                let goal = f.knot.unwrap_or((room_w() / 2.0, room_h() - 2.0 * TILE));
                dodge(me, &f.orbs, goal)
            }
            Phase::Choice { .. } => ArchivInput {
                pick: Some(Ending::A),
                ..act()
            },
            _ => act(),
        }
    }

    // --- AC-01, AC-02 ------------------------------------------------------

    #[test]
    fn ac01_runs_start_in_the_first_room_and_reorder() {
        let w = ArchivWorld::new();
        assert_eq!((w.run, index(&w)), (1, 0));
        assert_eq!(room(&w).room, order_for_run(1)[0]);
        let (a, b, c) = (order_for_run(1), order_for_run(2), order_for_run(3));
        assert!(a != b && b != c && a != c);
        assert_eq!(order_for_run(7), order_for_run(1));
    }

    #[test]
    fn ac02_lives_grow_with_shards_and_a_lost_run_starts_over() {
        let mut p = PlayerData::default();
        let mut w = ArchivWorld::new();
        assert_eq!((w.lives, w.max_lives), (3, 3));
        p.set_flag("archiv_splitter_sprung");
        p.set_flag("archiv_splitter_wacht");
        w.start_run(1, &p);
        assert_eq!((w.lives, w.max_lives), (5, 5));
        // In den zweiten Raum, dann alle Leben verlieren.
        w.phase = Phase::Run {
            index: 1,
            room: w.enter_room(Room::Flucht),
        };
        for _ in 0..4 {
            assert!(!w.lose_life(&p));
        }
        assert!(w.lose_life(&p));
        assert_eq!((w.run, w.runs_lost, w.lives, index(&w)), (2, 1, 5, 0));
        assert_eq!(room(&w).room, order_for_run(2)[0]);
    }

    // --- AC-03 -------------------------------------------------------------

    #[test]
    fn ac03_leap_walks_jumps_falls_and_exits() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Sprung);
        for _ in 0..30 {
            w.step(idle(), &mut p);
        }
        let r = room(&w);
        assert!(r.grounded, "steht auf dem Boden");
        assert!((r.py + PLAYER_HALF - 7.0 * TILE).abs() < 0.5);
        let (x0, y0) = (r.px, r.py);
        for _ in 0..30 {
            w.step(ArchivInput { dx: 1.0, ..idle() }, &mut p);
        }
        assert!((room(&w).px - x0 - 2.0 * TILE).abs() < 1.0, "4 Felder/s");
        // Sprung: knapp drei Felder hoch.
        w.step(
            ArchivInput {
                jump: true,
                ..idle()
            },
            &mut p,
        );
        let mut top = f32::MAX;
        for _ in 0..80 {
            w.step(idle(), &mut p);
            top = top.min(room(&w).py);
        }
        let height = y0 - top;
        assert!((80.0..96.0).contains(&height), "Sprunghöhe {height}");
        // In die Grube: ein Leben weniger, zurück zum Start.
        let lives = w.lives;
        for _ in 0..200 {
            w.step(ArchivInput { dx: 1.0, ..idle() }, &mut p);
            if w.lives < lives {
                break;
            }
        }
        assert_eq!(w.lives, lives - 1);
        assert_eq!((room(&w).px, room(&w).py), w.spawn);
        // Am Ausgang ist der Raum geschafft.
        (room_mut(&mut w).px, room_mut(&mut w).py) = (w.exit.0 - 6.0, w.exit.1);
        w.step(idle(), &mut p);
        assert_eq!(index(&w), 1);
    }

    /// Fenster-Befund: Bei niedriger Bildrate fallen Druck und Loslassen
    /// eines kurzen Tipps in denselben Tick; der Sprung muss trotzdem kommen.
    #[test]
    fn ac03_a_short_tap_jumps() {
        use winit::event::ElementState;
        use winit::keyboard::PhysicalKey;

        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.bindings = crate::input::default_bindings();
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Sprung);
        let tick = |w: &mut ArchivWorld, ctx: &mut GameContext, p: &mut PlayerData, tap: bool| {
            if tap {
                for state in [ElementState::Pressed, ElementState::Released] {
                    ctx.input
                        .handle_key_event(PhysicalKey::Code(KeyCode::Space), state);
                }
            }
            ctx.update_actions();
            w.update(ctx, p);
            ctx.input.begin_frame();
        };
        for _ in 0..30 {
            tick(&mut w, &mut ctx, &mut p, false);
        }
        let y0 = room(&w).py;
        tick(&mut w, &mut ctx, &mut p, true);
        for _ in 0..10 {
            tick(&mut w, &mut ctx, &mut p, false);
        }
        assert!(room(&w).py < y0 - 20.0, "Amigo springt nach einem Tipp");
    }

    // --- AC-04, AC-05 ------------------------------------------------------

    #[test]
    fn ac04_flight_hits_cost_a_life_and_twelve_seconds_clear() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Flucht);
        w.lives = 1000;
        let mut first_hit = None;
        for t in 1..FLUCHT_TICKS {
            w.step(idle(), &mut p);
            if first_hit.is_none() && w.lives < 1000 {
                first_hit = Some(t);
                assert_eq!(room(&w).invuln, INVULN_TICKS);
                assert_eq!(w.lives, 999);
            }
            assert!(
                room(&w).orbs.iter().all(|o| o.vx < 0.0),
                "von rechts nach links"
            );
        }
        assert!(first_hit.is_some(), "Stillstehen wird getroffen");
        assert_eq!(index(&w), 0);
        w.step(idle(), &mut p);
        assert_eq!(index(&w), 1, "nach 12 Sekunden geschafft");
    }

    #[test]
    fn ac05_watch_shadows_cost_lives_and_strikes_erase_them() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Wacht);
        w.lives = 100;
        let mut ticks = 0;
        while index(&w) == 0 && ticks < 3000 {
            w.step(idle(), &mut p);
            ticks += 1;
        }
        assert_eq!(
            w.lives,
            100 - SHADOWS,
            "jeder Schatten am Kern kostet ein Leben"
        );
        assert_eq!(index(&w), 1);

        let mut w = in_room(Room::Wacht);
        while room(&w).shadows.is_empty() {
            w.step(idle(), &mut p);
        }
        let x = room(&w).shadows[0].x;
        let ky = w.kern.1;
        (room_mut(&mut w).px, room_mut(&mut w).py) = (x.clamp(16.0, 464.0), ky);
        w.step(act(), &mut p);
        assert!(room(&w).shadows.is_empty(), "Aktion löscht den Schatten");
        // Außer Reichweite geschieht nichts.
        while room(&w).shadows.is_empty() {
            w.step(idle(), &mut p);
        }
        (room_mut(&mut w).px, room_mut(&mut w).py) = (w.kern.0, ky + 3.0 * TILE);
        w.step(act(), &mut p);
        assert_eq!(room(&w).shadows.len(), 1);
    }

    // --- AC-06 -------------------------------------------------------------

    #[test]
    fn ac06_each_room_holds_a_shard_that_stays() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Sprung);
        (room_mut(&mut w).px, room_mut(&mut w).py) = w.splitter;
        w.step(idle(), &mut p);
        assert!(p.has_flag("archiv_splitter_sprung"));
        assert_eq!(w.notice.map(|n| n.0), Some(Notice::Splitter));

        let mut w = in_room(Room::Flucht);
        w.lives = 1000;
        while room(&w).t + 1 < FLUCHT_SPLITTER.0 {
            w.step(idle(), &mut p);
        }
        (room_mut(&mut w).px, room_mut(&mut w).py) = FLUCHT_SPLITTER_POS;
        w.step(idle(), &mut p);
        assert!(p.has_flag("archiv_splitter_flucht"));

        let mut w = in_room(Room::Wacht);
        w.lives = 1000;
        while room(&w).spawned <= GOLD_SHADOW {
            w.step(idle(), &mut p);
        }
        let gold = room(&w).shadows.iter().find(|s| s.gold).map(|s| s.x);
        let x = gold.expect("der fünfte Schatten trägt den Splitter");
        room_mut(&mut w).shadows.retain(|s| s.gold);
        (room_mut(&mut w).px, room_mut(&mut w).py) = (x.clamp(16.0, 464.0), w.kern.1);
        w.step(act(), &mut p);
        assert!(p.has_flag("archiv_splitter_wacht"));
        // Gefunden ist gefunden: kein goldener Schatten mehr, sechs Leben.
        let mut w = in_room(Room::Wacht);
        while room(&w).spawned < SHADOWS {
            w.step(idle(), &mut p);
            w.lives = 1000;
        }
        assert!(room(&w).shadows.iter().all(|s| !s.gold));
        w.start_run(5, &p);
        assert_eq!(w.max_lives, 6);
    }

    #[test]
    fn ac06_the_flight_shard_is_gone_after_nine_seconds() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Flucht);
        while room(&w).t < FLUCHT_SPLITTER.1 {
            w.step(idle(), &mut p);
            w.lives = 1000;
        }
        (room_mut(&mut w).px, room_mut(&mut w).py) = FLUCHT_SPLITTER_POS;
        w.step(idle(), &mut p);
        assert!(!p.has_flag("archiv_splitter_flucht"), "zu spät");
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.bindings = crate::input::default_bindings();
        ctx.register_sprite_texture("archiv/splitter".into(), TextureId(995), 32, 32);
        let mut sprites: Vec<SpriteInstance> = Vec::new();
        {
            let mut d = DrawContext::new(
                &mut sprites,
                &ctx,
                RenderVec2::new(crate::DESIGN_CX, crate::DESIGN_CY),
                crate::SCREEN_W,
                crate::SCREEN_H,
                1.0,
                TextureId(0),
            );
            w.draw(&mut d, &p, &GameLocale::load_embedded());
        }
        assert!(
            sprites.iter().all(|s| s.texture_id != TextureId(995)),
            "nicht mehr gezeichnet"
        );
    }

    #[test]
    fn ac06_the_leap_shard_is_reachable_by_keys() {
        let mut p = PlayerData::default();
        let mut w = in_room(Room::Sprung);
        let mut stage = 0;
        for _ in 0..1200 {
            let r = room(&w);
            let input = match stage {
                0 if r.px >= 395.0 => {
                    stage = 1;
                    continue;
                }
                0 => bot(&w),
                1 if r.grounded && r.py < 170.0 => {
                    stage = 2;
                    continue;
                }
                1 => ArchivInput {
                    dx: 1.0,
                    jump: true,
                    ..idle()
                },
                _ => ArchivInput {
                    dx: -1.0,
                    jump: true,
                    ..idle()
                },
            };
            w.step(input, &mut p);
            if p.has_flag("archiv_splitter_sprung") {
                break;
            }
        }
        assert_eq!(w.lives, 3, "ohne Sturz");
        assert!(p.has_flag("archiv_splitter_sprung"), "Stufe {stage}");
    }

    // --- AC-07 bis AC-09 ---------------------------------------------------

    #[test]
    fn ac07_the_scene_before_the_core_depends_on_earlier_choices() {
        let mut p = PlayerData::default();
        assert_eq!(ArchivWorld::scene_lines(&p), VELA_LINES.to_vec());
        p.set_flag("sevra_allied");
        p.set_flag("orin_forgiven");
        let lines = ArchivWorld::scene_lines(&p);
        assert_eq!(lines[..3], SEVRA_LINES);
        assert_eq!(lines[3..5], ORIN_FORGIVEN_LINES);
        let mut q = PlayerData::default();
        q.set_flag("orin_not_forgiven");
        assert_eq!(ArchivWorld::scene_lines(&q)[0], ORIN_DISTANT_LINES[0]);

        // Der dritte Raum führt ins Gespräch.
        let mut w = in_room(Room::Flucht);
        if let Phase::Run { index, .. } = &mut w.phase {
            *index = 2;
        }
        room_mut(&mut w).t = FLUCHT_TICKS - 1;
        w.lives = 100;
        w.step(idle(), &mut p);
        assert!(matches!(&w.phase, Phase::Talk { line: 0, lines } if lines.len() == 19));
        assert!(p.has_flag("vela_first_seen"));
        for i in 1..19 {
            w.step(act(), &mut p);
            assert!(matches!(&w.phase, Phase::Talk { line, .. } if *line == i));
        }
        w.step(act(), &mut p);
        assert!(matches!(
            w.phase,
            Phase::Choice {
                selected: Ending::A,
                secret: false
            }
        ));
    }

    /// Im Gespräch und bei der Wahl steht Amigo: Die Richtungstasten wählen
    /// das Ende und drehen ihn nicht, die Lauf-Animation bleibt aus.
    #[test]
    fn amigo_stands_still_outside_run_and_fight() {
        let mut w = ArchivWorld::new();
        let mut p = PlayerData::default();
        w.phase = Phase::Choice {
            selected: Ending::A,
            secret: false,
        };
        w.facing_left = false;
        w.step(ArchivInput { dx: -1.0, ..idle() }, &mut p);
        assert!(!w.facing_left, "die Wahl dreht Amigo nicht");
        assert_eq!(w.anim.current_animation, ANIM_STAND);

        // Im Sprung-Raum ist „hoch“ der Sprung, kein Laufen.
        let mut w = in_room(Room::Sprung);
        w.step(ArchivInput { dy: -1.0, ..idle() }, &mut p);
        assert_eq!(w.anim.current_animation, ANIM_STAND);
    }

    #[test]
    fn ac08_ac09_weaving_needs_every_item_and_every_shard() {
        let mut p = PlayerData::default();
        all_items(&mut p);
        assert!(!ArchivWorld::secret_open(&p), "Splitter fehlen");
        for f in SPLITTER_FLAGS {
            p.set_flag(f);
        }
        assert!(ArchivWorld::secret_open(&p));
        p.inventory.remove("voting_seal", 1);
        assert!(!ArchivWorld::secret_open(&p), "ein Gegenstand fehlt");

        // Gesperrt: B geht nicht, A schon.
        let mut w = ArchivWorld::new();
        w.action_armed = true;
        w.phase = Phase::Talk {
            lines: VELA_LINES.to_vec(),
            line: VELA_LINES.len() - 1,
        };
        w.step(act(), &mut p);
        w.step(
            ArchivInput {
                pick: Some(Ending::B),
                ..act()
            },
            &mut p,
        );
        assert!(matches!(w.phase, Phase::Choice { secret: false, .. }));
        assert_eq!(w.notice.map(|n| n.0), Some(Notice::SecretLocked));
        assert!(!p.has_flag("ending_b_chosen") && !p.has_flag("secret_ending_available"));
        w.step(
            ArchivInput {
                pick: Some(Ending::A),
                ..act()
            },
            &mut p,
        );
        assert!(matches!(w.phase, Phase::Fight(_)));
        assert!(p.has_flag("ending_a_chosen"));
    }

    // --- AC-10 bis AC-13 ---------------------------------------------------

    #[test]
    fn ac10_vela_takes_hits_from_pulled_threads_and_a_lost_fight_restarts() {
        let mut p = PlayerData::default();
        let mut w = in_fight(&p);
        assert_eq!((fight(&mut w).hp, fight(&mut w).vela_hp), (5, 8));
        while fight(&mut w).knot.is_none() {
            w.step(idle(), &mut p);
        }
        fight(&mut w).orbs.clear();
        let k = fight(&mut w).knot.unwrap_or_default();
        (fight(&mut w).px, fight(&mut w).py) = k;
        w.step(act(), &mut p);
        assert_eq!(fight(&mut w).vela_hp, 7);
        assert!(fight(&mut w).knot.is_none());
        // Fünf Treffer: der Kampf beginnt von vorn.
        for _ in 0..5 {
            let f = fight(&mut w);
            f.invuln = 0;
            f.orbs = vec![Orb {
                x: f.px,
                y: f.py,
                vx: 0.0,
                vy: 0.0,
            }];
            w.step(idle(), &mut p);
        }
        assert_eq!(w.fight_fails, 1);
        assert_eq!((fight(&mut w).hp, fight(&mut w).vela_hp), (5, 8));
        p.set_flag("four_worlds_lost");
        assert_eq!(fight(&mut in_fight(&p)).vela_hp, 10);
        // Vela feuert selbst: ohne Kugeln im Feld entstehen binnen gut einer
        // Sekunde neue an ihr.
        let mut w = in_fight(&p);
        fight(&mut w).orbs.clear();
        let mut most = 0;
        for _ in 0..80 {
            fight(&mut w).hp = 1000;
            w.step(idle(), &mut p);
            most = most.max(fight(&mut w).orbs.len());
        }
        assert!(most >= 8, "ein Ring aus Kugeln, waren {most}");
    }

    #[test]
    fn ac10_knots_never_appear_at_velas_emitter() {
        // Im Fenster gefunden: In der letzten Stufe lag ein Knoten direkt an
        // der Stelle, aus der die Spirale kommt, und war kaum zu holen.
        let mut p = PlayerData::default();
        let mut w = in_fight(&p);
        let emitter = (w.vela.0, w.vela.1 + TILE);
        let mut seen = 0;
        for _ in 0..4000 {
            let f = fight(&mut w);
            f.hp = 1000;
            f.orbs.clear();
            if let Some(k) = f.knot {
                assert!(dist(k, emitter) >= KNOT_CLEARANCE, "Knoten bei {k:?}");
                f.knot = None;
                f.knot_wait = 1;
                seen += 1;
            }
            w.step(idle(), &mut p);
        }
        assert!(seen > 100, "genug Knoten geprüft: {seen}");
    }

    #[test]
    fn ac10_a_knot_at_amigos_body_can_be_pulled_not_only_at_his_feet() {
        // Im Fenster gefunden: Wer den Knoten mit Amigos Körper berührt (die
        // Figur steht über dem Bezugspunkt an den Füßen), zog vorher nichts.
        let mut p = PlayerData::default();
        for (above, pulls) in [(0.0, true), (22.0, true), (44.0, true), (80.0, false)] {
            let mut w = in_fight(&p);
            let f = fight(&mut w);
            f.orbs.clear();
            f.invuln = 1000;
            f.knot = Some((f.px, f.py - above));
            w.step(act(), &mut p);
            assert_eq!(
                fight(&mut w).vela_hp < 8,
                pulls,
                "Knoten {above} Pixel über den Füßen"
            );
        }
    }

    #[test]
    fn ac11_helpers_are_one_moment_each() {
        let hit = |w: &mut ArchivWorld, p: &mut PlayerData| {
            let f = fight(w);
            f.invuln = 0;
            f.orbs.push(Orb {
                x: f.px,
                y: f.py,
                vx: 0.0,
                vy: 0.0,
            });
            f.orbs.push(Orb {
                x: 10.0,
                y: 10.0,
                vx: 0.0,
                vy: 0.0,
            });
            w.step(idle(), p);
        };
        let mut p = PlayerData::default();
        p.set_flag("sevra_allied");
        let mut w = in_fight(&p);
        hit(&mut w, &mut p);
        assert!(fight(&mut w).orbs.is_empty(), "Sevra fegt alle Kugeln fort");
        assert_eq!(w.notice.map(|n| n.0), Some(Notice::Sevra));
        hit(&mut w, &mut p);
        assert_eq!(fight(&mut w).orbs.len(), 2, "nur einmal");

        let mut p = PlayerData::default();
        p.set_flag("orin_forgiven");
        let mut w = in_fight(&p);
        fight(&mut w).hp = 2;
        hit(&mut w, &mut p);
        assert_eq!(fight(&mut w).hp, 3, "Orin heilt bei einem Leben");
        fight(&mut w).hp = 2;
        hit(&mut w, &mut p);
        assert_eq!(fight(&mut w).hp, 1, "nur einmal");

        let mut child = PlayerData::default();
        child.set_flag("glaszeit_saved_child");
        let mut klang = PlayerData::default();
        klang.set_flag("glaszeit_saved_klangwesen");
        let base = ArchivWorld::orb_speed(&PlayerData::default());
        assert!(ArchivWorld::orb_speed(&child) < base);
        assert!(ArchivWorld::orb_speed(&klang) > base);
    }

    #[test]
    fn ac12_weaving_transforms_without_a_fight() {
        let mut p = PlayerData::default();
        all_items(&mut p);
        for f in SPLITTER_FLAGS {
            p.set_flag(f);
        }
        let mut w = ArchivWorld::new();
        w.action_armed = true;
        w.phase = Phase::Talk {
            lines: VELA_LINES.to_vec(),
            line: VELA_LINES.len() - 1,
        };
        w.step(act(), &mut p);
        assert!(p.has_flag("secret_ending_available"));
        w.step(
            ArchivInput {
                pick: Some(Ending::B),
                ..act()
            },
            &mut p,
        );
        assert!(p.has_flag("ending_b_chosen") && !p.has_flag("ending_a_chosen"));
        assert!(matches!(w.phase, Phase::Transform { t: 0 }));
        for _ in 0..TRANSFORM_TICKS {
            w.step(idle(), &mut p);
        }
        assert!(matches!(
            w.phase,
            Phase::Epilogue {
                ending: Ending::B,
                line: 0
            }
        ));
    }

    #[test]
    fn ac13_ac14_the_last_hit_leads_through_the_epilogue_to_the_end() {
        let mut p = PlayerData::default();
        for id in OTHER_WORLDS {
            p.worlds_completed.insert(id.into());
        }
        let mut w = in_fight(&p);
        w.runs_lost = 1;
        let f = fight(&mut w);
        f.vela_hp = 1;
        f.knot = Some((f.px, f.py));
        w.step(act(), &mut p);
        assert!(matches!(
            w.phase,
            Phase::Epilogue {
                ending: Ending::A,
                line: 0
            }
        ));
        for _ in 0..EPILOGUE_A.len() {
            assert!(matches!(w.step(act(), &mut p), WorldAction::Continue));
        }
        assert!(matches!(w.phase, Phase::Credits { ending: Ending::A }));
        assert!(matches!(w.step(idle(), &mut p), WorldAction::Continue));
        assert!(matches!(
            w.step(act(), &mut p),
            WorldAction::Complete { stars: 2 }
        ));
        assert!(p.has_flag("all_worlds_complete"));
        let mut q = PlayerData::default();
        q.worlds_completed.insert("meridian".into());
        let mut w = ArchivWorld::new();
        w.action_armed = true;
        w.phase = Phase::Credits { ending: Ending::B };
        w.step(act(), &mut q);
        assert!(!q.has_flag("all_worlds_complete"), "nicht alle Welten");

        for (lost, fails, stars) in [(0, 0, 3), (1, 0, 2), (1, 1, 2), (2, 1, 1), (0, 3, 1)] {
            let mut w = ArchivWorld::new();
            (w.runs_lost, w.fight_fails) = (lost, fails);
            assert_eq!(w.stars(), stars, "{lost}+{fails}");
        }
    }

    // --- AC-15 -------------------------------------------------------------

    impl crate::replay::ReplayWorld for ArchivWorld {
        type Input = ArchivInput;

        fn replay_step(&mut self, input: ArchivInput, player: &mut PlayerData) -> WorldAction {
            self.step(input, player)
        }
    }

    const REFERENCE_FLAGS: [&[&str]; 3] = [
        &["orin_not_forgiven"],
        &["sevra_allied", "orin_forgiven", "glaszeit_saved_child"],
        &["four_worlds_lost", "glaszeit_saved_klangwesen"],
    ];

    /// AC-15: Der Bot spielt mit diesen Story-Flags vom Lauf bis zum Ende;
    /// seine Eingaben laufen über das Band (Spec replays).
    fn reference_run_with(flags: &[&str]) -> crate::replay::Recording<ArchivInput> {
        let mut p = PlayerData::default();
        for f in flags {
            p.set_flag(f);
        }
        let mut tape = crate::replay::Tape::new(&p);
        let mut w = ArchivWorld::new();
        let mut result = None;
        let mut fewest_lives = w.lives;
        for _ in 0..20_000 {
            let input = bot(&w);
            if let Phase::Run { .. } = &w.phase {
                fewest_lives = fewest_lives.min(w.lives);
            }
            if let WorldAction::Complete { stars } = tape.step(&mut w, input, &mut p) {
                result = Some(stars);
                break;
            }
        }
        assert_eq!(
            (w.runs_lost, w.fight_fails, fewest_lives),
            (0, 0, 3),
            "ohne Verlust mit {flags:?}"
        );
        assert_eq!(result, Some(3), "{flags:?}");
        assert!(p.has_flag("ending_a_chosen"));
        tape.finish()
    }

    /// Die aufgezeichnete Sitzung: mit beiden Helfern im Kampf.
    fn reference_run() -> crate::replay::Recording<ArchivInput> {
        reference_run_with(REFERENCE_FLAGS[1])
    }

    #[test]
    fn ac15_a_reference_player_clears_a_run_and_wins_the_fight() {
        for flags in REFERENCE_FLAGS {
            reference_run_with(flags);
        }
    }

    /// Spec replays AC-01 bis AC-03: Die Eingaben des Referenzspielers sind
    /// aufgezeichnet; abgespielt ergeben sie die hinterlegten Hashes.
    #[test]
    fn replay_ac01_ac02_ac03_archiv_golden() {
        let fresh = reference_run();
        crate::replay::check_golden("archiv", &fresh, ArchivWorld::new);
    }

    /// Spielt das Archiv vom Betreten bis zum Abschluss nur über echte
    /// Tastenereignisse und `World::update` durch (wie im Engine-Loop): Die
    /// Tastenbelegung trägt Lauf, Gespräch, Wahl, Kampf, Epilog und Abspann.
    fn play_with_keys(p: &mut PlayerData, ending: Ending) -> (Vec<String>, Option<u8>) {
        use winit::event::ElementState;
        use winit::keyboard::PhysicalKey;

        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.bindings = crate::input::default_bindings();
        let mut w = ArchivWorld::new();
        w.init(&mut ctx);
        let mut seen = Vec::new();
        let mut result = None;
        for _ in 0..30_000 {
            let mut input = if w.needs_start { idle() } else { bot(&w) };
            if input.pick.is_some() {
                input.pick = Some(ending);
            }
            let mut held = Vec::new();
            let mut pressed = Vec::new();
            if input.dx < 0.0 {
                held.push(KeyCode::KeyA);
            }
            if input.dx > 0.0 {
                held.push(KeyCode::KeyD);
            }
            if input.dy < 0.0 {
                held.push(KeyCode::KeyW);
            }
            if input.dy > 0.0 {
                held.push(KeyCode::KeyS);
            }
            if input.jump {
                held.push(KeyCode::Space);
            }
            match input.pick {
                Some(Ending::A) => pressed.push(KeyCode::Digit1),
                Some(Ending::B) => pressed.push(KeyCode::Digit2),
                None => {}
            }
            if input.action {
                pressed.push(KeyCode::KeyE);
            }
            for &k in pressed.iter().chain(&held) {
                ctx.input
                    .handle_key_event(PhysicalKey::Code(k), ElementState::Pressed);
            }
            ctx.update_actions();
            let action = w.update(&mut ctx, p);
            for &k in pressed.iter().chain(&held) {
                ctx.input
                    .handle_key_event(PhysicalKey::Code(k), ElementState::Released);
            }
            ctx.input.begin_frame();
            let name = match &w.phase {
                Phase::Run { room, .. } => format!("{:?}", room.room),
                Phase::Talk { .. } => "Talk".into(),
                Phase::Choice { .. } => "Choice".into(),
                Phase::Fight(_) => "Fight".into(),
                Phase::Transform { .. } => "Transform".into(),
                Phase::Epilogue { .. } => "Epilogue".into(),
                Phase::Credits { .. } => "Credits".into(),
            };
            if seen.last() != Some(&name) {
                seen.push(name);
            }
            if let WorldAction::Complete { stars } = action {
                result = Some(stars);
                break;
            }
        }
        (seen, result)
    }

    #[test]
    fn ac15_the_whole_archive_plays_through_with_real_keys() {
        let mut p = PlayerData::default();
        p.set_flag("sevra_allied");
        p.set_flag("orin_forgiven");
        let (seen, result) = play_with_keys(&mut p, Ending::A);
        assert_eq!(
            seen,
            ["Sprung", "Flucht", "Wacht", "Talk", "Choice", "Fight", "Epilogue", "Credits"],
            "Phasenfolge"
        );
        assert_eq!(result, Some(3), "ohne Verlust abgeschlossen");
        assert!(p.has_flag("ending_a_chosen") && p.has_flag("vela_first_seen"));
        assert!(p.worlds_visited.contains("archiv"));
    }

    #[test]
    fn ac12_the_secret_ending_plays_through_with_real_keys() {
        let mut p = PlayerData::default();
        all_items(&mut p);
        for f in SPLITTER_FLAGS {
            p.set_flag(f);
        }
        let (seen, result) = play_with_keys(&mut p, Ending::B);
        assert_eq!(
            seen,
            [
                "Sprung",
                "Flucht",
                "Wacht",
                "Talk",
                "Choice",
                "Transform",
                "Epilogue",
                "Credits"
            ],
            "Phasenfolge"
        );
        assert_eq!(result, Some(3));
        assert!(p.has_flag("ending_b_chosen") && !p.has_flag("ending_a_chosen"));
    }

    #[test]
    fn ac15_the_bot_survives_every_order_of_rooms() {
        for run in 1..=6 {
            let mut p = PlayerData::default();
            let mut w = ArchivWorld::new();
            w.start_run(run, &p);
            w.action_armed = true;
            for _ in 0..10_000 {
                if !matches!(w.phase, Phase::Run { .. }) {
                    break;
                }
                w.step(bot(&w), &mut p);
            }
            assert!(matches!(w.phase, Phase::Talk { .. }), "Lauf {run}");
            assert_eq!((w.runs_lost, w.lives), (0, 3), "Lauf {run}");
        }
    }

    // --- AC-17 bis AC-19 ---------------------------------------------------

    #[test]
    fn ac17_the_level_file_is_valid_and_bad_ones_are_rejected() {
        amigo_engine::amigo_core::level::level_from_str(LEVEL_SOURCE).expect("Editor liest sie");
        let reason = |src: String| match load_level_from_str(&src)
            .and_then(|l| ArchivWorld::from_level(&l))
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
        ArchivWorld::new().init(&mut ctx);
        assert_eq!(ctx.editor_hints().level.as_deref(), Some(LEVEL_NAME));
        assert_eq!(ctx.editor_hints().entity_types.len(), ENTITIES.len());
    }

    #[test]
    fn ac18_line_keys_exist_in_both_languages() {
        let de = include_str!("../../../../assets/locale/de.ron");
        let en = include_str!("../../../../assets/locale/en.ron");
        let mut keys: Vec<&str> = Vec::new();
        for lines in [
            &SEVRA_LINES[..],
            &ORIN_FORGIVEN_LINES,
            &ORIN_DISTANT_LINES,
            &VELA_LINES,
            &EPILOGUE_A,
            &EPILOGUE_B,
        ] {
            for (speaker, text) in lines {
                keys.push(text);
                if !speaker.is_empty() {
                    keys.push(speaker);
                }
            }
        }
        for k in keys {
            let needle = format!("\"{k}\":");
            assert!(de.contains(&needle), "{k} fehlt in de.ron");
            assert!(en.contains(&needle), "{k} fehlt in en.ron");
        }
        assert!(wrap(&"wort ".repeat(40), 66).iter().all(|r| r.len() <= 66));
    }

    #[test]
    fn ac18_ac19_every_phase_draws_and_falls_back_to_rectangles() {
        let draw = |w: &ArchivWorld, ctx: &GameContext| {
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
        ctx.bindings = crate::input::default_bindings();
        for (k, (name, w, h)) in SPRITES.iter().enumerate() {
            ctx.register_sprite_texture(name.to_string(), TextureId(990 + k as u32), *w, *h);
        }
        let uses =
            |l: &[SpriteInstance], k: u32| l.iter().any(|s| s.texture_id == TextureId(990 + k));
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let p = PlayerData::default();

        let mut w = in_room(Room::Sprung);
        assert!(uses(&draw(&w, &ctx), 8), "Ausgang");
        let l = draw(&w, &ctx);
        assert!(
            l.iter().filter(|s| s.texture_id == TextureId(991)).count() >= 15 * 8,
            "Kacheln aus archiv/tiles"
        );
        assert!(uses(&l, 0), "Amigo als Sprite");
        assert!(uses(&draw(&w, &ctx), 5), "Splitter");
        w = in_room(Room::Wacht);
        room_mut(&mut w).shadows.push(Shadow {
            x: 100.0,
            from_left: true,
            gold: false,
        });
        let l = draw(&w, &ctx);
        assert!(uses(&l, 4) && uses(&l, 2), "Kern und Schatten");
        assert!(draw(&w, &bare).iter().all(|s| s.texture_id == TextureId(0)));
        w = in_room(Room::Flucht);
        room_mut(&mut w).orbs.push(Orb {
            x: 200.0,
            y: 100.0,
            vx: -1.0,
            vy: 0.0,
        });
        assert!(uses(&draw(&w, &ctx), 6), "Datenkugel");
        assert!(w.companion_pos(&p).is_some());

        let mut w = in_fight(&p);
        fight(&mut w).knot = Some((100.0, 150.0));
        let l = draw(&w, &ctx);
        assert!(uses(&l, 9) && uses(&l, 7), "Vela und Knoten");
        assert!(draw(&w, &bare).iter().all(|s| s.texture_id == TextureId(0)));
        assert!(w.companion_pos(&p).is_some());

        for phase in [
            Phase::Talk {
                lines: VELA_LINES.to_vec(),
                line: 2,
            },
            Phase::Choice {
                selected: Ending::B,
                secret: false,
            },
            Phase::Transform { t: 100 },
            Phase::Epilogue {
                ending: Ending::B,
                line: 5,
            },
            Phase::Credits { ending: Ending::B },
        ] {
            w.phase = phase;
            assert!(!draw(&w, &ctx).is_empty());
            assert!(w.companion_pos(&p).is_some(), "Bessi bleibt in Ende B");
        }
        w.phase = Phase::Epilogue {
            ending: Ending::A,
            line: BESSI_GONE_FROM - 1,
        };
        assert!(w.companion_pos(&p).is_some());
        w.phase = Phase::Epilogue {
            ending: Ending::A,
            line: BESSI_GONE_FROM,
        };
        assert!(w.companion_pos(&p).is_none(), "Bessi löst sich auf");
        w.phase = Phase::Credits { ending: Ending::A };
        assert!(w.companion_pos(&p).is_none());
    }

    // --- Spec mark-salbe -----------------------------------------------------

    #[test]
    fn marrow_salve_refills_the_runs_lives_and_the_fight() {
        let p = PlayerData::default();
        let mut w = in_room(Room::Flucht);
        w.lives = 1;
        assert!(w.heal_with_salve(&p));
        assert_eq!(w.lives, w.max_lives);
        assert!(!w.heal_with_salve(&p), "volle Leben: nichts zu heilen");
        let mut w = in_fight(&p);
        fight(&mut w).hp = 2;
        assert!(w.heal_with_salve(&p));
        assert_eq!(fight(&mut w).hp, FIGHT_LIVES);
        w.phase = Phase::Talk {
            lines: VELA_LINES.to_vec(),
            line: 0,
        };
        assert!(!w.heal_with_salve(&p), "im Gespräch kein Leben zu füllen");
    }

    #[test]
    fn marrow_salve_is_used_only_when_amigo_is_hurt() {
        let mut p = PlayerData::default();
        p.inventory.add("marrow_salve", 3);
        let mut w = in_room(Room::Wacht);
        w.lives = 1;
        let max = w.max_lives;
        let mut active = crate::worlds::ActiveWorld {
            world_id: "archiv".into(),
            genre: Genre::Roguelike,
            inner: Box::new(w),
        };
        // Volle Lebenspunkte, aber ein Leben fehlt: die Welt heilt.
        assert!(crate::worlds::apply_marrow_salve(&mut p, Some(&mut active)));
        assert_eq!(p.inventory.count("marrow_salve"), 2);
        assert!(!crate::worlds::apply_marrow_salve(
            &mut p,
            Some(&mut active)
        ));
        assert_eq!(p.inventory.count("marrow_salve"), 2, "nichts zu heilen");
        // Lebenspunkte unter dem Maximum, ohne Welt (Loom).
        p.hp = 30;
        assert!(crate::worlds::apply_marrow_salve(&mut p, None));
        assert_eq!((p.hp, p.inventory.count("marrow_salve")), (p.max_hp, 1));
        p.inventory.remove("marrow_salve", 1);
        p.hp = 30;
        assert!(
            !crate::worlds::apply_marrow_salve(&mut p, None),
            "keine Salbe"
        );
        assert_eq!(p.hp, 30);
        assert!(max > 1);
    }
}
