// Welt 3: Rostgarten – Der letzte lebende Garten (Tower Defense)
//
// Kern-Mechanik: Klassisches TD. Maschinen-Creeps laufen einen festen Pfad zum
// lebenden Garten (dem Kern). Amigo platziert Türme auf Bau-Feldern und
// verteidigt den Kern über mehrere Wellen.
//
// Arm-Mechanik (Thread-Grip): Zwei benachbarte Türme lassen sich per Faden
// VERBINDEN – verbundene Türme erhalten einen Synergie-Schadensbonus.
//
// Story: Hier trifft Amigo zum ersten Mal auf Bessi (setzt `bessi_found`).
// Belohnung: Lebend-Samen (schaltet das Kabinett frei).

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{Genre, World, WorldAction};

const CELL: f32 = 16.0;
const GW: usize = 27;
const GH: usize = 12;
const OX: f32 = 24.0;
const OY: f32 = 40.0;

const TOWER_COST: u32 = 20;
const TOWER_RANGE: f32 = 50.0;
const TOWER_COOLDOWN: f32 = 0.7;
const TOWER_DAMAGE: f32 = 9.0;
const LINK_DAMAGE_MULT: f32 = 1.5;
const KILL_REWARD: u32 = 6;
const START_ENERGY: u32 = 70;
const CORE_HP_START: i32 = 10;

#[derive(Clone)]
struct Tower {
    col: usize,
    row: usize,
    cooldown: f32,
    /// Indizes verbundener Türme.
    links: Vec<usize>,
    beam: Option<(f32, f32)>,
    beam_timer: f32,
}

#[derive(Clone)]
struct Enemy {
    x: f32,
    y: f32,
    hp: f32,
    max_hp: f32,
    speed: f32,
    wp: usize,
    alive: bool,
}

#[derive(Clone)]
struct Wave {
    count: u32,
    hp: f32,
    speed: f32,
    interval: f32,
    reward: u32,
}

#[derive(Debug, PartialEq)]
enum Phase {
    Intro,
    Spawning,
    Interlude(f32),
    Won,
    Lost,
}

pub struct RostgartenWorld {
    /// true = Bau-Feld, false = Pfad/Kern (nicht bebaubar).
    buildable: Vec<bool>,
    path: Vec<(f32, f32)>,
    core_cell: (usize, usize),

    towers: Vec<Tower>,
    enemies: Vec<Enemy>,
    waves: Vec<Wave>,

    cursor: (usize, usize),
    link_from: Option<usize>,

    energy: u32,
    core_hp: i32,

    phase: Phase,
    wave_index: usize,
    spawned: u32,
    spawn_timer: f32,
    intro_timer: f32,
    completed: bool,
}

impl Default for RostgartenWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RostgartenWorld {
    pub fn new() -> Self {
        let path_cells = build_path();
        let core_cell = *path_cells.last().unwrap();

        let mut buildable = vec![true; GW * GH];
        for (c, r) in &path_cells {
            buildable[r * GW + c] = false;
        }

        // Pixel-Wegpunkte (Zellzentren).
        let path: Vec<(f32, f32)> = path_cells
            .iter()
            .map(|(c, r)| {
                (
                    OX + *c as f32 * CELL + CELL / 2.0,
                    OY + *r as f32 * CELL + CELL / 2.0,
                )
            })
            .collect();

        let waves = vec![
            Wave {
                count: 8,
                hp: 20.0,
                speed: 26.0,
                interval: 0.9,
                reward: KILL_REWARD,
            },
            Wave {
                count: 10,
                hp: 34.0,
                speed: 30.0,
                interval: 0.8,
                reward: KILL_REWARD,
            },
            Wave {
                count: 12,
                hp: 48.0,
                speed: 34.0,
                interval: 0.7,
                reward: KILL_REWARD + 2,
            },
        ];

        Self {
            buildable,
            path,
            core_cell,
            towers: Vec::new(),
            enemies: Vec::new(),
            waves,
            cursor: (5, 5),
            link_from: None,
            energy: START_ENERGY,
            core_hp: CORE_HP_START,
            phase: Phase::Intro,
            wave_index: 0,
            spawned: 0,
            spawn_timer: 0.0,
            intro_timer: 0.0,
            completed: false,
        }
    }

