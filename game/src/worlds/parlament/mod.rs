// Welt 10: Das Parlament der Krähen (Taktik auf dem Raster)
//
// Kern-Mechanik: Amigo gibt einer Fraktion seine Stimme und führt dann eine
// Krähen-Schar in einer Runden-Schlacht gegen Velas Schatten. Die Fraktion
// bestimmt die Einheiten; Sevra kämpft immer mit und wird Verbündete, wenn
// sie überlebt.
//
// Cross-World: verriegelt durch das Knochenmark aus dem Knochenhain.
// Belohnung: Stimmsiegel (schaltet die Glaszeit frei).
//
// Spec: docs/specs/parlament.md

use std::collections::VecDeque;

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{Genre, World, WorldAction, NO_SOLID_LAYER};
use amigo_engine::amigo_core::level_loader::load_level_from_str;

/// Feldgröße in Pixeln (ADR-002).
const TILE: f32 = 32.0;
/// Linke obere Ecke des Rasters im Entwurfsbereich.
const ORIGIN: (f32, f32) = (48.0, 7.0);
/// Abstand zwischen zwei Schatten-Handlungen (Technical notes).
const ENEMY_STEP_TICKS: u32 = 20;
/// Dauer der Sieges- und Niederlagen-Meldung.
const END_TICKS: u32 = 120;

/// Name der Level-Datei unter `assets/levels/` (ADR-003).
pub const LEVEL_NAME: &str = "parlament";
const LEVEL_SOURCE: &str = include_str!("../../../../assets/levels/parlament.amigo");
const ENTITY_CROW: &str = "kraehe";
const ENTITY_SEVRA: &str = "sevra";
const ENTITY_SHADOW: &str = "schatten";

/// Kachelblatt: Bilder 0–1 Boden, 2 Nest/Ast.
const TILESET: &str = "parlament/tiles";
const FRAME_NEST: usize = 2;

/// Sprites des Parlaments mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 7] = [
    (TILESET, 96, 32),
    ("parlament/spaeher", 32, 32),
    ("parlament/sturm", 32, 32),
    ("parlament/bomber", 32, 32),
    ("parlament/heiler", 32, 32),
    ("parlament/sevra", 32, 32),
    ("parlament/schatten", 32, 32),
];

/// Die drei Fraktionen (AC-01, AC-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faction {
    Raben,
    Dohlen,
    Elstern,
}

impl Faction {
    pub const ALL: [Faction; 3] = [Faction::Raben, Faction::Dohlen, Faction::Elstern];

    /// Die drei Krähen dieser Fraktion; Sevra kommt immer dazu.
    fn crows(self) -> [Kind; 3] {
        match self {
            Faction::Raben => [Kind::Sturm, Kind::Sturm, Kind::Spaeher],
            Faction::Dohlen => [Kind::Sturm, Kind::Heiler, Kind::Spaeher],
            Faction::Elstern => [Kind::Bomber, Kind::Bomber, Kind::Spaeher],
        }
    }

    fn flag(self) -> &'static str {
        match self {
            Faction::Raben => "parlament_raben",
            Faction::Dohlen => "parlament_dohlen",
            Faction::Elstern => "parlament_elstern",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Spaeher,
    Sturm,
    Bomber,
    Heiler,
    Sevra,
    Schatten,
}

/// Werte einer Einheit (AC-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub hp: i32,
    pub atk: i32,
    pub moves: i32,
    pub min_range: i32,
    pub max_range: i32,
    pub heal: i32,
}

impl Kind {
    pub fn stats(self) -> Stats {
        let s = |hp, atk, moves, min_range, max_range, heal| Stats {
            hp,
            atk,
            moves,
            min_range,
            max_range,
            heal,
        };
        match self {
            Kind::Spaeher => s(6, 2, 5, 1, 1, 0),
            Kind::Sturm => s(10, 5, 3, 1, 1, 0),
            Kind::Bomber => s(7, 4, 3, 2, 2, 0),
            Kind::Heiler => s(7, 1, 4, 1, 1, 4),
            Kind::Sevra => s(9, 4, 4, 1, 1, 0),
            Kind::Schatten => s(8, 3, 3, 1, 1, 0),
        }
    }

    fn sprite(self) -> &'static str {
        match self {
            Kind::Spaeher => "parlament/spaeher",
            Kind::Sturm => "parlament/sturm",
            Kind::Bomber => "parlament/bomber",
            Kind::Heiler => "parlament/heiler",
            Kind::Sevra => "parlament/sevra",
            Kind::Schatten => "parlament/schatten",
        }
    }

    fn enemy(self) -> bool {
        self == Kind::Schatten
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub kind: Kind,
    pub cell: (i32, i32),
    pub hp: i32,
    pub acted: bool,
}

/// Was der eigene Zug gerade tut (AC-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Browse,
    /// Einheit gewählt, Zielfeld gesucht.
    Move(usize),
    /// Einheit gezogen (von `from`), Ziel gesucht.
    Act {
        unit: usize,
        from: (i32, i32),
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Choose,
    Battle,
    Won(u32),
    Lost(u32),
}

/// Eingabe eines Ticks; alles bedeutet „in diesem Tick gedrückt“.
#[derive(Debug, Clone, Copy, Default)]
struct ParlamentInput {
    dx: i32,
    dy: i32,
    action: bool,
    back: bool,
    end_turn: bool,
}

pub struct ParlamentWorld {
    width: i32,
    height: i32,
    solid: Vec<bool>,
    ground: Vec<usize>,
    crow_cells: [(i32, i32); 3],
    sevra_cell: (i32, i32),
    shadow_cells: Vec<(i32, i32)>,

    stage: Stage,
    choice: usize,
    faction: Faction,
    units: Vec<Unit>,
    player_turn: bool,
    mode: Mode,
    cursor: (i32, i32),
    /// Tick-Zähler im Zug der Schatten.
    enemy_wait: u32,
    losses: u32,
    action_armed: bool,
}

