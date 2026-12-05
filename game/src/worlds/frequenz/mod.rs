// Welt 8: Frequenz (Rhythmus-Shmup)
//
// Kern-Mechanik: Amigo fliegt als Lichtpunkt durch eine Klang-Landschaft und
// schießt nach oben. Ein Schuss auf dem Beat ist stark und nährt die
// Resonanz, ein Schuss daneben ist schwach und kostet Resonanz. Dissonanzen
// sinken nach festem Plan herab; das Tempo wechselt mit jeder Phase, am Ende
// wartet „Static“.
//
// Alle Zeiten zählen in Ticks (60/s): deterministisch und ohne Fenster
// testbar. Kein Zufall.
//
// Cross-World: verriegelt durch das Sporenecho aus der Sporenwolke.
// Belohnung: Rhythmus-Splitter (schaltet den Knochenhain frei).
//
// Spec: docs/specs/frequenz.md

use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction};

/// Ticks pro Beat je Phase (100, 120, 150 BPM).
pub const BEAT_TICKS: [u32; 3] = [36, 30, 24];
/// BPM je Phase (nur Anzeige).
const BPM: [u32; 3] = [100, 120, 150];
/// Höchster Abstand zu einem Beat für „auf dem Beat“ (AC-03).
pub const ON_BEAT_TICKS: u32 = 4;
/// Beats ohne Dissonanzen am Anfang jeder Phase.
pub const LEAD_BEATS: u32 = 4;

pub const RESONANCE_MAX: i32 = 100;
const RESONANCE_ON_BEAT: i32 = 5;
const RESONANCE_OFF_BEAT: i32 = 5;
const RESONANCE_HIT: i32 = 25;

const STRONG_DAMAGE: i32 = 2;
const WEAK_DAMAGE: i32 = 1;

const FIELD_W: f32 = crate::DESIGN_W;
const FIELD_H: f32 = crate::DESIGN_H;
const PLAYER_SPEED: f32 = 140.0;
const PLAYER_RADIUS: f32 = 6.0;
/// Flugbereich von Amigos Mittelpunkt (AC-02).
const AREA_MIN: (f32, f32) = (PLAYER_RADIUS, 100.0);
const AREA_MAX: (f32, f32) = (FIELD_W - PLAYER_RADIUS, FIELD_H - PLAYER_RADIUS);
const START: (f32, f32) = (240.0, 230.0);

/// Schussgeschwindigkeit in Pixeln pro Tick (480 px/s).
const SHOT_STEP: f32 = 8.0;
const ENEMY_RADIUS: f32 = 9.0;

const BOSS_HP: i32 = 24;
const BOSS_Y: f32 = 40.0;
const BOSS_SPEED: f32 = 30.0;
const BOSS_MIN_X: f32 = 80.0;
const BOSS_MAX_X: f32 = 400.0;
const BOSS_RADIUS: f32 = 18.0;
const BOSS_DROP_BEATS: u32 = 2;
const DROP_HP: i32 = 2;
const DROP_SPEED: f32 = 60.0;

/// Anzeigedauer der Neustart-Meldung (2 s).
const NOTICE_TICKS: u32 = 120;

/// Sprites der Frequenz mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 6] = [
    ("frequenz/hintergrund", 640, 360),
    ("frequenz/licht", 24, 24),
    ("frequenz/dissonanz", 24, 24),
    ("frequenz/static", 48, 40),
    ("frequenz/schuss_stark", 8, 16),
    ("frequenz/schuss_schwach", 4, 10),
];

/// Bild der Dissonanz zum Phasen-Tick: zwei Bilder, Wechsel alle 6 Ticks (AC-21).
fn dissonance_frame(t: u32) -> usize {
    (t / 6 % 2) as usize
}

/// Bild des Bosses zum Phasen-Tick: drei Bilder, Wechsel alle 5 Ticks (AC-21).
fn static_frame(t: u32) -> usize {
    (t / 5 % 3) as usize
}

/// Zeichnet ein Bild des Sprites mittig auf (x, y). `false`, wenn es fehlt.
fn frame_centred(ctx: &mut DrawContext, name: &str, frame: usize, x: f32, y: f32) -> bool {
    let Some(&(_, w, h)) = SPRITES.iter().find(|s| s.0 == name) else {
        return false;
    };
    let before = ctx.sprites.len();
    let pos = RenderVec2::new(x - w as f32 / 2.0, y - h as f32 / 2.0);
    ctx.draw_frame_ex(name, frame, pos, |_| {});
    ctx.sprites.len() > before
}

/// Wellenplan einer Phase: wo und in welchem Abstand Dissonanzen erscheinen.
struct Wave {
    xs: [f32; 8],
    /// Abstand in Beats zwischen zwei Dissonanzen.
    every: u32,
    hp: i32,
    /// Sinkgeschwindigkeit in px/s.
    speed: f32,
}

const WAVES: [Wave; 2] = [
    Wave {
        xs: [120.0, 360.0, 240.0, 80.0, 400.0, 200.0, 280.0, 160.0],
        every: 2,
        hp: 2,
        speed: 30.0,
    },
    Wave {
        xs: [240.0, 100.0, 380.0, 160.0, 320.0, 60.0, 420.0, 240.0],
        every: 4,
        hp: 4,
        speed: 36.0,
    },
];

/// Index der Boss-Phase.
const BOSS_PHASE: usize = 2;