    fn cell_center(col: usize, row: usize) -> (f32, f32) {
        (
            OX + col as f32 * CELL + CELL / 2.0,
            OY + row as f32 * CELL + CELL / 2.0,
        )
    }

    fn tower_at(&self, col: usize, row: usize) -> Option<usize> {
        self.towers
            .iter()
            .position(|t| t.col == col && t.row == row)
    }

    /// Neustart nach Game Over. Das Bessi-Intro läuft nur beim allerersten
    /// Besuch – ist `bessi_found` schon gesetzt, geht es direkt in die erste
    /// Welle (sonst wiederholt sich der Erstkontakt-Text bei jedem Retry).
    fn reset(&mut self, skip_intro: bool) {
        *self = RostgartenWorld::new();
        if skip_intro {
            self.phase = Phase::Spawning;
        }
    }

    /// Schließt die Welt ab, sobald die letzte Welle überstanden ist. Läuft
    /// als Erstes im Update – vor dem ESC-Check –, damit kein Tastendruck im
    /// Frame zwischen `Phase::Won` und `Complete` die Belohnung verschluckt.
    fn try_finish(&mut self, player: &mut PlayerData) -> Option<WorldAction> {
        if self.phase != Phase::Won || self.completed {
            return None;
        }
        self.completed = true;
        // Belohnung nur beim Erstabschluss (kein Item-Farming).
        if !player.inventory.has("living_seed") {
            player.inventory.add("living_seed", 1);
        }
        let stars = if self.core_hp >= CORE_HP_START {
            3
        } else if self.core_hp >= CORE_HP_START / 2 {
            2
        } else {
            1
        };
        Some(WorldAction::Complete { stars })
    }

    fn spawn_enemy(&mut self) {
        let wave = &self.waves[self.wave_index];
        let (sx, sy) = self.path[0];
        self.enemies.push(Enemy {
            x: sx,
            y: sy,
            hp: wave.hp,
            max_hp: wave.hp,
            speed: wave.speed,
            wp: 1,
            alive: true,
        });
    }
}