impl Default for ParlamentWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn manhattan(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

impl ParlamentWorld {
    pub fn new() -> Self {
        match load_level_from_str(LEVEL_SOURCE).and_then(|level| Self::from_level(&level)) {
            Ok(world) => world,
            Err(e) => {
                eprintln!("Parlament: eingebettetes Level unbrauchbar ({e}), freies Feld");
                Self::open_field()
            }
        }
    }

    /// Baut die Welt aus einem geladenen Level; lehnt unbrauchbare mit Grund ab.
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
        let cell = |(x, y): (f32, f32)| {
            (
                ((x / TILE).floor() as i32).clamp(0, width - 1),
                ((y / TILE).floor() as i32).clamp(0, height - 1),
            )
        };
        let crows: Vec<_> = level
            .spawn_points(ENTITY_CROW)
            .into_iter()
            .map(cell)
            .collect();
        let crow_cells: [(i32, i32); 3] = crows
            .try_into()
            .map_err(|v: Vec<_>| format!("{} Entities `{ENTITY_CROW}`, erwartet drei", v.len()))?;
        let sevra_cell = match level.spawn_points(ENTITY_SEVRA).as_slice() {
            [p] => cell(*p),
            [] => return Err(format!("Entity `{ENTITY_SEVRA}` fehlt")),
            more => {
                return Err(format!(
                    "{} Entities `{ENTITY_SEVRA}`, erwartet eine",
                    more.len()
                ))
            }
        };
        let shadow_cells: Vec<_> = level
            .spawn_points(ENTITY_SHADOW)
            .into_iter()
            .map(cell)
            .collect();
        if shadow_cells.is_empty() {
            return Err(format!("Entity `{ENTITY_SHADOW}` fehlt"));
        }
        let cells = (width * height) as usize;
        let ground = match level.find_layer("boden") {
            Some(l) if l.tiles.len() == cells => l
                .tiles
                .iter()
                .map(|&t| if t == 2 { 1 } else { 0 })
                .collect(),
            _ => vec![0; cells],
        };
        Ok(Self::assemble(
            (width, height),
            level.solid_grid(),
            ground,
            crow_cells,
            sevra_cell,
            shadow_cells,
        ))
    }

    /// Ein freies Feld: nur der Rückfall von `new`.
    fn open_field() -> Self {
        let (width, height) = (12, 8);
        let cells = (width * height) as usize;
        Self::assemble(
            (width, height),
            vec![false; cells],
            vec![0; cells],
            [(1, 2), (1, 4), (1, 6)],
            (2, 3),
            vec![(10, 2), (10, 4), (10, 6)],
        )
    }

    fn assemble(
        (width, height): (i32, i32),
        solid: Vec<bool>,
        ground: Vec<usize>,
        crow_cells: [(i32, i32); 3],
        sevra_cell: (i32, i32),
        shadow_cells: Vec<(i32, i32)>,
    ) -> Self {
        Self {
            width,
            height,
            solid,
            ground,
            crow_cells,
            sevra_cell,
            shadow_cells,
            stage: Stage::Choose,
            choice: 0,
            faction: Faction::Raben,
            units: Vec::new(),
            player_turn: true,
            mode: Mode::Browse,
            cursor: crow_cells[0],
            enemy_wait: 0,
            losses: 0,
            action_armed: false,
        }
    }

    fn reload_from_disk(&mut self, ctx: &GameContext) {
        match ctx
            .load_level(LEVEL_NAME)
            .and_then(|level| Self::from_level(&level))
        {
            Ok(world) => *self = world,
            Err(e) => eprintln!("Parlament: Level nicht übernommen ({e})"),
        }
    }

    /// Stellt beide Seiten auf und beginnt den ersten eigenen Zug (AC-02).
    fn start_battle(&mut self) {
        let mut units: Vec<Unit> = self
            .faction
            .crows()
            .iter()
            .zip(self.crow_cells)
            .map(|(&kind, cell)| Unit {
                kind,
                cell,
                hp: kind.stats().hp,
                acted: false,
            })
            .collect();
        units.push(Unit {
            kind: Kind::Sevra,
            cell: self.sevra_cell,
            hp: Kind::Sevra.stats().hp,
            acted: false,
        });
        for &cell in &self.shadow_cells {
            units.push(Unit {
                kind: Kind::Schatten,
                cell,
                hp: Kind::Schatten.stats().hp,
                acted: false,
            });
        }
        self.units = units;
        self.stage = Stage::Battle;
        self.player_turn = true;
        self.mode = Mode::Browse;
        self.cursor = self.crow_cells[0];
    }

    fn in_bounds(&self, (c, r): (i32, i32)) -> bool {
        c >= 0 && r >= 0 && c < self.width && r < self.height
    }

    fn is_solid(&self, cell: (i32, i32)) -> bool {
        !self.in_bounds(cell) || self.solid[(cell.1 * self.width + cell.0) as usize]
    }

    fn unit_at(&self, cell: (i32, i32)) -> Option<usize> {
        self.units.iter().position(|u| u.cell == cell)
    }

    /// Felder, die Einheit `i` mit ihrer Bewegung erreicht (AC-04): Verbündete
    /// lassen sie durch, Gegner nicht; enden darf sie nur auf freien Feldern.
    fn reachable(&self, i: usize) -> Vec<(i32, i32)> {
        let unit = &self.units[i];
        let moves = unit.kind.stats().moves;
        let mut dist = vec![i32::MAX; (self.width * self.height) as usize];
        let idx = |c: (i32, i32)| (c.1 * self.width + c.0) as usize;
        let mut queue = VecDeque::from([unit.cell]);
        dist[idx(unit.cell)] = 0;
        let mut out = Vec::new();
        while let Some(cell) = queue.pop_front() {
            let d = dist[idx(cell)];
            if self.unit_at(cell).is_none_or(|j| j == i) {
                out.push(cell);
            }
            if d == moves {
                continue;
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cell.0 + dc, cell.1 + dr);
                if self.is_solid(n) || dist[idx(n)] != i32::MAX {
                    continue;
                }
                if self
                    .unit_at(n)
                    .is_some_and(|j| self.units[j].kind.enemy() != unit.kind.enemy())
                {
                    continue;
                }
                dist[idx(n)] = d + 1;
                queue.push_back(n);
            }
        }
        out
    }

    /// Ziele von Einheit `i` auf ihrem jetzigen Feld: Gegner in Reichweite,
    /// bei der Heilerin auch verwundete Verbündete daneben.
    fn targets(&self, i: usize) -> Vec<usize> {
        let unit = &self.units[i];
        let st = unit.kind.stats();
        (0..self.units.len())
            .filter(|&j| {
                let other = &self.units[j];
                let d = manhattan(unit.cell, other.cell);
                if other.kind.enemy() != unit.kind.enemy() {
                    (st.min_range..=st.max_range).contains(&d)
                } else {
                    st.heal > 0 && j != i && d == 1 && other.hp < other.kind.stats().hp
                }
            })
            .collect()
    }

    /// Einheit `i` greift `j` an oder heilt sie (AC-03, AC-07).
    fn resolve(&mut self, i: usize, j: usize) {
        let st = self.units[i].kind.stats();
        if self.units[i].kind.enemy() == self.units[j].kind.enemy() {
            let max = self.units[j].kind.stats().hp;
            self.units[j].hp = (self.units[j].hp + st.heal).min(max);
        } else {
            self.units[j].hp -= st.atk;
        }
        self.units[i].acted = true;
        self.units.retain(|u| u.hp > 0);
    }

    fn living(&self, enemy: bool) -> usize {
        self.units
            .iter()
            .filter(|u| u.kind.enemy() == enemy)
            .count()
    }

    /// Kürzeste Schrittzahl von `from` zu einem Feld neben/in Reichweite von
    /// `goal` für Einheit `i`, und das Feld, das sie in diesem Zug erreicht.
    fn plan_move(&self, i: usize) -> Option<((i32, i32), usize)> {
        let unit = &self.units[i];
        let st = unit.kind.stats();
        let foes: Vec<usize> = (0..self.units.len())
            .filter(|&j| self.units[j].kind.enemy() != unit.kind.enemy())
            .collect();
        if foes.is_empty() {
            return None;
        }
        // Breitensuche über alle Felder (ohne Bewegungsgrenze), Gegner blockieren.
        let idx = |c: (i32, i32)| (c.1 * self.width + c.0) as usize;
        let mut prev = vec![None; (self.width * self.height) as usize];
        let mut dist = vec![i32::MAX; (self.width * self.height) as usize];
        dist[idx(unit.cell)] = 0;
        let mut queue = VecDeque::from([unit.cell]);
        let mut best: Option<((i32, i32), usize)> = None;
        while let Some(cell) = queue.pop_front() {
            let free = self.unit_at(cell).is_none_or(|j| j == i);
            let in_range = foes.iter().copied().find(|&f| {
                let d = manhattan(cell, self.units[f].cell);
                (st.min_range..=st.max_range).contains(&d)
            });
            if let (true, Some(f)) = (free, in_range) {
                best = Some((cell, f));
                break;
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cell.0 + dc, cell.1 + dr);
                if self.is_solid(n) || dist[idx(n)] != i32::MAX {
                    continue;
                }
                if self
                    .unit_at(n)
                    .is_some_and(|j| self.units[j].kind.enemy() != unit.kind.enemy())
                {
                    continue;
                }
                dist[idx(n)] = dist[idx(cell)] + 1;
                prev[idx(n)] = Some(cell);
                queue.push_back(n);
            }
        }
        let (goal, foe) = best?;
        // Rückwärts bis zum letzten erreichbaren, freien Feld des Wegs.
        let reach = self.reachable(i);
        let mut cell = goal;
        loop {
            if reach.contains(&cell) && dist[idx(cell)] <= st.moves {
                return Some((cell, foe));
            }
            match prev[idx(cell)] {
                Some(p) => cell = p,
                None => return Some((unit.cell, foe)),
            }
        }
    }

    /// Ein Schatten handelt (AC-06).
    fn enemy_act(&mut self, i: usize) {
        let weakest = |w: &Self, i: usize| {
            w.targets(i)
                .into_iter()
                .filter(|&j| !w.units[j].kind.enemy())
                .min_by_key(|&j| (w.units[j].hp, j))
        };
        if weakest(self, i).is_none() {
            if let Some((cell, _)) = self.plan_move(i) {
                self.units[i].cell = cell;
            }
        }
        match weakest(self, i) {
            Some(j) => self.resolve(i, j),
            None => self.units[i].acted = true,
        }
    }

    fn end_player_turn(&mut self) {
        self.player_turn = false;
        self.mode = Mode::Browse;
        self.enemy_wait = 0;
        for u in &mut self.units {
            u.acted = false;
        }
    }

    fn step(&mut self, input: ParlamentInput, player: &mut PlayerData) -> WorldAction {
        if !input.action {
            self.action_armed = true;
        }
        let action = input.action && self.action_armed;
        match self.stage {
            Stage::Choose => {
                if input.dy != 0 {
                    self.choice = (self.choice as i32 + input.dy).rem_euclid(3) as usize;
                }
                if action {
                    self.faction = Faction::ALL[self.choice];
                    player.set_flag(self.faction.flag());
                    self.start_battle();
                }
                WorldAction::Continue
            }
            Stage::Won(t) => {
                if t + 1 >= END_TICKS {
                    if !player.worlds_completed.contains("parlament") {
                        player.inventory.add("voting_seal", 1);
                    }
                    if self.units.iter().any(|u| u.kind == Kind::Sevra) {
                        player.set_flag("sevra_allied");
                    }
                    return WorldAction::Complete {
                        stars: match self.losses {
                            0 => 3,
                            1 | 2 => 2,
                            _ => 1,
                        },
                    };
                }
                self.stage = Stage::Won(t + 1);
                WorldAction::Continue
            }
            Stage::Lost(t) => {
                if t + 1 >= END_TICKS {
                    self.start_battle();
                } else {
                    self.stage = Stage::Lost(t + 1);
                }
                WorldAction::Continue
            }
            Stage::Battle => {
                if self.player_turn {
                    self.player_tick(input, action);
                } else {
                    self.enemy_tick();
                }
                if self.living(true) == 0 {
                    self.stage = Stage::Won(0);
                } else if self.living(false) == 0 {
                    self.losses += 1;
                    self.stage = Stage::Lost(0);
                }
                WorldAction::Continue
            }
        }
    }

    fn player_tick(&mut self, input: ParlamentInput, action: bool) {
        let c = (
            (self.cursor.0 + input.dx).clamp(0, self.width - 1),
            (self.cursor.1 + input.dy).clamp(0, self.height - 1),
        );
        self.cursor = c;
        if input.end_turn {
            self.end_player_turn();
            return;
        }
        match self.mode {
            Mode::Browse => {
                let own = self
                    .unit_at(c)
                    .filter(|&i| !self.units[i].kind.enemy() && !self.units[i].acted);
                if let (true, Some(i)) = (action, own) {
                    self.mode = Mode::Move(i);
                }
            }
            Mode::Move(i) => {
                if input.back {
                    self.mode = Mode::Browse;
                } else if action && self.reachable(i).contains(&c) {
                    let from = self.units[i].cell;
                    self.units[i].cell = c;
                    self.mode = Mode::Act { unit: i, from };
                }
            }
            Mode::Act { unit, from } => {
                if input.back {
                    self.units[unit].cell = from;
                    self.mode = Mode::Move(unit);
                } else if action {
                    if c == self.units[unit].cell {
                        self.units[unit].acted = true;
                        self.mode = Mode::Browse;
                    } else if let Some(j) =
                        self.unit_at(c).filter(|j| self.targets(unit).contains(j))
                    {
                        self.resolve(unit, j);
                        self.mode = Mode::Browse;
                    }
                }
            }
        }
        let open = self.units.iter().any(|u| !u.kind.enemy() && !u.acted);
        if !open && self.mode == Mode::Browse {
            self.end_player_turn();
        }
    }

    fn enemy_tick(&mut self) {
        self.enemy_wait += 1;
        if self.enemy_wait < ENEMY_STEP_TICKS {
            return;
        }
        self.enemy_wait = 0;
        match self.units.iter().position(|u| u.kind.enemy() && !u.acted) {
            Some(i) => self.enemy_act(i),
            None => {
                self.player_turn = true;
                for u in &mut self.units {
                    u.acted = false;
                }
                if let Some(u) = self.units.iter().find(|u| !u.kind.enemy()) {
                    self.cursor = u.cell;
                }
            }
        }
    }

    fn cell_px((c, r): (i32, i32)) -> (f32, f32) {
        (ORIGIN.0 + c as f32 * TILE, ORIGIN.1 + r as f32 * TILE)
    }
}