#[derive(Debug, Clone, PartialEq)]
struct Enemy {
    x: f32,
    y: f32,
    hp: i32,
    speed: f32,
    /// Stammt aus dem Wellenplan (nicht vom Boss abgeworfen): Entkommt sie,
    /// kommt sie am Ende des Plans wieder.
    planned: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Shot {
    x: f32,
    y: f32,
    damage: i32,
}

#[derive(Debug, Clone, PartialEq)]
struct Boss {
    x: f32,
    /// +1 nach rechts, −1 nach links.
    dir: f32,
    hp: i32,
}

impl Boss {
    fn new() -> Self {
        Self {
            x: 240.0,
            dir: 1.0,
            hp: BOSS_HP,
        }
    }
}

/// Eingabe eines Ticks, losgelöst von der Tastatur (testbar).
#[derive(Debug, Clone, Copy, Default)]
struct FrequenzInput {
    dx: f32,
    dy: f32,
    /// Leertaste oder K in diesem Tick neu gedrückt.
    fire: bool,
}

pub struct FrequenzWorld {
    phase: usize,
    /// Phasen-Tick.
    t: u32,
    resonance: i32,
    restarts: u32,
    enemies: Vec<Enemy>,
    shots: Vec<Shot>,
    boss: Option<Boss>,
    /// Wie viele Dissonanzen des Plans schon erschienen sind.
    spawned: usize,
    /// x-Positionen des Plans dieser Phase; entkommene hängen sich hinten an.
    queue: Vec<f32>,
    /// Wie viele Plan-Dissonanzen abgeschossen wurden.
    cleared: usize,
    /// Beat, auf dem schon ein starker Schuss fiel (AC-03: verbraucht).
    beat_used: Option<u32>,
    px: f32,
    py: f32,
    /// Rest-Anzeigedauer der Neustart-Meldung.
    notice: u32,
    /// Rest-Anzeige des letzten Schusses: (stark?, Ticks).
    shot_flash: Option<(bool, u32)>,
}

impl Default for FrequenzWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

impl FrequenzWorld {
    pub fn new() -> Self {
        Self {
            phase: 0,
            t: 0,
            resonance: RESONANCE_MAX,
            restarts: 0,
            enemies: Vec::new(),
            shots: Vec::new(),
            boss: None,
            spawned: 0,
            queue: WAVES[0].xs.to_vec(),
            cleared: 0,
            beat_used: None,
            px: START.0,
            py: START.1,
            notice: 0,
            shot_flash: None,
        }
    }

    fn beat_len(&self) -> u32 {
        BEAT_TICKS[self.phase.min(BEAT_TICKS.len() - 1)]
    }

    /// Nächstgelegener Beat zum Phasen-Tick und der Abstand dazu in Ticks.
    fn nearest_beat(&self) -> (u32, u32) {
        let len = self.beat_len();
        let beat = (self.t + len / 2) / len;
        (beat, (beat * len).abs_diff(self.t))
    }

    fn move_player(&mut self, input: FrequenzInput) {
        let len = (input.dx * input.dx + input.dy * input.dy).sqrt();
        if len > 0.0 {
            let step = PLAYER_SPEED * crate::TICK_DT / len;
            self.px = (self.px + input.dx * step).clamp(AREA_MIN.0, AREA_MAX.0);
            self.py = (self.py + input.dy * step).clamp(AREA_MIN.1, AREA_MAX.1);
        }
    }

    /// Ein Simulationsschritt ohne Tastatur. Reihenfolge laut Spec:
    /// Bewegung → Schuss → Schüsse und Treffer → Dissonanzen und Boss →
    /// Resonanz 0 → Phasenwechsel.
    fn step(&mut self, input: FrequenzInput, player: &mut PlayerData) -> WorldAction {
        let dt = crate::TICK_DT;
        self.notice = self.notice.saturating_sub(1);
        self.shot_flash = self
            .shot_flash
            .and_then(|(strong, n)| (n > 1).then_some((strong, n - 1)));

        self.move_player(input);

        // --- Schuss: auf dem Beat stark, sonst schwach (AC-03, AC-04) ---
        if input.fire {
            let (beat, off) = self.nearest_beat();
            let strong = off <= ON_BEAT_TICKS && self.beat_used != Some(beat);
            if strong {
                self.beat_used = Some(beat);
                self.resonance = (self.resonance + RESONANCE_ON_BEAT).min(RESONANCE_MAX);
            } else {
                self.resonance -= RESONANCE_OFF_BEAT;
            }
            self.shots.push(Shot {
                x: self.px,
                y: self.py,
                damage: if strong { STRONG_DAMAGE } else { WEAK_DAMAGE },
            });
            self.shot_flash = Some((strong, 8));
        }

        // --- Schüsse bewegen und Treffer (AC-05) ---
        let mut i = 0;
        while i < self.shots.len() {
            self.shots[i].y -= SHOT_STEP;
            let pos = (self.shots[i].x, self.shots[i].y);
            let damage = self.shots[i].damage;
            let mut gone = pos.1 < 0.0;
            if let Some(e) = self
                .enemies
                .iter_mut()
                .find(|e| e.hp > 0 && dist(pos, (e.x, e.y)) <= ENEMY_RADIUS)
            {
                e.hp -= damage;
                gone = true;
            } else if let Some(boss) = &mut self.boss {
                if dist(pos, (boss.x, BOSS_Y)) <= BOSS_RADIUS {
                    boss.hp -= damage;
                    gone = true;
                }
            }
            if gone {
                self.shots.swap_remove(i);
            } else {
                i += 1;
            }
        }
        // Abgeschossene Plan-Dissonanzen zählen für den Phasenwechsel.
        self.cleared += self
            .enemies
            .iter()
            .filter(|e| e.hp <= 0 && e.planned)
            .count();
        self.enemies.retain(|e| e.hp > 0);

        // --- Boss besiegt: Abschluss gewinnt im selben Tick (AC-11) ---
        if self.boss.as_ref().is_some_and(|b| b.hp <= 0) {
            if !player.worlds_completed.contains("frequenz") {
                player.inventory.add("rhythm_shard", 1);
            }
            return WorldAction::Complete {
                stars: self.stars(),
            };
        }

        // --- Dissonanzen nach Plan bzw. Boss (AC-06, AC-10) ---
        let len = self.beat_len();
        if let Some(wave) = WAVES.get(self.phase) {
            let due = (LEAD_BEATS + self.spawned as u32 * wave.every) * len;
            // `>=`: Eine entkommene Dissonanz kann sich anhängen, nachdem ihr
            // Platz im Raster schon vorbei ist.
            if self.spawned < self.queue.len() && self.t >= due {
                self.enemies.push(Enemy {
                    x: self.queue[self.spawned],
                    y: 0.0,
                    hp: wave.hp,
                    speed: wave.speed,
                    planned: true,
                });
                self.spawned += 1;
            }
        }
        if let Some(boss) = &mut self.boss {
            boss.x += boss.dir * BOSS_SPEED * dt;
            if boss.x >= BOSS_MAX_X {
                boss.x = BOSS_MAX_X;
                boss.dir = -1.0;
            } else if boss.x <= BOSS_MIN_X {
                boss.x = BOSS_MIN_X;
                boss.dir = 1.0;
            }
            let first = LEAD_BEATS * len;
            if self.t >= first && (self.t - first).is_multiple_of(BOSS_DROP_BEATS * len) {
                self.enemies.push(Enemy {
                    x: boss.x,
                    y: BOSS_Y,
                    hp: DROP_HP,
                    speed: DROP_SPEED,
                    planned: false,
                });
            }
        }

        // --- Dissonanzen sinken; Berührung und Durchbruch (AC-07) ---
        let amigo = (self.px, self.py);
        let mut hits = 0;
        let queue = &mut self.queue;
        self.enemies.retain_mut(|e| {
            e.y += e.speed * dt;
            let hit = e.y >= FIELD_H || dist(amigo, (e.x, e.y)) <= ENEMY_RADIUS + PLAYER_RADIUS;
            if hit {
                hits += 1;
                // Entkommen heißt nicht erledigt: Sie kommt wieder.
                if e.planned {
                    queue.push(e.x);
                }
            }
            !hit
        });
        self.resonance -= hits * RESONANCE_HIT;

        // --- Resonanz 0: Phase neu, höchstens einmal pro Tick (AC-08) ---
        if self.resonance <= 0 {
            self.restarts += 1;
            self.notice = NOTICE_TICKS;
            self.start_phase(self.phase);
            self.resonance = RESONANCE_MAX;
            return WorldAction::Continue;
        }

        // --- Welle geschafft: nächste Phase (AC-09) ---
        if self.phase < BOSS_PHASE && self.cleared == self.queue.len() && self.enemies.is_empty() {
            self.start_phase(self.phase + 1);
            return WorldAction::Continue;
        }

        self.t += 1;
        WorldAction::Continue
    }