impl World for RostgartenWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        // Feste Tick-Dauer statt ctx.time.dt (siehe crate::TICK_DT).
        let dt = crate::TICK_DT;
        player.worlds_visited.insert("rostgarten".into());

        if let Some(action) = self.try_finish(player) {
            return action;
        }

        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }

        // --- Bessi-Erstkontakt ---
        // Flag erst setzen, wenn die Intro-Einblendung bestätigt/vorbei ist,
        // damit Bessi nicht schon im ersten Frame neben Amigo schwebt.
        if !matches!(self.phase, Phase::Intro) && !player.has_flag("bessi_found") {
            player.set_flag("bessi_found");
        }

        match self.phase {
            Phase::Intro => {
                self.intro_timer += dt;
                if self.intro_timer > 2.5
                    || ctx.input.pressed(KeyCode::Enter)
                    || ctx.input.pressed(KeyCode::Space)
                {
                    self.phase = Phase::Spawning;
                }
                return WorldAction::Continue;
            }
            Phase::Won => {
                // Abschluss ist bereits über try_finish gelaufen.
                return WorldAction::Continue;
            }
            Phase::Lost => {
                if ctx.input.pressed(KeyCode::KeyR) {
                    self.reset(player.has_flag("bessi_found"));
                }
                return WorldAction::Continue;
            }
            _ => {}
        }

        // --- Bau-Cursor ---
        if ctx.input.pressed(KeyCode::ArrowLeft) && self.cursor.0 > 0 {
            self.cursor.0 -= 1;
        }
        if ctx.input.pressed(KeyCode::ArrowRight) && self.cursor.0 < GW - 1 {
            self.cursor.0 += 1;
        }
        if ctx.input.pressed(KeyCode::ArrowUp) && self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        }
        if ctx.input.pressed(KeyCode::ArrowDown) && self.cursor.1 < GH - 1 {
            self.cursor.1 += 1;
        }

        // --- Turm bauen ---
        if ctx.input.pressed(KeyCode::Space) {
            let (c, r) = self.cursor;
            let idx = r * GW + c;
            if self.buildable[idx] && self.tower_at(c, r).is_none() && self.energy >= TOWER_COST {
                self.energy -= TOWER_COST;
                self.towers.push(Tower {
                    col: c,
                    row: r,
                    cooldown: 0.0,
                    links: Vec::new(),
                    beam: None,
                    beam_timer: 0.0,
                });
            }
        }

        // --- Arm: Türme verbinden (Thread-Grip) ---
        if ctx.input.pressed(KeyCode::KeyL) {
            let (c, r) = self.cursor;
            if let Some(t) = self.tower_at(c, r) {
                match self.link_from {
                    None => self.link_from = Some(t),
                    Some(s) if s != t => {
                        // Nur benachbarte Türme (Chebyshev-Distanz 1) verbinden.
                        let a = &self.towers[s];
                        let dc = (a.col as i32 - c as i32).abs();
                        let dr = (a.row as i32 - r as i32).abs();
                        if dc <= 1 && dr <= 1 && !self.towers[s].links.contains(&t) {
                            self.towers[s].links.push(t);
                            self.towers[t].links.push(s);
                        }
                        self.link_from = None;
                    }
                    _ => self.link_from = None,
                }
            } else {
                self.link_from = None;
            }
        }

        // --- Wellen-Spawning ---
        if self.phase == Phase::Spawning {
            let wave = &self.waves[self.wave_index];
            if self.spawned < wave.count {
                self.spawn_timer -= dt;
                if self.spawn_timer <= 0.0 {
                    self.spawn_timer = wave.interval;
                    self.spawned += 1;
                    self.spawn_enemy();
                }
            } else if self.enemies.iter().all(|e| !e.alive) {
                // Welle geschafft.
                if self.wave_index + 1 < self.waves.len() {
                    self.phase = Phase::Interlude(2.0);
                } else {
                    self.phase = Phase::Won;
                }
            }
        } else if let Phase::Interlude(ref mut t) = self.phase {
            *t -= dt;
            if *t <= 0.0 {
                self.wave_index += 1;
                self.spawned = 0;
                self.spawn_timer = 0.0;
                self.phase = Phase::Spawning;
            }
        }

        // --- Creeps bewegen ---
        let mut leaked = 0i32;
        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            if e.wp >= self.path.len() {
                e.alive = false;
                leaked += 1;
                continue;
            }
            let (tx, ty) = self.path[e.wp];
            let dx = tx - e.x;
            let dy = ty - e.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let step = e.speed * dt;
            if dist <= step {
                e.x = tx;
                e.y = ty;
                e.wp += 1;
            } else {
                e.x += dx / dist * step;
                e.y += dy / dist * step;
            }
        }
        if leaked > 0 {
            self.core_hp -= leaked;
            if self.core_hp <= 0 {
                self.core_hp = 0;
                self.phase = Phase::Lost;
            }
        }

        // --- Türme feuern ---
        let tower_count = self.towers.len();
        for i in 0..tower_count {
            self.towers[i].cooldown -= dt;
            if self.towers[i].beam_timer > 0.0 {
                self.towers[i].beam_timer -= dt;
                if self.towers[i].beam_timer <= 0.0 {
                    self.towers[i].beam = None;
                }
            }
            if self.towers[i].cooldown > 0.0 {
                continue;
            }
            let (cx, cy) = Self::cell_center(self.towers[i].col, self.towers[i].row);
            // Nächsten lebenden Creep in Reichweite finden.
            let mut target: Option<usize> = None;
            let mut best_d = TOWER_RANGE;
            for (ei, e) in self.enemies.iter().enumerate() {
                if !e.alive {
                    continue;
                }
                let d = ((e.x - cx).powi(2) + (e.y - cy).powi(2)).sqrt();
                if d <= best_d {
                    best_d = d;
                    target = Some(ei);
                }
            }
            if let Some(ei) = target {
                let dmg = if self.towers[i].links.is_empty() {
                    TOWER_DAMAGE
                } else {
                    TOWER_DAMAGE * LINK_DAMAGE_MULT
                };
                let e = &mut self.enemies[ei];
                e.hp -= dmg;
                self.towers[i].beam = Some((e.x, e.y));
                self.towers[i].beam_timer = 0.08;
                self.towers[i].cooldown = TOWER_COOLDOWN;
                if e.hp <= 0.0 && e.alive {
                    e.alive = false;
                    self.energy += self.waves[self.wave_index].reward;
                }
            }
        }

        // Tote Creeps periodisch entfernen.
        self.enemies.retain(|e| e.alive);

        WorldAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        // Hintergrund: warmes Kupfer über kaltem Stahl.
        ctx.draw_rect(
            Rect::new(0.0, 0.0, 480.0, 270.0),
            Color::new(0.10, 0.08, 0.07, 1.0),
        );

        // Gitter
        for r in 0..GH {
            for c in 0..GW {
                let x = OX + c as f32 * CELL;
                let y = OY + r as f32 * CELL;
                let build = self.buildable[r * GW + c];
                let col = if build {
                    Color::new(0.16, 0.14, 0.12, 1.0)
                } else {
                    Color::new(0.20, 0.16, 0.10, 1.0) // Pfad
                };
                ctx.draw_rect(Rect::new(x, y, CELL - 1.0, CELL - 1.0), col);
            }
        }

        // Kern (lebender Garten)
        let (ccx, ccy) = Self::cell_center(self.core_cell.0, self.core_cell.1);
        let pulse = 0.6 + 0.4 * (player.playtime as f32 * 3.0).sin();
        ctx.draw_rect(
            Rect::new(ccx - 7.0, ccy - 7.0, 14.0, 14.0),
            Color::new(0.3, 0.8, 0.4, pulse),
        );

        // Link-Fäden zwischen Türmen
        for (i, t) in self.towers.iter().enumerate() {
            let (ax, ay) = Self::cell_center(t.col, t.row);
            for &j in &t.links {
                if j <= i {
                    continue;
                }
                let (bx, by) = Self::cell_center(self.towers[j].col, self.towers[j].row);
                let steps = ((bx - ax).abs().max((by - ay).abs())).max(1.0) as i32;
                for s in 0..=steps {
                    let f = s as f32 / steps as f32;
                    ctx.draw_rect(
                        Rect::new(ax + (bx - ax) * f - 0.5, ay + (by - ay) * f - 0.5, 1.0, 1.0),
                        Color::new(0.9, 0.6, 0.25, 0.7),
                    );
                }
            }
        }

        // Türme
        for t in &self.towers {
            let (cx, cy) = Self::cell_center(t.col, t.row);
            let body = if t.links.is_empty() {
                Color::new(0.55, 0.55, 0.62, 1.0)
            } else {
                Color::new(0.85, 0.6, 0.3, 1.0) // verbunden = Kupferglühen
            };
            ctx.draw_rect(Rect::new(cx - 5.0, cy - 5.0, 10.0, 10.0), body);
            ctx.draw_rect(
                Rect::new(cx - 2.0, cy - 2.0, 4.0, 4.0),
                Color::new(0.2, 0.2, 0.25, 1.0),
            );
            // Feuer-Strahl
            if let Some((bx, by)) = t.beam {
                let steps = ((bx - cx).abs().max((by - cy).abs())).max(1.0) as i32;
                for s in 0..=steps {
                    let f = s as f32 / steps as f32;
                    ctx.draw_rect(
                        Rect::new(cx + (bx - cx) * f - 0.5, cy + (by - cy) * f - 0.5, 1.0, 1.0),
                        Color::new(1.0, 0.9, 0.5, 0.9),
                    );
                }
            }
        }

        // Creeps
        for e in &self.enemies {
            if !e.alive {
                continue;
            }
            ctx.draw_rect(
                Rect::new(e.x - 4.0, e.y - 4.0, 8.0, 8.0),
                Color::new(0.7, 0.3, 0.25, 1.0),
            );
            // HP-Balken
            let frac = (e.hp / e.max_hp).clamp(0.0, 1.0);
            ctx.draw_rect(
                Rect::new(e.x - 5.0, e.y - 8.0, 10.0, 1.5),
                Color::new(0.2, 0.05, 0.05, 0.9),
            );
            ctx.draw_rect(
                Rect::new(e.x - 5.0, e.y - 8.0, 10.0 * frac, 1.5),
                Color::new(0.4, 0.9, 0.3, 0.9),
            );
        }

        // Bau-Cursor
        let (cc, cr) = self.cursor;
        let cx = OX + cc as f32 * CELL;
        let cy = OY + cr as f32 * CELL;
        let valid = self.buildable[cr * GW + cc] && self.tower_at(cc, cr).is_none();
        let cur_col = if self.link_from.is_some() {
            Color::new(0.9, 0.6, 0.25, 0.9)
        } else if valid {
            Color::new(0.5, 0.9, 0.5, 0.9)
        } else {
            Color::new(0.9, 0.4, 0.4, 0.9)
        };
        ctx.draw_rect(Rect::new(cx, cy, CELL - 1.0, 1.0), cur_col);
        ctx.draw_rect(Rect::new(cx, cy + CELL - 2.0, CELL - 1.0, 1.0), cur_col);
        ctx.draw_rect(Rect::new(cx, cy, 1.0, CELL - 1.0), cur_col);
        ctx.draw_rect(Rect::new(cx + CELL - 2.0, cy, 1.0, CELL - 1.0), cur_col);

        // Amigo am Kern (er verteidigt den Garten)
        ctx.draw_rect(
            Rect::new(ccx + 9.0, ccy - 5.0, 8.0, 10.0),
            Color::new(0.9, 0.85, 0.7, 1.0),
        );

        // HUD
        draw_hud(ctx, player, "Rostgarten", &Genre::TowerDefense, locale);
        ctx.draw_text(
            &locale.get_fmt("rostgarten_energy", &[("count", &self.energy.to_string())]),
            100.0,
            18.0,
            Color::new(0.9, 0.8, 0.4, 1.0),
        );
        ctx.draw_text(
            &locale.get_fmt("rostgarten_core", &[("count", &self.core_hp.to_string())]),
            180.0,
            18.0,
            Color::new(0.4, 0.9, 0.4, 1.0),
        );
        let wave_label = match self.phase {
            Phase::Won => locale.get("rostgarten_won"),
            Phase::Lost => locale.get("rostgarten_lost"),
            _ => locale.get_fmt(
                "rostgarten_wave",
                &[
                    ("current", &(self.wave_index + 1).to_string()),
                    ("total", &self.waves.len().to_string()),
                ],
            ),
        };
        ctx.draw_text(&wave_label, 250.0, 18.0, Color::new(0.8, 0.8, 0.8, 0.9));

        match self.phase {
            Phase::Intro => {
                ctx.draw_rect(
                    Rect::new(40.0, 100.0, 400.0, 70.0),
                    Color::new(0.0, 0.0, 0.0, 0.8),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_1"),
                    60.0,
                    116.0,
                    Color::new(0.9, 0.7, 1.0, 1.0),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_2"),
                    60.0,
                    132.0,
                    Color::new(0.8, 0.8, 0.85, 1.0),
                );
                ctx.draw_text(
                    &locale.get("rostgarten_intro_3"),
                    60.0,
                    152.0,
                    Color::new(0.6, 0.6, 0.7, 1.0),
                );
            }
            Phase::Lost => {
                ctx.draw_text(
                    &locale.get("rostgarten_retry"),
                    150.0,
                    250.0,
                    Color::new(0.9, 0.5, 0.5, 0.9),
                );
            }
            _ => {
                ctx.draw_text(
                    &locale.get("rostgarten_controls"),
                    6.0,
                    258.0,
                    Color::new(0.45, 0.45, 0.5, 0.7),
                );
            }
        }
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        // Während des Erstkontakt-Intros ist Bessi noch nicht "da".
        if self.phase == Phase::Intro {
            return None;
        }
        // Bessi schwebt neben Amigo am Kern.
        let (ccx, ccy) = Self::cell_center(self.core_cell.0, self.core_cell.1);
        Some((ccx + 20.0, ccy - 8.0))
    }
}