impl World for ParlamentWorld {
    fn init(&mut self, ctx: &mut GameContext) {
        ctx.set_editor_level(LEVEL_NAME);
        ctx.set_editor_entity_types(&[ENTITY_CROW, ENTITY_SEVRA, ENTITY_SHADOW]);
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
        if ctx.level_reloaded(LEVEL_NAME) && self.stage == Stage::Choose {
            self.reload_from_disk(ctx);
        }
        player.worlds_visited.insert("parlament".into());
        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let i = &ctx.input;
        let mut input = ParlamentInput::default();
        if i.pressed(KeyCode::ArrowLeft) || i.pressed(KeyCode::KeyA) {
            input.dx -= 1;
        }
        if i.pressed(KeyCode::ArrowRight) || i.pressed(KeyCode::KeyD) {
            input.dx += 1;
        }
        if i.pressed(KeyCode::ArrowUp) || i.pressed(KeyCode::KeyW) {
            input.dy -= 1;
        }
        if i.pressed(KeyCode::ArrowDown) || i.pressed(KeyCode::KeyS) {
            input.dy += 1;
        }
        input.action = i.pressed(KeyCode::Space) || i.pressed(KeyCode::KeyE);
        if !(i.held(KeyCode::Space) || i.held(KeyCode::KeyE)) {
            self.action_armed = true;
        }
        input.back = i.pressed(KeyCode::KeyX) || i.pressed(KeyCode::Backspace);
        input.end_turn = i.pressed(KeyCode::Enter);
        self.step(input, player)
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        ctx.draw_rect(crate::view_rect(), Color::new(0.08, 0.07, 0.09, 1.0));
        let text = Color::new(0.92, 0.88, 0.8, 0.95);
        if self.stage == Stage::Choose {
            draw_hud(ctx, player, "Parlament", &Genre::TacticsRPG, locale);
            ctx.draw_text(&locale.get("parlament_choose"), 120.0, 40.0, text);
            let names = [
                locale.get("parlament_raben"),
                locale.get("parlament_dohlen"),
                locale.get("parlament_elstern"),
            ];
            for (k, name) in names.iter().enumerate() {
                let y = 80.0 + k as f32 * 50.0;
                let chosen = k == self.choice;
                ctx.draw_rect(
                    Rect::new(60.0, y - 8.0, 360.0, 34.0),
                    if chosen {
                        Color::new(0.35, 0.28, 0.12, 0.9)
                    } else {
                        Color::new(0.15, 0.13, 0.15, 0.9)
                    },
                );
                ctx.draw_text(name, 72.0, y + 4.0, text);
            }
            ctx.draw_text(
                &locale.get("parlament_choose_controls"),
                crate::HINT_X,
                crate::HINT_Y,
                Color::new(0.5, 0.48, 0.44, 0.75),
            );
            return;
        }

        // --- Raster ---
        for r in 0..self.height {
            for c in 0..self.width {
                let (x, y) = Self::cell_px((c, r));
                let i = (r * self.width + c) as usize;
                let frame = if self.solid[i] {
                    FRAME_NEST
                } else {
                    self.ground[i]
                };
                let before = ctx.sprites.len();
                ctx.draw_frame_ex(TILESET, frame, RenderVec2::new(x, y), |_| {});
                if ctx.sprites.len() == before {
                    let col = if self.solid[i] {
                        Color::new(0.22, 0.15, 0.1, 1.0)
                    } else {
                        Color::new(0.33, 0.25, 0.18, 1.0)
                    };
                    ctx.draw_rect(Rect::new(x, y, TILE - 1.0, TILE - 1.0), col);
                }
            }
        }

        // --- Markierungen ---
        let mark = |ctx: &mut DrawContext, cell: (i32, i32), col: Color| {
            let (x, y) = Self::cell_px(cell);
            ctx.draw_rect(Rect::new(x + 1.0, y + 1.0, TILE - 2.0, TILE - 2.0), col);
        };
        match self.mode {
            Mode::Move(i) if self.player_turn => {
                for cell in self.reachable(i) {
                    mark(ctx, cell, Color::new(0.2, 0.45, 0.95, 0.35));
                }
            }
            Mode::Act { unit, .. } if self.player_turn => {
                // Das eigene Feld: Aktion dort heißt warten.
                mark(ctx, self.units[unit].cell, Color::new(0.95, 0.85, 0.3, 0.3));
                for j in self.targets(unit) {
                    let col = if self.units[j].kind.enemy() {
                        Color::new(0.95, 0.2, 0.2, 0.4)
                    } else {
                        Color::new(0.3, 0.95, 0.4, 0.4)
                    };
                    mark(ctx, self.units[j].cell, col);
                }
            }
            _ => {}
        }

        // --- Einheiten ---
        for u in &self.units {
            let (x, y) = Self::cell_px(u.cell);
            let dim = !u.kind.enemy() && u.acted && self.player_turn;
            let before = ctx.sprites.len();
            ctx.draw_frame_ex(u.kind.sprite(), 0, RenderVec2::new(x, y), |s| {
                if dim {
                    s.tint = Color::new(0.5, 0.5, 0.5, 1.0);
                }
            });
            if ctx.sprites.len() == before {
                let col = if u.kind.enemy() {
                    Color::new(0.25, 0.1, 0.35, 1.0)
                } else {
                    Color::new(0.85, 0.8, 0.7, 1.0)
                };
                ctx.draw_rect(Rect::new(x + 6.0, y + 6.0, 20.0, 20.0), col);
            }
            let frac = u.hp as f32 / u.kind.stats().hp as f32;
            ctx.draw_rect(
                Rect::new(x + 4.0, y + 29.0, 24.0, 2.0),
                Color::new(0.1, 0.05, 0.05, 0.9),
            );
            let bar = if u.kind.enemy() {
                Color::new(0.85, 0.25, 0.35, 1.0)
            } else {
                Color::new(0.4, 0.85, 0.45, 1.0)
            };
            ctx.draw_rect(Rect::new(x + 4.0, y + 29.0, 24.0 * frac, 2.0), bar);
        }

        // --- Cursor ---
        if self.player_turn && self.stage == Stage::Battle {
            let (x, y) = Self::cell_px(self.cursor);
            let col = Color::new(1.0, 0.9, 0.4, 1.0);
            for r in [
                Rect::new(x, y, TILE, 2.0),
                Rect::new(x, y + TILE - 2.0, TILE, 2.0),
                Rect::new(x, y, 2.0, TILE),
                Rect::new(x + TILE - 2.0, y, 2.0, TILE),
            ] {
                ctx.draw_rect(r, col);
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
        draw_hud(ctx, player, "Parlament", &Genre::TacticsRPG, locale);
        let turn = match self.stage {
            Stage::Won(_) => locale.get("parlament_won"),
            Stage::Lost(_) => locale.get("parlament_lost"),
            _ if self.player_turn => locale.get("parlament_your_turn"),
            _ => locale.get("parlament_enemy_turn"),
        };
        ctx.draw_text(&turn, 120.0, crate::HUD_ROW1, text);
        if let Some(i) = self.unit_at(self.cursor) {
            let u = &self.units[i];
            let name = match u.kind {
                Kind::Spaeher => locale.get("parlament_kind_spaeher"),
                Kind::Sturm => locale.get("parlament_kind_sturm"),
                Kind::Bomber => locale.get("parlament_kind_bomber"),
                Kind::Heiler => locale.get("parlament_kind_heiler"),
                Kind::Sevra => locale.get("parlament_kind_sevra"),
                Kind::Schatten => locale.get("parlament_kind_schatten"),
            };
            let st = u.kind.stats();
            ctx.draw_text(
                &locale.get_fmt(
                    "parlament_unit",
                    &[
                        ("name", &name),
                        ("hp", &u.hp.to_string()),
                        ("max", &st.hp.to_string()),
                        ("atk", &st.atk.to_string()),
                    ],
                ),
                120.0,
                crate::HUD_ROW2,
                Color::new(0.85, 0.82, 0.72, 0.9),
            );
        }
        ctx.draw_text(
            &locale.get("parlament_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.5, 0.48, 0.44, 0.75),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        let (x, y) = Self::cell_px(self.cursor);
        Some((x + TILE + 6.0, y - 4.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_assets::atlas_manifest::SpriteFrame;
    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;
    use amigo_engine::SpriteEntry;

    fn idle() -> ParlamentInput {
        ParlamentInput::default()
    }

    fn act() -> ParlamentInput {
        ParlamentInput {
            action: true,
            ..idle()
        }
    }

    /// Eine Welt mitten in der Schlacht mit dieser Fraktion.
    fn battle(faction: Faction) -> (ParlamentWorld, PlayerData) {
        let mut w = ParlamentWorld::new();
        let mut p = PlayerData::default();
        w.choice = Faction::ALL.iter().position(|f| *f == faction).unwrap();
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.stage, Stage::Battle);
        (w, p)
    }

    fn kinds(w: &ParlamentWorld, enemy: bool) -> Vec<Kind> {
        w.units
            .iter()
            .filter(|u| u.kind.enemy() == enemy)
            .map(|u| u.kind)
            .collect()
    }

    /// Eine Einheit an eine Stelle setzen (nur Testaufbau).
    fn unit(kind: Kind, cell: (i32, i32)) -> Unit {
        Unit {
            kind,
            cell,
            hp: kind.stats().hp,
            acted: false,
        }
    }

    #[test]
    fn ac01_the_faction_choice_comes_first_and_wraps() {
        let mut w = ParlamentWorld::new();
        let mut p = PlayerData::default();
        assert_eq!(w.stage, Stage::Choose);
        // Space aus dem Loom gehalten: zählt nicht.
        w.step(act(), &mut p);
        assert_eq!(w.stage, Stage::Choose);
        w.step(ParlamentInput { dy: -1, ..idle() }, &mut p);
        assert_eq!(w.choice, 2, "von oben nach unten umgebrochen");
        w.step(ParlamentInput { dy: 1, ..idle() }, &mut p);
        assert_eq!(w.choice, 0);
    }

    #[test]
    fn ac02_each_faction_brings_its_crows_and_sevra_and_sets_its_flag() {
        for (faction, crows) in [
            (Faction::Raben, [Kind::Sturm, Kind::Sturm, Kind::Spaeher]),
            (Faction::Dohlen, [Kind::Sturm, Kind::Heiler, Kind::Spaeher]),
            (
                Faction::Elstern,
                [Kind::Bomber, Kind::Bomber, Kind::Spaeher],
            ),
        ] {
            let (w, p) = battle(faction);
            let mut want = crows.to_vec();
            want.push(Kind::Sevra);
            assert_eq!(kinds(&w, false), want);
            assert_eq!(kinds(&w, true), vec![Kind::Schatten; 4]);
            let cells: Vec<_> = w.units.iter().take(4).map(|u| u.cell).collect();
            assert_eq!(cells, [(1, 2), (1, 4), (1, 6), (2, 3)]);
            assert!(p.has_flag(faction.flag()));
            assert!(w.player_turn);
        }
    }

    #[test]
    fn ac03_stats_damage_and_capped_healing() {
        let table = [
            (Kind::Spaeher, (6, 2, 5, 1, 1, 0)),
            (Kind::Sturm, (10, 5, 3, 1, 1, 0)),
            (Kind::Bomber, (7, 4, 3, 2, 2, 0)),
            (Kind::Heiler, (7, 1, 4, 1, 1, 4)),
            (Kind::Sevra, (9, 4, 4, 1, 1, 0)),
            (Kind::Schatten, (8, 3, 3, 1, 1, 0)),
        ];
        for (kind, (hp, atk, moves, min_range, max_range, heal)) in table {
            assert_eq!(
                kind.stats(),
                Stats {
                    hp,
                    atk,
                    moves,
                    min_range,
                    max_range,
                    heal
                },
                "{kind:?}"
            );
        }
        let mut w = ParlamentWorld::new();
        w.units = vec![
            unit(Kind::Heiler, (3, 3)),
            unit(Kind::Sturm, (3, 4)),
            unit(Kind::Schatten, (4, 4)),
        ];
        w.resolve(1, 2);
        assert_eq!(w.units[2].hp, 3);
        w.units[1].hp = 8;
        w.resolve(0, 1);
        assert_eq!(w.units[1].hp, 10, "nicht über die vollen LP");
    }

    #[test]
    fn ac04_reach_respects_moves_walls_foes_and_occupied_fields() {
        let mut w = ParlamentWorld::new();
        w.solid.iter_mut().for_each(|s| *s = false);
        w.units = vec![
            unit(Kind::Sturm, (5, 4)),
            unit(Kind::Spaeher, (6, 4)),
            unit(Kind::Schatten, (5, 3)),
        ];
        let reach = w.reachable(0);
        assert!(reach.contains(&(5, 4)), "stehen bleiben geht");
        assert!(!reach.contains(&(6, 4)), "nicht auf Verbündete");
        assert!(reach.contains(&(7, 4)), "durch Verbündete hindurch");
        assert!(
            !reach.contains(&(5, 3)) && !reach.contains(&(5, 2)),
            "nicht durch Gegner"
        );
        assert!(
            reach.contains(&(8, 4)) && !reach.contains(&(9, 4)),
            "drei Schritte"
        );
        w.solid[(4 * w.width + 4) as usize] = true;
        assert!(!w.reachable(0).contains(&(4, 4)));
    }

    #[test]
    fn ac05_select_move_target_wait_and_take_back() {
        let (mut w, mut p) = battle(Faction::Raben);
        let start = w.units[0].cell;
        w.step(act(), &mut p); // Cursor steht auf der ersten Krähe
        assert_eq!(w.mode, Mode::Move(0));
        w.step(idle(), &mut p);
        w.step(ParlamentInput { dx: 1, ..idle() }, &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.units[0].cell, (start.0 + 1, start.1));
        assert!(matches!(w.mode, Mode::Act { unit: 0, .. }));
        w.step(
            ParlamentInput {
                back: true,
                ..idle()
            },
            &mut p,
        );
        assert_eq!((w.units[0].cell, w.mode), (start, Mode::Move(0)));
        // Warten: Aktion auf der Einheit selbst.
        w.step(ParlamentInput { dx: -1, ..idle() }, &mut p);
        w.step(act(), &mut p);
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert!(w.units[0].acted && w.mode == Mode::Browse);
        // Wer gehandelt hat, ist nicht mehr wählbar.
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.mode, Mode::Browse);
    }

    /// Eine Schlacht auf freiem Feld mit diesen Einheiten, eigener Zug.
    fn skirmish(units: Vec<Unit>) -> (ParlamentWorld, PlayerData) {
        let mut w = ParlamentWorld::new();
        w.solid.iter_mut().for_each(|s| *s = false);
        w.cursor = units[0].cell;
        w.units = units;
        w.stage = Stage::Battle;
        w.player_turn = true;
        w.mode = Mode::Browse;
        w.action_armed = true;
        (w, PlayerData::default())
    }

    #[test]
    fn ac05_the_healer_heals_a_wounded_ally_by_keys() {
        let mut hurt = unit(Kind::Sturm, (6, 4));
        hurt.hp = 3;
        let (mut w, mut p) = skirmish(vec![
            unit(Kind::Heiler, (4, 4)),
            hurt,
            unit(Kind::Schatten, (11, 7)),
        ]);
        w.step(act(), &mut p);
        assert_eq!(w.mode, Mode::Move(0));
        w.step(ParlamentInput { dx: 1, ..idle() }, &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.units[0].cell, (5, 4));
        assert_eq!(w.targets(0), vec![1], "die verwundete Verbündete ist Ziel");
        w.step(ParlamentInput { dx: 1, ..idle() }, &mut p);
        w.step(act(), &mut p);
        assert_eq!(w.units[1].hp, 7, "3 + 4 LP");
        assert!(w.units[0].acted && w.mode == Mode::Browse);
        assert!(w.player_turn, "die Stürmerin hat noch nicht gehandelt");
    }

    #[test]
    fn ac06_the_enemy_turn_starts_by_itself_and_a_shadow_strikes_after_closing_in() {
        let mut done = unit(Kind::Spaeher, (2, 0));
        done.acted = true;
        let (mut w, mut p) = skirmish(vec![
            unit(Kind::Sturm, (2, 4)),
            done,
            unit(Kind::Schatten, (6, 4)),
        ]);
        // Die letzte eigene Einheit wartet: kein Enter nötig.
        w.step(act(), &mut p);
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        w.step(idle(), &mut p);
        w.step(act(), &mut p);
        assert!(!w.player_turn, "der Zug der Schatten beginnt von selbst");
        let mut ticks = 0;
        while !w.player_turn {
            w.step(idle(), &mut p);
            ticks += 1;
            assert!(ticks < 600, "der Zug der Schatten endet");
        }
        assert_eq!(w.units[2].cell, (3, 4), "zur nächsten Einheit gezogen");
        assert_eq!(w.units[0].hp, 10 - 3, "und danach angegriffen");
        assert_eq!(w.units[1].hp, 6, "die fernere Einheit bleibt heil");
    }

    #[test]
    fn ac06_shadows_hit_the_weakest_in_reach_or_close_in() {
        let mut w = ParlamentWorld::new();
        w.solid.iter_mut().for_each(|s| *s = false);
        w.units = vec![
            unit(Kind::Sturm, (4, 4)),
            unit(Kind::Spaeher, (5, 5)),
            unit(Kind::Schatten, (5, 4)),
            unit(Kind::Schatten, (11, 0)),
        ];
        w.stage = Stage::Battle;
        w.enemy_act(2);
        assert_eq!(w.units[1].hp, 6 - 3, "der schwächere Späher");
        w.enemy_act(3);
        let far = &w.units[3];
        assert_eq!(manhattan(far.cell, (11, 0)), 3, "drei Schritte heran");
        assert!(far.acted);
    }

    #[test]
    fn ac07_ac08_a_won_battle_completes_with_stars_by_losses() {
        let mut p = PlayerData::default();
        for (losses, stars) in [(0, 3), (2, 2), (3, 1)] {
            let (mut w, _) = battle(Faction::Raben);
            w.losses = losses;
            w.units.retain(|u| !u.kind.enemy());
            w.step(idle(), &mut p);
            assert_eq!(w.stage, Stage::Won(0));
            let mut result = WorldAction::Continue;
            for _ in 0..END_TICKS {
                result = w.step(idle(), &mut p);
            }
            assert_eq!(result, WorldAction::Complete { stars });
        }
        // Eine Einheit auf 0 LP verschwindet.
        let mut w = ParlamentWorld::new();
        w.units = vec![unit(Kind::Sturm, (1, 1)), unit(Kind::Schatten, (2, 1))];
        w.units[1].hp = 5;
        w.resolve(0, 1);
        assert_eq!(w.units.len(), 1);
    }

    #[test]
    fn ac09_a_lost_battle_starts_over_with_the_same_faction() {
        let (mut w, mut p) = battle(Faction::Elstern);
        w.units.retain(|u| u.kind.enemy());
        w.step(idle(), &mut p);
        assert_eq!((w.stage, w.losses), (Stage::Lost(0), 1));
        for _ in 0..END_TICKS {
            w.step(idle(), &mut p);
        }
        assert_eq!(w.stage, Stage::Battle);
        assert_eq!(kinds(&w, false)[0], Kind::Bomber);
        assert_eq!(w.units.len(), 8);
    }

    #[test]
    fn ac10_the_seal_comes_once_and_sevra_allies_when_she_stands() {
        let finish = |w: &mut ParlamentWorld, p: &mut PlayerData| {
            w.units.retain(|u| !u.kind.enemy());
            for _ in 0..=END_TICKS {
                w.step(idle(), p);
            }
        };
        let (mut w, mut p) = battle(Faction::Dohlen);
        w.units.retain(|u| u.kind != Kind::Sevra);
        finish(&mut w, &mut p);
        assert!(p.inventory.has("voting_seal"));
        assert!(!p.has_flag("sevra_allied"));
        p.record_world_completion("parlament", 3);
        p.inventory.remove("voting_seal", 1);
        let (mut w, _) = battle(Faction::Dohlen);
        finish(&mut w, &mut p);
        assert!(!p.inventory.has("voting_seal"), "kein zweites Siegel");
        assert!(p.has_flag("sevra_allied"));
    }

    // --- AC-11: Referenzspieler -------------------------------------------

    fn cursor_to(from: (i32, i32), to: (i32, i32)) -> Vec<ParlamentInput> {
        let mut out = Vec::new();
        let (mut c, mut r) = from;
        while (c, r) != to {
            let dx = (to.0 - c).signum();
            let dy = if dx == 0 { (to.1 - r).signum() } else { 0 };
            c += dx;
            r += dy;
            out.push(ParlamentInput { dx, dy, ..idle() });
        }
        out
    }

    /// Die Tasten für die Handlung der ersten Krähe, die noch nicht dran war.
    fn plan_inputs(w: &ParlamentWorld) -> Vec<ParlamentInput> {
        let Some(i) = w.units.iter().position(|u| !u.kind.enemy() && !u.acted) else {
            return vec![ParlamentInput {
                end_turn: true,
                ..idle()
            }];
        };
        let u = &w.units[i];
        let st = u.kind.stats();
        let foe_in_range = |cell: (i32, i32)| {
            w.units
                .iter()
                .filter(|o| o.kind.enemy())
                .filter(|o| (st.min_range..=st.max_range).contains(&manhattan(cell, o.cell)))
                .min_by_key(|o| o.hp)
                .map(|o| o.cell)
        };
        let wounded = w
            .units
            .iter()
            .filter(|o| !o.kind.enemy() && o.cell != u.cell && o.hp < o.kind.stats().hp)
            .filter(|o| manhattan(u.cell, o.cell) == 1)
            .map(|o| o.cell)
            .next();
        let heal_target = wounded.filter(|_| st.heal > 0);
        let (dest, target) = if let Some(ally) = heal_target {
            (u.cell, ally)
        } else if let Some(t) = foe_in_range(u.cell) {
            (u.cell, t)
        } else {
            let dest = w.plan_move(i).map_or(u.cell, |(c, _)| c);
            (dest, foe_in_range(dest).unwrap_or(dest))
        };
        let mut out = cursor_to(w.cursor, u.cell);
        out.extend([act(), idle()]);
        out.extend(cursor_to(u.cell, dest));
        out.extend([act(), idle()]);
        out.extend(cursor_to(dest, target));
        out.extend([act(), idle()]);
        out
    }

    fn play(faction: Faction, reference: bool) -> (WorldAction, ParlamentWorld, PlayerData) {
        let (mut w, mut p) = battle(faction);
        for _ in 0..200 {
            let inputs = if w.player_turn && w.stage == Stage::Battle {
                if reference {
                    plan_inputs(&w)
                } else {
                    vec![ParlamentInput {
                        end_turn: true,
                        ..idle()
                    }]
                }
            } else {
                vec![idle(); 30]
            };
            for input in inputs {
                let r = w.step(input, &mut p);
                if r != WorldAction::Continue {
                    return (r, w, p);
                }
                if w.losses > 0 {
                    return (WorldAction::Continue, w, p);
                }
            }
        }
        (WorldAction::Continue, w, p)
    }

    #[test]
    fn ac11_every_faction_can_win_without_a_loss() {
        for faction in Faction::ALL {
            let (result, w, p) = play(faction, true);
            assert_eq!(
                result,
                WorldAction::Complete { stars: 3 },
                "{faction:?}: Stufe {:?}, Verluste {}, Einheiten {:?}",
                w.stage,
                w.losses,
                w.units
            );
            assert!(p.inventory.has("voting_seal"));
        }
    }

    #[test]
    fn ac11_only_ending_turns_loses() {
        let (result, w, _) = play(Faction::Raben, false);
        assert_eq!(result, WorldAction::Continue);
        assert_eq!(w.losses, 1);
    }

    // --- AC-13: Level-Datei -----------------------------------------------

    fn changed(from: &str, to: &str) -> Result<LoadedLevel, String> {
        assert!(LEVEL_SOURCE.contains(from), "{from} nicht in der Datei");
        load_level_from_str(&LEVEL_SOURCE.replacen(from, to, 1))
    }

    #[test]
    fn ac13_the_level_file_is_valid_and_bad_ones_are_rejected() {
        let l = load_level_from_str(LEVEL_SOURCE).unwrap();
        assert_eq!((l.width, l.height, l.tile_size), (12, 8, 32));
        amigo_engine::amigo_core::level::level_from_str(LEVEL_SOURCE).expect("Editor liest sie");
        let reason =
            |l: Result<LoadedLevel, String>| match l.and_then(|l| ParlamentWorld::from_level(&l)) {
                Ok(_) => panic!("Level hätte abgelehnt werden müssen"),
                Err(e) => e,
            };
        assert!(reason(changed("\"kraehe\"", "\"taube\"")).contains("kraehe"));
        assert!(reason(changed("\"sevra\"", "\"niemand\"")).contains("sevra"));
        let no_shadows = LEVEL_SOURCE.replace("\"schatten\"", "\"nebel\"");
        assert!(reason(load_level_from_str(&no_shadows)).contains("schatten"));
        assert!(reason(changed("tile_size: 32", "tile_size: 16")).contains("Feldgröße"));
        assert!(reason(changed("solid: true", "solid: false")).contains("feste Ebene"));
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "kein-ordner");
        ParlamentWorld::new().init(&mut ctx);
        assert_eq!(ctx.editor_hints().level.as_deref(), Some(LEVEL_NAME));
        assert_eq!(
            ctx.editor_hints().entity_types,
            ["kraehe", "sevra", "schatten"]
        );
    }

    // --- AC-14: Zeichnen ----------------------------------------------------

    const TEX0: u32 = 950;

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
            let frames = (0..3u32)
                .map(|i| SpriteFrame {
                    x: i * 32,
                    y: 0,
                    w: 32,
                    h: 32,
                    uv: Rect::new(i as f32 / 3.0, 0.0, 1.0 / 3.0, 1.0),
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

    fn draw_list(w: &ParlamentWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    #[test]
    fn ac14_grid_units_marks_and_cursor_are_drawn() {
        let ctx = ctx_with_sprites();
        let (mut w, mut p) = battle(Faction::Dohlen);
        let list = draw_list(&w, &ctx);
        assert_eq!(
            list.iter().filter(|s| s.texture_id == tex(TILESET)).count(),
            96
        );
        assert_eq!(
            list.iter()
                .filter(|s| s.texture_id == tex("parlament/schatten"))
                .count(),
            4
        );
        assert_eq!(
            list.iter()
                .filter(|s| s.texture_id == tex("parlament/heiler"))
                .count(),
            1
        );
        let blue = |l: &[SpriteInstance]| {
            l.iter()
                .filter(|s| s.texture_id == TextureId(0) && s.tint.b > 0.9 && s.tint.a < 0.5)
                .count()
        };
        assert_eq!(blue(&list), 0);
        w.step(act(), &mut p);
        let moving = draw_list(&w, &ctx);
        assert_eq!(blue(&moving), w.reachable(0).len());
        // Wer gehandelt hat, ist gedämpft.
        w.units[1].acted = true;
        let dim = draw_list(&w, &ctx);
        let heiler = dim
            .iter()
            .find(|s| s.texture_id == tex("parlament/heiler"))
            .unwrap();
        assert!(heiler.tint.r < 0.6);
        // Ziele rot, LP-Balken je Einheit, Cursor als Rahmen.
        let mut foe = unit(Kind::Schatten, (6, 4));
        foe.hp = 4;
        let (mut t, _) = skirmish(vec![unit(Kind::Sturm, (5, 4)), foe]);
        t.mode = Mode::Act {
            unit: 0,
            from: (5, 4),
        };
        let marks = draw_list(&t, &ctx);
        let plain = |l: &[SpriteInstance]| -> Vec<SpriteInstance> {
            l.iter()
                .filter(|s| s.texture_id == TextureId(0))
                .cloned()
                .collect()
        };
        let rects = plain(&marks);
        let (fx, fy) = ParlamentWorld::cell_px((6, 4));
        let red: Vec<_> = rects
            .iter()
            .filter(|s| s.tint.r > 0.9 && s.tint.g < 0.3 && s.tint.a < 0.5)
            .collect();
        assert_eq!(red.len(), 1, "ein rotes Ziel");
        assert!((red[0].x - fx - 1.0).abs() < 0.5 && (red[0].y - fy - 1.0).abs() < 0.5);
        let bars: Vec<_> = rects
            .iter()
            .filter(|s| (s.height - 2.0).abs() < 0.01 && s.width <= 24.0)
            .collect();
        assert_eq!(
            bars.iter()
                .filter(|s| (s.width - 24.0).abs() < 0.01)
                .count(),
            3,
            "zwei Hintergründe und ein voller Balken"
        );
        assert!(
            bars.iter().any(|s| (s.width - 12.0).abs() < 0.01),
            "halbe LP, halber Balken"
        );
        let frame = rects
            .iter()
            .filter(|s| {
                (s.width - TILE).abs() < 0.01 && (s.height - 2.0).abs() < 0.01
                    || (s.width - 2.0).abs() < 0.01 && (s.height - TILE).abs() < 0.01
            })
            .count();
        assert_eq!(frame, 4, "der Cursor als Rahmen aus vier Kanten");
        t.player_turn = false;
        let enemy_turn = plain(&draw_list(&t, &ctx));
        assert!(
            enemy_turn.len() < rects.len(),
            "im Zug der Schatten kein Cursor und keine Ziele"
        );

        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        assert!(draw_list(&w, &bare)
            .iter()
            .all(|s| s.texture_id == TextureId(0)));
        // Die Wahl zeichnet drei Felder.
        let choose = draw_list(&ParlamentWorld::new(), &ctx);
        assert!(choose.len() > 3);
        assert!(w.companion_pos(&p).is_some());
    }
}