    /// Setzt den Zustand auf den Anfang von `phase` (Resonanz, Schüsse und
    /// Amigos Position bleiben, wie sie sind).
    fn start_phase(&mut self, phase: usize) {
        self.phase = phase.min(BOSS_PHASE);
        self.t = 0;
        self.spawned = 0;
        self.cleared = 0;
        self.queue = WAVES
            .get(self.phase)
            .map(|w| w.xs.to_vec())
            .unwrap_or_default();
        self.beat_used = None;
        self.enemies.clear();
        self.shots.clear();
        self.boss = (self.phase == BOSS_PHASE).then(Boss::new);
    }

    /// Sterne nach Neustarts: 0 → 3, 1–2 → 2, mehr → 1.
    fn stars(&self) -> u8 {
        match self.restarts {
            0 => 3,
            1 | 2 => 2,
            _ => 1,
        }
    }
}

impl World for FrequenzWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        player.worlds_visited.insert("frequenz".into());
        if ctx.input.pressed(KeyCode::Escape) {
            return WorldAction::ExitToLoom;
        }
        let mut input = FrequenzInput::default();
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
        input.fire = ctx.input.pressed(KeyCode::Space) || ctx.input.pressed(KeyCode::KeyK);
        self.step(input, player)
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        let len = self.beat_len();
        let in_beat = self.t % len;
        // 1.0 genau auf dem Beat, fällt bis zum nächsten auf 0.
        let pulse = 1.0 - in_beat as f32 / len as f32;
        let (_, off) = self.nearest_beat();
        let on_beat = off <= ON_BEAT_TICKS;

        // --- Klang-Landschaft: der Boden ist eine Wellenform im Takt ---
        // Das Spielfeld bleibt 480×270 und sitzt mittig; der Rand darum ist
        // dunkler und durch einen Rahmen als Absicht lesbar.
        sprite_or(
            ctx,
            "frequenz/hintergrund",
            crate::VIEW_LEFT,
            crate::VIEW_TOP,
            false,
            |ctx| {
                ctx.draw_rect(crate::view_rect(), Color::new(0.01, 0.01, 0.03, 1.0));
                ctx.draw_rect(
                    Rect::new(-2.0, -2.0, FIELD_W + 4.0, FIELD_H + 4.0),
                    Color::new(0.35, 0.30, 0.55, 1.0),
                );
                ctx.draw_rect(
                    Rect::new(0.0, 0.0, FIELD_W, FIELD_H),
                    Color::new(0.03, 0.02, 0.08, 1.0),
                );
            },
        );
        // Das Feld leuchtet auf dem Beat kurz auf.
        ctx.draw_rect(
            Rect::new(0.0, 0.0, FIELD_W, FIELD_H),
            Color::new(0.2, 0.15, 0.5, 0.10 * pulse * pulse),
        );
        for i in 0..40 {
            let x = i as f32 * 12.0;
            let wave = ((i as f32 * 0.45) + self.t as f32 * 0.05).sin() * 0.5 + 0.5;
            let h = 10.0 + wave * 36.0 * (0.5 + 0.5 * pulse);
            let hue = i as f32 / 40.0;
            ctx.draw_rect(
                Rect::new(x, FIELD_H - h, 10.0, h),
                Color::new(0.3 + 0.5 * hue, 0.2, 0.7 - 0.4 * hue, 0.35),
            );
        }

        // --- Beat-Leiste unten: Marken laufen von außen zur Mitte ---
        let to_next = (len - in_beat) % len;
        let spread = to_next as f32 / len as f32 * 100.0;
        let bar = if on_beat {
            Color::new(0.5, 1.0, 0.9, 1.0)
        } else {
            Color::new(0.5, 0.5, 0.7, 0.8)
        };
        ctx.draw_rect(Rect::new(238.0, 244.0, 4.0, 10.0), Color::WHITE);
        ctx.draw_rect(Rect::new(240.0 - spread - 3.0, 246.0, 3.0, 6.0), bar);
        ctx.draw_rect(Rect::new(240.0 + spread, 246.0, 3.0, 6.0), bar);