/// Baut den S-förmigen Creep-Pfad als Liste von Gitterzellen (col, row).
/// Letzte Zelle ist der Kern.
fn build_path() -> Vec<(usize, usize)> {
    let mut p = Vec::new();
    let push = |c: usize, r: usize, p: &mut Vec<(usize, usize)>| {
        if p.last() != Some(&(c, r)) {
            p.push((c, r));
        }
    };

    // Reihe 2: links -> rechts
    for c in 0..=23 {
        push(c, 2, &mut p);
    }
    // Spalte 23: runter
    for r in 2..=6 {
        push(23, r, &mut p);
    }
    // Reihe 6: rechts -> links
    for c in (3..=23).rev() {
        push(c, 6, &mut p);
    }
    // Spalte 3: runter
    for r in 6..=9 {
        push(3, r, &mut p);
    }
    // Reihe 9: links -> rechts bis zum Kern
    for c in 3..=24 {
        push(c, 9, &mut p);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Der Abschluss darf nicht von einem Frame-Fenster abhängen: Sobald
    /// Won gesetzt ist, liefert try_finish genau einmal Complete + Belohnung.
    #[test]
    fn won_phase_completes_exactly_once_with_reward() {
        let mut w = RostgartenWorld::new();
        let mut player = PlayerData::default();
        assert!(w.try_finish(&mut player).is_none(), "vor dem Sieg nichts");

        w.phase = Phase::Won;
        match w.try_finish(&mut player) {
            Some(WorldAction::Complete { stars }) => assert!((1..=3).contains(&stars)),
            other => panic!("erwartet Complete, bekam {:?}", other),
        }
        assert!(player.inventory.has("living_seed"));
        assert!(
            w.try_finish(&mut player).is_none(),
            "nur einmal abschließen"
        );
        assert_eq!(player.inventory.count("living_seed"), 1);
    }

    /// Retry nach Game Over wiederholt den Bessi-Erstkontakt nicht, wenn
    /// Bessi schon gefunden wurde; Bessi wird im Intro nicht gezeichnet.
    #[test]
    fn reset_skips_intro_once_bessi_is_found() {
        let mut w = RostgartenWorld::new();
        let player = PlayerData::default();
        assert_eq!(w.phase, Phase::Intro);
        assert!(w.companion_pos(&player).is_none(), "im Intro keine Bessi");

        w.phase = Phase::Lost;
        w.reset(false);
        assert_eq!(w.phase, Phase::Intro, "Erstbesuch: Intro bleibt");

        w.phase = Phase::Lost;
        w.reset(true);
        assert_eq!(w.phase, Phase::Spawning, "Retry: direkt in die Welle");
        assert!(w.companion_pos(&player).is_some());
    }
}