        // --- Boss „Static“: flackerndes Fraktal aus Rauschen ---
        if let Some(boss) = &self.boss {
            let drawn = frame_centred(ctx, "frequenz/static", static_frame(self.t), boss.x, BOSS_Y);
            for k in 0..if drawn { 0 } else { 24u32 } {
                // Deterministisches Rauschen aus Tick und Index.
                let n = (self
                    .t
                    .wrapping_mul(2654435761)
                    .wrapping_add(k.wrapping_mul(40503)))
                    >> 8;
                let ox = (n % 37) as f32 - 18.0;
                let oy = ((n / 37) % 29) as f32 - 14.0;
                let g = 0.5 + ((n / 1073) % 50) as f32 / 100.0;
                ctx.draw_rect(
                    Rect::new(boss.x + ox - 3.0, BOSS_Y + oy - 3.0, 6.0, 6.0),
                    Color::new(g, g, g, 0.8),
                );
            }
            let frac = (boss.hp as f32 / BOSS_HP as f32).clamp(0.0, 1.0);
            ctx.draw_rect(
                Rect::new(190.0, 30.0 - 22.0, 100.0, 3.0),
                Color::new(0.2, 0.2, 0.2, 0.8),
            );
            ctx.draw_rect(
                Rect::new(190.0, 30.0 - 22.0, 100.0 * frac, 3.0),
                Color::new(0.95, 0.95, 0.95, 1.0),
            );
        }

        // --- Dissonanzen: zackig, kratzig ---
        for e in &self.enemies {
            if frame_centred(
                ctx,
                "frequenz/dissonanz",
                dissonance_frame(self.t),
                e.x,
                e.y,
            ) {
                continue;
            }
            let jitter = if (self.t / 3).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            ctx.draw_rect(
                Rect::new(e.x - 8.0 + jitter, e.y - 5.0, 16.0, 10.0),
                Color::new(0.9, 0.25, 0.3, 1.0),
            );
            ctx.draw_rect(
                Rect::new(e.x - 5.0 - jitter, e.y - 8.0, 10.0, 16.0),
                Color::new(1.0, 0.5, 0.4, 0.8),
            );
        }

        // --- Schüsse: stark breit und hell, schwach dünn und fahl ---
        for s in &self.shots {
            let strong = s.damage >= STRONG_DAMAGE;
            let name = if strong {
                "frequenz/schuss_stark"
            } else {
                "frequenz/schuss_schwach"
            };
            if frame_centred(ctx, name, 0, s.x, s.y) {
                continue;
            }
            if strong {
                ctx.draw_rect(
                    Rect::new(s.x - 2.5, s.y - 6.0, 5.0, 12.0),
                    Color::new(0.5, 1.0, 0.95, 1.0),
                );
            } else {
                ctx.draw_rect(
                    Rect::new(s.x - 0.5, s.y - 4.0, 1.0, 8.0),
                    Color::new(0.6, 0.6, 0.65, 0.8),
                );
            }
        }

        // --- Amigo als Lichtpunkt mit Beat-Ring ---
        // Der Ring zieht sich bis zum Beat auf Amigo zusammen.
        let ring_r = PLAYER_RADIUS + 2.0 + to_next as f32 / len as f32 * 22.0;
        let ring = if on_beat {
            Color::new(0.5, 1.0, 0.9, 0.9)
        } else {
            Color::new(0.6, 0.6, 0.9, 0.35)
        };
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            ctx.draw_rect(
                Rect::new(
                    self.px + a.cos() * ring_r - 1.0,
                    self.py + a.sin() * ring_r - 1.0,
                    2.0,
                    2.0,
                ),
                ring,
            );
        }
        let glow = match self.shot_flash {
            Some((true, _)) => Color::new(0.6, 1.0, 1.0, 1.0),
            Some((false, _)) => Color::new(0.6, 0.5, 0.5, 1.0),
            None => Color::new(1.0, 0.95, 0.8, 1.0),
        };
        if !frame_centred(ctx, "frequenz/licht", 0, self.px, self.py) {
            ctx.draw_rect(
                Rect::new(self.px - 8.0, self.py - 8.0, 16.0, 16.0),
                Color::new(glow.r, glow.g, glow.b, 0.2),
            );
            ctx.draw_rect(
                Rect::new(
                    self.px - PLAYER_RADIUS / 2.0,
                    self.py - PLAYER_RADIUS / 2.0,
                    PLAYER_RADIUS,
                    PLAYER_RADIUS,
                ),
                glow,
            );
        }

        // --- HUD ---
        draw_hud(ctx, player, "Frequenz", &Genre::RhythmShmup, locale);
        ctx.draw_text(
            &locale.get("frequenz_resonance"),
            150.0,
            crate::HUD_ROW1,
            Color::new(0.6, 0.9, 0.95, 0.9),
        );
        let frac = (self.resonance as f32 / RESONANCE_MAX as f32).clamp(0.0, 1.0);
        ctx.draw_rect(
            Rect::new(150.0, crate::HUD_ROW2, 100.0, 5.0),
            Color::new(0.08, 0.10, 0.2, 0.9),
        );
        ctx.draw_rect(
            Rect::new(150.0, crate::HUD_ROW2, 100.0 * frac, 5.0),
            Color::new(0.4, 0.95, 0.9, 1.0),
        );
        ctx.draw_text(
            &locale.get_fmt(
                "frequenz_phase",
                &[
                    ("current", &(self.phase + 1).to_string()),
                    ("bpm", &BPM[self.phase.min(BPM.len() - 1)].to_string()),
                ],
            ),
            260.0,
            crate::HUD_ROW1,
            Color::new(0.8, 0.7, 0.9, 0.9),
        );
        ctx.draw_text(
            &locale.get_fmt(
                "frequenz_restarts",
                &[("count", &self.restarts.to_string())],
            ),
            260.0,
            crate::HUD_ROW2,
            Color::new(0.6, 0.6, 0.7, 0.8),
        );
        if self.notice > 0 {
            ctx.draw_text(
                &locale.get("frequenz_notice_restart"),
                120.0,
                120.0,
                Color::new(0.9, 0.9, 1.0, 1.0),
            );
        }
        ctx.draw_text(
            &locale.get("frequenz_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.55, 0.5, 0.65, 0.8),
        );
    }

    fn heal_with_salve(&mut self, _player: &PlayerData) -> bool {
        // Die Resonanz ist Amigos Leben hier (Spec mark-salbe, AC-05).
        if self.resonance < RESONANCE_MAX {
            self.resonance = RESONANCE_MAX;
            true
        } else {
            false
        }
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        Some((
            (self.px - 12.0).clamp(4.0, FIELD_W - 4.0),
            (self.py + 10.0).clamp(4.0, FIELD_H - 4.0),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle() -> FrequenzInput {
        FrequenzInput::default()
    }

    fn fire() -> FrequenzInput {
        FrequenzInput {
            fire: true,
            ..idle()
        }
    }

    /// Läuft, bis der Phasen-Tick `t` erreicht ist (ohne Eingaben).
    fn run_to(w: &mut FrequenzWorld, p: &mut PlayerData, t: u32) {
        while w.t < t {
            assert_eq!(w.step(idle(), p), WorldAction::Continue);
        }
    }

    // --- AC-01 / AC-02 -------------------------------------------------------

    #[test]
    fn ac01_initial_state() {
        let w = FrequenzWorld::new();
        assert_eq!((w.phase, w.t, w.resonance, w.restarts), (0, 0, 100, 0));
        assert!(w.enemies.is_empty() && w.shots.is_empty() && w.boss.is_none());
        assert_eq!((w.px, w.py), (240.0, 230.0));
    }

    #[test]
    fn ac02_amigo_stays_inside_the_flight_area() {
        let mut p = PlayerData::default();
        for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let mut w = FrequenzWorld::new();
            for _ in 0..600 {
                w.move_player(FrequenzInput { dx, dy, ..idle() });
            }
            assert!((6.0..=474.0).contains(&w.px), "x = {}", w.px);
            assert!((100.0..=264.0).contains(&w.py), "y = {}", w.py);
            w.step(FrequenzInput { dx, dy, ..idle() }, &mut p);
            let corner_x = if dx < 0.0 { 6.0 } else { 474.0 };
            let corner_y = if dy < 0.0 { 100.0 } else { 264.0 };
            assert_eq!((w.px, w.py), (corner_x, corner_y));
        }
    }

    // --- AC-03 / AC-04 -------------------------------------------------------

    #[test]
    fn ac03_ac04_on_beat_window_and_resonance() {
        let len = BEAT_TICKS[0];
        // (Phasen-Tick, stark?)
        let cases = [
            (0, true),
            (4, true),
            (5, false),
            (len / 2, false),
            (len - 5, false),
            (len - 4, true),
            (len, true),
            (2 * len + 4, true),
        ];
        for (t, strong) in cases {
            let mut w = FrequenzWorld::new();
            let mut p = PlayerData::default();
            run_to(&mut w, &mut p, t);
            w.resonance = 50;
            w.step(fire(), &mut p);
            assert_eq!(w.shots.len(), 1, "Tick {t}");
            let expect = if strong { (2, 55) } else { (1, 45) };
            assert_eq!((w.shots[0].damage, w.resonance), expect, "Tick {t}");
        }
        // Resonanz steigt nicht über 100.
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.step(fire(), &mut p);
        assert_eq!(w.resonance, 100);
    }

    #[test]
    fn ac03_a_beat_counts_only_once() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.resonance = 50;
        w.step(fire(), &mut p); // Tick 0: stark
        w.step(fire(), &mut p); // Tick 1: selber Beat → schwach
        assert_eq!(w.shots.iter().map(|s| s.damage).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(w.resonance, 50);
        // Der nächste Beat zählt wieder.
        run_to(&mut w, &mut p, BEAT_TICKS[0]);
        w.step(fire(), &mut p);
        assert_eq!(w.shots.last().map(|s| s.damage), Some(2));
    }

    // --- AC-05 ---------------------------------------------------------------

    #[test]
    fn ac05_shots_fly_up_hit_and_vanish() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.enemies.push(Enemy {
            x: w.px + 5.0,
            y: 150.0,
            hp: 3,
            speed: 0.0,
            planned: false,
        });
        w.step(fire(), &mut p); // stark, 2 Schaden
        let x0 = w.shots[0].x;
        let y0 = w.shots[0].y;
        w.step(idle(), &mut p);
        assert_eq!(w.shots[0].x, x0, "senkrecht");
        assert!(w.shots[0].y < y0, "nach oben");
        for _ in 0..30 {
            w.step(idle(), &mut p);
        }
        assert!(w.shots.is_empty(), "Schuss verschwindet beim Treffer");
        assert_eq!(w.enemies[0].hp, 1);
        // Schwacher Schuss (1 Schaden) erledigt den Rest: Ziel verschwindet.
        run_to(&mut w, &mut p, BEAT_TICKS[0] + BEAT_TICKS[0] / 2);
        w.step(fire(), &mut p);
        assert_eq!(w.shots[0].damage, 1);
        for _ in 0..30 {
            w.step(idle(), &mut p);
        }
        assert!(w.enemies.is_empty());

        // Ein Schuss ohne Ziel verlässt das Feld oben und verschwindet.
        let mut w = FrequenzWorld::new();
        w.step(fire(), &mut p);
        for _ in 0..40 {
            w.step(idle(), &mut p);
        }
        assert!(w.shots.is_empty());
    }

    // --- AC-06 ---------------------------------------------------------------

    /// Zeichnet für `phase` auf, in welchem Phasen-Tick wo eine Dissonanz
    /// erscheint. Jede wird sofort entfernt, damit nichts durchbricht.
    fn record_spawns(phase: usize) -> Vec<(u32, f32)> {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.start_phase(phase);
        let mut out = Vec::new();
        while w.phase == phase {
            let t = w.t;
            w.step(idle(), &mut p);
            if let Some(e) = w.enemies.pop() {
                out.push((t, e.x));
                // Als abgeschossen verbuchen.
                w.cleared += 1;
            }
        }
        out
    }

    #[test]
    fn ac06_wave_plan_is_fixed() {
        for (phase, wave) in WAVES.iter().enumerate() {
            let len = BEAT_TICKS[phase];
            let expect: Vec<(u32, f32)> = wave
                .xs
                .iter()
                .enumerate()
                .map(|(i, x)| ((LEAD_BEATS + i as u32 * wave.every) * len, *x))
                .collect();
            assert_eq!(record_spawns(phase), expect, "Phase {}", phase + 1);
        }
        // Spec-Werte des Plans.
        assert_eq!(
            WAVES[0].xs,
            [120.0, 360.0, 240.0, 80.0, 400.0, 200.0, 280.0, 160.0]
        );
        assert_eq!((WAVES[0].every, WAVES[0].hp, WAVES[0].speed), (2, 2, 30.0));
        assert_eq!((WAVES[1].every, WAVES[1].hp, WAVES[1].speed), (4, 4, 36.0));
        assert_eq!(
            (BOSS_HP, DROP_HP, DROP_SPEED, BOSS_SPEED),
            (24, 2, 60.0, 30.0)
        );

        // Sie erscheinen am oberen Rand, und nach einem Neustart beginnt der
        // Plan wieder von vorn.
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        let len = BEAT_TICKS[0];
        run_to(&mut w, &mut p, LEAD_BEATS * len + 1);
        assert!(w.enemies[0].y < 1.0);
        while w.restarts == 0 {
            w.step(idle(), &mut p);
        }
        run_to(&mut w, &mut p, LEAD_BEATS * len + 1);
        assert_eq!(w.enemies.iter().map(|e| e.x).collect::<Vec<_>>(), [120.0]);
    }

    /// Regression: Eine Dissonanz, die durchbricht oder Amigo berührt, gilt
    /// nicht als erledigt. Sie kommt am Ende des Plans wieder – sonst käme
    /// man durch eine Phase, ohne je zu treffen.
    #[test]
    fn missed_dissonances_come_back_and_block_the_phase() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.start_phase(1);
        w.px = 6.0;
        // Im Takt ins Leere schießen: hält die Resonanz, trifft aber nichts.
        for _ in 0..6000 {
            let input = FrequenzInput {
                fire: w.t.is_multiple_of(w.beat_len()),
                ..idle()
            };
            assert_eq!(w.step(input, &mut p), WorldAction::Continue);
            if w.restarts > 0 {
                break;
            }
            assert_eq!(w.phase, 1, "ohne Treffer kein Phasenwechsel");
        }
        assert_eq!(w.restarts, 1, "irgendwann leert sich die Resonanz");

        // Eine durchgebrochene Dissonanz erscheint erneut an derselben Stelle.
        let mut w = FrequenzWorld::new();
        w.px = 6.0;
        let len = BEAT_TICKS[0];
        run_to(&mut w, &mut p, LEAD_BEATS * len + 1);
        w.enemies[0].y = 269.9;
        w.step(idle(), &mut p);
        assert!(w.enemies.is_empty());
        assert_eq!(
            w.queue.last(),
            Some(&120.0),
            "kommt am Ende des Plans wieder"
        );
        assert_eq!(w.queue.len(), WAVES[0].xs.len() + 1);
    }

    /// Ein Ziel mit 0 Leben schluckt im selben Tick keinen zweiten Schuss.
    #[test]
    fn dead_target_does_not_absorb_a_second_shot_in_the_same_tick() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.enemies.push(Enemy {
            x: 100.0,
            y: 150.0,
            hp: 1,
            speed: 0.0,
            planned: false,
        });
        for _ in 0..2 {
            w.shots.push(Shot {
                x: 100.0,
                y: 150.0 + SHOT_STEP,
                damage: 2,
            });
        }
        w.px = 400.0;
        w.step(idle(), &mut p);
        assert!(w.enemies.is_empty());
        assert_eq!(w.shots.len(), 1, "der zweite Schuss fliegt weiter");
    }

    #[test]
    fn bessi_stays_on_screen_in_the_corners() {
        let mut w = FrequenzWorld::new();
        for (x, y) in [(6.0, 264.0), (474.0, 264.0), (6.0, 100.0)] {
            w.px = x;
            w.py = y;
            let (bx, by) = w.companion_pos(&PlayerData::default()).unwrap();
            assert!((4.0..=476.0).contains(&bx) && (4.0..=266.0).contains(&by));
        }
    }

    // --- AC-07 / AC-08 -------------------------------------------------------

    #[test]
    fn ac07_touch_and_breakthrough_cost_resonance() {
        let mut p = PlayerData::default();
        // Berührung.
        let mut w = FrequenzWorld::new();
        w.enemies.push(Enemy {
            x: w.px,
            y: w.py - 16.0,
            hp: 2,
            speed: 60.0,
            planned: false,
        });
        for _ in 0..5 {
            w.step(idle(), &mut p);
        }
        assert_eq!(w.resonance, 75);
        assert!(w.enemies.is_empty());
        // Durchbruch am unteren Rand, weit weg von Amigo.
        let mut w = FrequenzWorld::new();
        w.enemies.push(Enemy {
            x: 40.0,
            y: 268.0,
            hp: 2,
            speed: 60.0,
            planned: false,
        });
        for _ in 0..5 {
            w.step(idle(), &mut p);
        }
        assert_eq!(w.resonance, 75);
        assert!(w.enemies.is_empty());
    }

    #[test]
    fn ac08_resonance_zero_restarts_the_phase_once() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        // In Phase 2 mit laufender Welle; zwei Durchbrüche im selben Tick.
        w.phase = 1;
        w.t = 200;
        w.spawned = 3;
        w.resonance = 30;
        w.px = 300.0;
        for x in [40.0, 80.0] {
            w.enemies.push(Enemy {
                x,
                y: 269.9,
                hp: 4,
                speed: 36.0,
                planned: false,
            });
        }
        w.shots.push(Shot {
            x: 400.0,
            y: 200.0,
            damage: 1,
        });
        assert_eq!(w.step(idle(), &mut p), WorldAction::Continue);
        assert_eq!(w.restarts, 1, "genau ein Neustart");
        assert_eq!((w.phase, w.t, w.resonance, w.spawned), (1, 0, 100, 0));
        assert!(w.enemies.is_empty() && w.shots.is_empty());
        assert_eq!(w.px, 300.0, "Amigo bleibt, wo er ist");
        assert!(w.notice > 0, "Meldung erscheint");

        // Schuss daneben bei Resonanz 5 → Neustart. Vorher fiel auf Beat 0
        // ein starker Schuss: Nach dem Neustart ist Beat 0 wieder frei.
        let mut w = FrequenzWorld::new();
        w.step(fire(), &mut p);
        run_to(&mut w, &mut p, 18);
        w.resonance = 5;
        w.step(fire(), &mut p);
        assert_eq!((w.restarts, w.resonance, w.t), (1, 100, 0));
        assert_eq!(w.notice, NOTICE_TICKS, "Meldung 2 Sekunden");
        w.resonance = 50;
        w.step(fire(), &mut p);
        assert_eq!(w.shots[0].damage, 2, "Beat 0 ist nach dem Neustart frei");

        // Boss-Phase: Der Boss kommt mit vollem Leben in die Mitte zurück.
        let mut w = FrequenzWorld::new();
        w.phase = BOSS_PHASE;
        w.boss = Some(Boss {
            x: 333.0,
            dir: -1.0,
            hp: 3,
        });
        run_to(&mut w, &mut p, 18);
        w.resonance = 5;
        w.step(fire(), &mut p);
        assert_eq!(w.boss, Some(Boss::new()));
        assert_eq!(w.restarts, 1);
    }

    // --- AC-09 / AC-10 -------------------------------------------------------

    #[test]
    fn ac09_phase_advances_when_wave_is_cleared() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.spawned = WAVES[0].xs.len();
        w.cleared = WAVES[0].xs.len();
        w.t = 500;
        w.resonance = 60;
        w.enemies.push(Enemy {
            x: 40.0,
            y: 100.0,
            hp: 1,
            speed: 0.0,
            planned: false,
        });
        w.step(idle(), &mut p);
        assert_eq!(w.phase, 0, "noch eine Dissonanz im Feld");
        w.enemies.clear();
        w.shots.push(Shot {
            x: 240.0,
            y: 200.0,
            damage: 2,
        });
        w.step(idle(), &mut p);
        assert_eq!((w.phase, w.t, w.spawned), (1, 0, 0));
        assert_eq!(w.resonance, 60, "Resonanz bleibt");
        assert!(w.shots.is_empty(), "Schüsse der alten Phase sind weg");
        assert_eq!(w.beat_len(), BEAT_TICKS[1], "eigenes Tempo");
        assert!(w.boss.is_none());

        // Phase 2 → 3: Der Boss erscheint.
        w.spawned = WAVES[1].xs.len();
        w.cleared = WAVES[1].xs.len();
        w.step(idle(), &mut p);
        assert_eq!((w.phase, w.t), (BOSS_PHASE, 0));
        assert_eq!(w.boss, Some(Boss::new()));
    }

    #[test]
    fn ac10_boss_sways_and_drops_every_two_beats_from_beat_four() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        w.phase = BOSS_PHASE;
        w.boss = Some(Boss::new());
        w.px = 6.0; // aus dem Weg
        let len = BEAT_TICKS[BOSS_PHASE];
        let mut drops = Vec::new();
        let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
        for _ in 0..(10 * len + 1) {
            let t = w.t;
            let before = w.enemies.len();
            w.step(idle(), &mut p);
            let boss = w.boss.as_ref().expect("Boss im Feld");
            min_x = min_x.min(boss.x);
            max_x = max_x.max(boss.x);
            if w.enemies.len() > before {
                let e = w.enemies.last().unwrap();
                assert!((e.x - boss.x).abs() < 1.0, "Abwurf an seiner Position");
                drops.push(t);
            }
        }
        assert_eq!(drops, [4 * len, 6 * len, 8 * len, 10 * len]);
        assert!(max_x > 240.0 && min_x >= BOSS_MIN_X && max_x <= BOSS_MAX_X);

        // Er pendelt: nach genug Zeit hat er beide Ränder gesehen.
        let mut w = FrequenzWorld::new();
        w.phase = BOSS_PHASE;
        w.boss = Some(Boss::new());
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for _ in 0..1500 {
            w.enemies.clear();
            w.resonance = 100;
            w.step(idle(), &mut p);
            let x = w.boss.as_ref().unwrap().x;
            lo = lo.min(x);
            hi = hi.max(x);
        }
        assert_eq!((lo, hi), (BOSS_MIN_X, BOSS_MAX_X));
    }

    // --- AC-11 / AC-12 -------------------------------------------------------

    /// Boss mit 1 Leben direkt über Amigo; ein Schuss schließt ab.
    fn boss_almost_dead() -> FrequenzWorld {
        let mut w = FrequenzWorld::new();
        w.phase = BOSS_PHASE;
        w.t = 1;
        w.boss = Some(Boss {
            x: w.px,
            dir: 1.0,
            hp: 1,
        });
        w
    }

    fn finish(w: &mut FrequenzWorld, p: &mut PlayerData) -> WorldAction {
        let mut a = w.step(fire(), p);
        for _ in 0..60 {
            if a != WorldAction::Continue {
                break;
            }
            a = w.step(idle(), p);
        }
        a
    }

    #[test]
    fn ac11_boss_death_completes_with_stars_by_restarts() {
        for (restarts, stars) in [(0, 3), (1, 2), (2, 2), (3, 1), (9, 1)] {
            let mut w = boss_almost_dead();
            let mut p = PlayerData::default();
            w.restarts = restarts;
            assert_eq!(
                finish(&mut w, &mut p),
                WorldAction::Complete { stars },
                "{restarts} Neustarts"
            );
        }
        // Abschluss gewinnt gegen Resonanz 0 im selben Tick: Der Schuss ist
        // schon unterwegs, eine Dissonanz bricht im Treffer-Tick durch.
        let mut w = boss_almost_dead();
        let mut p = PlayerData::default();
        w.shots.push(Shot {
            x: w.px,
            y: BOSS_Y + SHOT_STEP,
            damage: 1,
        });
        w.resonance = 20;
        w.enemies.push(Enemy {
            x: 40.0,
            y: 269.9,
            hp: 2,
            speed: 60.0,
            planned: false,
        });
        assert_eq!(w.step(idle(), &mut p), WorldAction::Complete { stars: 3 });
        assert_eq!(w.restarts, 0);
    }

    #[test]
    fn ac12_rhythm_shard_only_on_first_completion() {
        let mut p = PlayerData::default();
        let mut w = boss_almost_dead();
        finish(&mut w, &mut p);
        assert_eq!(p.inventory.count("rhythm_shard"), 1);

        p.worlds_completed.insert("frequenz".into());
        p.inventory.remove("rhythm_shard", 1);
        let mut w = boss_almost_dead();
        finish(&mut w, &mut p);
        assert_eq!(p.inventory.count("rhythm_shard"), 0);
    }

    // --- AC-13 / AC-14 -------------------------------------------------------

    #[test]
    fn ac13_on_beat_player_under_lowest_target_completes_with_three_stars() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        let mut result = WorldAction::Continue;
        for _ in 0..20_000 {
            // Tiefstes Ziel; ohne Dissonanz: der Boss.
            let target = w
                .enemies
                .iter()
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .map(|e| e.x)
                .or(w.boss.as_ref().map(|b| b.x));
            let mut input = idle();
            if let Some(tx) = target {
                let dx = tx - w.px;
                if dx.abs() > 1.0 {
                    input.dx = dx.signum();
                }
                input.fire = w.t.is_multiple_of(w.beat_len()) && dx.abs() <= 4.0;
            }
            result = w.step(input, &mut p);
            assert_eq!(
                w.resonance,
                RESONANCE_MAX,
                "kein Treffer, kein Durchbruch (Phase {}, Tick {})",
                w.phase + 1,
                w.t
            );
            if result != WorldAction::Continue {
                break;
            }
        }
        assert_eq!(w.restarts, 0);
        assert_eq!(result, WorldAction::Complete { stars: 3 });
    }

    #[test]
    fn ac14_silent_player_never_completes_and_keeps_restarting() {
        let mut w = FrequenzWorld::new();
        let mut p = PlayerData::default();
        for _ in 0..3600 {
            assert_eq!(w.step(idle(), &mut p), WorldAction::Continue);
        }
        assert_eq!(w.phase, 0);
        assert!(w.restarts >= 3, "Neustarts: {}", w.restarts);
    }

    // --- AC-16 ---------------------------------------------------------------

    #[test]
    fn ac16_bessi_has_a_position() {
        assert!(FrequenzWorld::new()
            .companion_pos(&PlayerData::default())
            .is_some());
    }

    // --- ADR-002 Schritt 3: Sprites (AC-20, AC-21) ---

    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    const TEX0: u32 = 400;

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

    fn draw_list(w: &FrequenzWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn centre(s: &SpriteInstance) -> (f32, f32) {
        (s.x + s.width / 2.0, s.y + s.height / 2.0)
    }

    #[test]
    fn ac20_sprites_when_loaded_rectangles_otherwise() {
        let mut w = FrequenzWorld::new();
        w.phase = BOSS_PHASE;
        w.boss = Some(Boss::new());
        w.enemies = vec![
            Enemy {
                x: 100.0,
                y: 80.0,
                hp: 2,
                speed: 30.0,
                planned: true,
            },
            Enemy {
                x: 300.0,
                y: 120.0,
                hp: 2,
                speed: 30.0,
                planned: false,
            },
        ];
        w.shots = vec![
            Shot {
                x: 200.0,
                y: 150.0,
                damage: STRONG_DAMAGE,
            },
            Shot {
                x: 220.0,
                y: 160.0,
                damage: WEAK_DAMAGE,
            },
        ];
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);

        let bg = all(&list, "frequenz/hintergrund");
        assert_eq!(bg.len(), 1);
        assert_eq!((bg[0].x, bg[0].y), (crate::VIEW_LEFT, crate::VIEW_TOP));
        assert_eq!(
            (bg[0].width, bg[0].height),
            (crate::SCREEN_W, crate::SCREEN_H)
        );
        let light = all(&list, "frequenz/licht");
        assert_eq!(light.len(), 1);
        assert_eq!(centre(light[0]), (w.px, w.py));
        let enemies = all(&list, "frequenz/dissonanz");
        assert_eq!(enemies.len(), 2);
        assert_eq!(centre(enemies[0]), (100.0, 80.0));
        assert_eq!(centre(enemies[1]), (300.0, 120.0));
        let boss = all(&list, "frequenz/static");
        assert_eq!(boss.len(), 1);
        assert_eq!(centre(boss[0]), (240.0, BOSS_Y));
        let strong = all(&list, "frequenz/schuss_stark");
        let weak = all(&list, "frequenz/schuss_schwach");
        assert_eq!((strong.len(), weak.len()), (1, 1));
        assert_eq!(centre(strong[0]), (200.0, 150.0));
        assert_eq!(centre(weak[0]), (220.0, 160.0));

        // Ohne geladene Sprites: alles aus Rechtecken.
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() > 80, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac21_frames_follow_the_phase_tick() {
        assert_eq!(
            (0..24).map(dissonance_frame).collect::<Vec<_>>(),
            [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1]
        );
        assert_eq!(
            (0..20).map(static_frame).collect::<Vec<_>>(),
            [0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn marrow_salve_refills_the_resonance() {
        let p = PlayerData::default();
        let mut w = FrequenzWorld::new();
        w.resonance = 40;
        assert!(w.heal_with_salve(&p));
        assert_eq!(w.resonance, RESONANCE_MAX);
        assert!(!w.heal_with_salve(&p));
    }
}
