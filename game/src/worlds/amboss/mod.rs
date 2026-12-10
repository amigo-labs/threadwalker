// Welt 6: Ambosswelt – Grists Schmiede (Rhythmus-Schmieden)
//
// Kern-Mechanik: Ruf und Antwort. Die Schmiede sprechen in Hammerschlägen.
// Grist schlägt einen Takt lang ein Muster vor, Amigo schlägt es im nächsten
// Takt mit dem Kupferarm nach. Drei Muster ergeben die Eisenblüte.
//
// Alle Zeiten zählen in Ticks (60/s): deterministisch und ohne Fenster
// testbar.
//
// Cross-World: verriegelt durch die Tiefenkoralle aus dem Meer.
// Belohnung: Eisenblüte (schaltet die Sporenwolke frei).
//
// Spec: docs/specs/amboss.md

use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::sound::{self, Cue};
use crate::systems::localization::GameLocale;
use crate::ui::hud::draw_hud;
use crate::worlds::{sprite_or, Genre, World, WorldAction};

/// Ticks pro Schritt (Achtel bei 100 BPM, AC-03).
pub const STEP_TICKS: u32 = 18;
/// Schritte pro Takt.
pub const STEPS_PER_BAR: u32 = 8;
/// Ticks pro Takt.
pub const BAR_TICKS: u32 = STEP_TICKS * STEPS_PER_BAR;
/// Höchster Abstand für „Perfekt“ (AC-05).
pub const PERFECT_TICKS: u32 = 4;
/// Höchster Abstand für „Gut“; zugleich der Vorlauf des Antwort-Fensters.
pub const GOOD_TICKS: u32 = 8;
/// Anzeigedauer eines Urteils (0,5 s).
const JUDGE_TICKS: u32 = 30;
/// Dauer der Hammer-Animation.
const SWING_TICKS: u32 = 10;
/// Grists Einführung (Locale-Keys).
const INTRO_KEYS: [&str; 3] = ["amboss_intro_1", "amboss_intro_2", "amboss_intro_3"];
const INTRO_LINES: usize = INTRO_KEYS.len();

/// Zeichen pro Zeile im Einführungskasten (6 Pixel je Zeichen, Kasten 360).
const INTRO_LINE_CHARS: usize = 56;
const INTRO_MAX_LINES: usize = 2;

/// Bricht eine Einführungszeile für den Kasten um.
fn intro_lines(text: &str) -> Vec<String> {
    crate::ui::dialogue_ui::wrap_text(text, INTRO_LINE_CHARS)
}

/// Sprites der Schmiede mit ihrer Größe (Name unter `assets/sprites/`).
pub const SPRITES: [(&str, u32, u32); 9] = [
    ("amigo", 64, 64),
    ("amboss/grist", 64, 64),
    ("amboss/hintergrund", 640, 360),
    ("amboss/schlot_an", 20, 96),
    ("amboss/schlot_aus", 20, 96),
    ("amboss/amboss", 56, 46),
    ("amboss/werkstueck_0", 22, 5),
    ("amboss/werkstueck_1", 22, 5),
    ("amboss/werkstueck_2", 22, 5),
];
/// Werkstück je Glut-Stufe.
const WORKPIECE: [&str; 3] = [
    "amboss/werkstueck_0",
    "amboss/werkstueck_1",
    "amboss/werkstueck_2",
];
/// Höhe und Breite der Figuren-Sprites.
const FIGURE: f32 = 64.0;
/// So weit sinkt eine Figur beim Hammerschlag.
const STRIKE_DIP: f32 = 2.0;

/// Die drei Muster (Locale-Key des Namens, Schritte mit Schlag).
// Szenen-Layout (Bildschirmpixel)
const GROUND_Y: f32 = 200.0;
const AMIGO_X: f32 = 170.0;
const ANVIL_X: f32 = 240.0;
const GRIST_X: f32 = 312.0;

const PATTERNS: [(&str, &[u32]); 3] = [
    ("amboss_pattern_1", &[0, 2, 4, 6]),
    ("amboss_pattern_2", &[0, 2, 3, 4, 6]),
    ("amboss_pattern_3", &[0, 1, 3, 4, 5, 6]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Judgement {
    Perfect,
    Good,
    Miss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Grists Einführung, Zeile 0..INTRO_LINES.
    Intro(usize),
    /// Schmieden; die Zeit läuft in `t`.
    Forging,
}

/// Welcher Takt gerade läuft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bar {
    CountIn,
    Call,
    Answer,
    Result,
}

pub struct AmbossWorld {
    phase: Phase,
    /// Ticks seit Beginn des Einzähl-Takts.
    t: u32,
    /// Beginn des Ruf-Takts des aktuellen Versuchs.
    attempt_start: u32,
    /// Aktuelles Muster (0..3).
    pattern: usize,
    /// Pro Antwort-Zeitpunkt: mit Perfekt oder Gut getroffen.
    hit: Vec<bool>,
    /// In dieser Antwort fiel ein Daneben.
    missed: bool,
    retries: u32,
    /// Ergebnis des letzten Versuchs (für den Ergebnis-Takt).
    last_success: Option<bool>,
    /// Muster und Treffer des zuletzt ausgewerteten Versuchs: Die Anzeige
    /// zeigt sie bis zum nächsten Ruf, statt schon den nächsten Versuch.
    prev_pattern: usize,
    prev_hit: Vec<bool>,
    /// Letztes Urteil mit Rest-Anzeigedauer.
    judge: Option<(Judgement, u32)>,
    /// Rest-Animation von Grists bzw. Amigos Hammerschlag.
    grist_swing: u32,
    amigo_swing: u32,
}

impl Default for AmbossWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl AmbossWorld {
    pub fn new() -> Self {
        Self {
            phase: Phase::Intro(0),
            t: 0,
            attempt_start: BAR_TICKS,
            pattern: 0,
            hit: vec![false; PATTERNS[0].1.len()],
            missed: false,
            retries: 0,
            last_success: None,
            prev_pattern: 0,
            prev_hit: Vec::new(),
            judge: None,
            grist_swing: 0,
            amigo_swing: 0,
        }
    }

    fn answer_start(&self) -> u32 {
        self.attempt_start + BAR_TICKS
    }

    /// Erwartete Antwort-Zeitpunkte des aktuellen Musters.
    fn answer_times(&self) -> Vec<u32> {
        let a = self.answer_start();
        PATTERNS[self.pattern]
            .1
            .iter()
            .map(|s| a + s * STEP_TICKS)
            .collect()
    }

    /// Liegt Tick `t` im Antwort-Fenster (AC-06)?
    fn in_window(&self, t: u32) -> bool {
        let a = self.answer_start();
        t + GOOD_TICKS >= a && t < a + BAR_TICKS - GOOD_TICKS
    }

    fn current_bar(&self) -> Bar {
        if self.t < BAR_TICKS {
            return Bar::CountIn;
        }
        if self.t >= self.attempt_start {
            return if self.t - self.attempt_start < BAR_TICKS {
                Bar::Call
            } else {
                Bar::Answer
            };
        }
        // Nach der Auswertung zeigt `attempt_start` schon auf den nächsten
        // Versuch: davor liegen das Ende der Antwort und der Ergebnis-Takt.
        if self.t + BAR_TICKS < self.attempt_start {
            Bar::Answer
        } else {
            Bar::Result
        }
    }

    /// Bewertet einen Schlag im Antwort-Fenster (AC-05).
    fn judge_strike(&mut self) -> Judgement {
        let t = self.t;
        let nearest = self
            .answer_times()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !self.hit[*i])
            .map(|(i, e)| (i, e.abs_diff(t)))
            .min_by_key(|&(_, d)| d);
        match nearest {
            Some((i, d)) if d <= GOOD_TICKS => {
                self.hit[i] = true;
                if d <= PERFECT_TICKS {
                    Judgement::Perfect
                } else {
                    Judgement::Good
                }
            }
            _ => {
                self.missed = true;
                Judgement::Miss
            }
        }
    }

    /// Muster und Treffer, die die Anzeige gerade zeigt.
    fn shown(&self) -> (usize, &[bool]) {
        // Nach der Auswertung zeigt `attempt_start` schon auf den nächsten
        // Versuch; bis zu dessen Ruf bleibt der ausgewertete sichtbar.
        if self.t >= BAR_TICKS && self.t < self.attempt_start {
            (self.prev_pattern, &self.prev_hit)
        } else {
            (self.pattern.min(PATTERNS.len() - 1), &self.hit)
        }
    }

    /// Ende der Antwort: geschmiedet oder Wiederholung (AC-07, AC-08).
    /// Gibt `true` zurück, wenn das letzte Muster geschmiedet ist.
    fn evaluate(&mut self) -> bool {
        let success = !self.missed && self.hit.iter().all(|h| *h);
        self.last_success = Some(success);
        self.prev_pattern = self.pattern;
        self.prev_hit = self.hit.clone();
        if success {
            self.pattern += 1;
            if self.pattern >= PATTERNS.len() {
                return true;
            }
        } else {
            self.retries += 1;
        }
        self.attempt_start += 3 * BAR_TICKS;
        self.hit = vec![false; PATTERNS[self.pattern].1.len()];
        self.missed = false;
        false
    }

    /// Ein Simulationsschritt. `strike` = Leertaste oder K in diesem Tick neu
    /// gedrückt.
    fn step(&mut self, strike: bool, player: &mut PlayerData) -> WorldAction {
        if let Phase::Intro(line) = self.phase {
            if strike {
                self.phase = if line + 1 >= INTRO_LINES {
                    Phase::Forging
                } else {
                    Phase::Intro(line + 1)
                };
            }
            return WorldAction::Continue;
        }

        // Alle Muster geschafft: Die Welt bleibt beim Abschluss, auch wenn
        // sie jemand weiter tickt.
        if self.pattern >= PATTERNS.len() {
            return WorldAction::Complete {
                stars: self.stars(),
            };
        }

        self.judge = self.judge.and_then(|(j, n)| (n > 1).then_some((j, n - 1)));
        self.grist_swing = self.grist_swing.saturating_sub(1);
        self.amigo_swing = self.amigo_swing.saturating_sub(1);

        // Grist ruft: Schlag auf jedem Schritt seines Musters (AC-04).
        if self.current_bar() == Bar::Call {
            let rel = self.t - self.attempt_start;
            if rel.is_multiple_of(STEP_TICKS)
                && PATTERNS[self.pattern].1.contains(&(rel / STEP_TICKS))
            {
                self.grist_swing = SWING_TICKS;
            }
        }

        // Amigo antwortet – nur im Antwort-Fenster (AC-05, AC-06).
        if strike && self.in_window(self.t) {
            self.amigo_swing = SWING_TICKS;
            let j = self.judge_strike();
            self.judge = Some((j, JUDGE_TICKS));
        }

        // Letzter Tick des Fensters: Auswertung.
        if self.t + 1 == self.answer_start() + BAR_TICKS - GOOD_TICKS && self.evaluate() {
            if !player.worlds_completed.contains("amboss") {
                player.inventory.add("iron_bloom", 1);
            }
            return WorldAction::Complete {
                stars: self.stars(),
            };
        }

        self.t += 1;
        WorldAction::Continue
    }

    /// Metronom mit acht Schritten, Phase und Muster.
    fn draw_metronome(&self, ctx: &mut DrawContext, locale: &GameLocale) {
        let bar = self.current_bar();
        let step = (self.t % BAR_TICKS) / STEP_TICKS;
        let (shown_pattern, shown_hit) = self.shown();
        let pattern = PATTERNS[shown_pattern];
        let (label, label_color) = match bar {
            Bar::CountIn => ("amboss_count_in", Color::new(0.7, 0.7, 0.7, 1.0)),
            Bar::Call => ("amboss_call", Color::new(0.95, 0.6, 0.3, 1.0)),
            Bar::Answer => ("amboss_answer", Color::new(0.5, 0.9, 1.0, 1.0)),
            Bar::Result => match self.last_success {
                Some(true) => ("amboss_success", Color::new(0.6, 0.95, 0.5, 1.0)),
                _ => ("amboss_retry", Color::new(0.95, 0.5, 0.4, 1.0)),
            },
        };
        ctx.draw_text(&locale.get(label), 170.0, 42.0, label_color);
        ctx.draw_text(
            &locale.get(pattern.0),
            300.0,
            42.0,
            Color::new(0.8, 0.7, 0.6, 0.9),
        );
        ctx.draw_text(
            &locale.get_fmt("amboss_retries", &[("count", &self.retries.to_string())]),
            150.0,
            crate::HUD_ROW1,
            Color::new(0.7, 0.6, 0.55, 0.9),
        );

        let x0 = 160.0;
        for i in 0..STEPS_PER_BAR {
            let x = x0 + i as f32 * 20.0;
            let y = 60.0;
            let in_pattern = pattern.1.contains(&i);
            let fill = match bar {
                Bar::Call if in_pattern => Color::new(0.85, 0.45, 0.2, 1.0),
                Bar::Answer if in_pattern => {
                    let idx = pattern.1.iter().position(|s| *s == i).unwrap_or(0);
                    if shown_hit.get(idx).copied().unwrap_or(false) {
                        Color::new(0.5, 0.9, 0.5, 1.0)
                    } else {
                        Color::new(0.25, 0.35, 0.45, 1.0)
                    }
                }
                // Ergebnis: getroffene Schläge grün, verpasste rot.
                Bar::Result if in_pattern => {
                    let idx = pattern.1.iter().position(|s| *s == i).unwrap_or(0);
                    if shown_hit.get(idx).copied().unwrap_or(false) {
                        Color::new(0.5, 0.9, 0.5, 1.0)
                    } else {
                        Color::new(0.85, 0.3, 0.25, 1.0)
                    }
                }
                _ => Color::new(0.18, 0.14, 0.12, 1.0),
            };
            ctx.draw_rect(Rect::new(x, y, 14.0, 14.0), fill);
            // Viertel kräftiger markieren, damit der Puls lesbar ist.
            if i % 2 == 0 {
                ctx.draw_rect(
                    Rect::new(x, y + 16.0, 14.0, 2.0),
                    Color::new(0.5, 0.45, 0.4, 1.0),
                );
            }
            if i == step {
                ctx.draw_rect(
                    Rect::new(x - 2.0, y - 4.0, 18.0, 2.0),
                    Color::new(1.0, 1.0, 1.0, 0.9),
                );
            }
        }
    }

    /// Sterne nach Wiederholungen: 0 → 3, 1–2 → 2, mehr → 1 (wie Kabinett, Meer).
    fn stars(&self) -> u8 {
        match self.retries {
            0 => 3,
            1 | 2 => 2,
            _ => 1,
        }
    }
}

impl World for AmbossWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        player.worlds_visited.insert("amboss".into());
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        let strike = input::pressed(ctx, act::ATTACK);
        let action = self.step(strike, player);
        // Ton (Spec `ton`): nur ein Schlag, der zählt (im Antwort-Fenster),
        // hebt den Hammer.
        if strike && self.amigo_swing == SWING_TICKS {
            sound::cue(ctx, Cue::Strike);
        }
        action
    }

    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        // Der Boden vibriert im Takt (sichtbares Metronom auch im Bild).
        let beat = matches!(self.phase, Phase::Forging) && self.t % (2 * STEP_TICKS) < 4;
        let pulse = if beat { 0.06 } else { 0.0 };
        let g_down = self.grist_swing > SWING_TICKS / 2;
        let a_down = self.amigo_swing > SWING_TICKS / 2;

        // --- Kulisse: Unterseite des Himmels-Ambosses und Metallboden ---
        sprite_or(
            ctx,
            "amboss/hintergrund",
            crate::VIEW_LEFT,
            crate::VIEW_TOP,
            false,
            |ctx| {
                ctx.draw_rect(crate::view_rect(), Color::new(0.10, 0.06, 0.04, 1.0));
                ctx.draw_rect(
                    Rect::new(
                        crate::VIEW_LEFT,
                        crate::VIEW_TOP,
                        crate::SCREEN_W,
                        28.0 - crate::VIEW_TOP,
                    ),
                    Color::new(0.18, 0.17, 0.19, 1.0),
                );
                for i in 0..12 {
                    ctx.draw_rect(
                        Rect::new(12.0 + i as f32 * 40.0, 22.0, 3.0, 3.0),
                        Color::new(0.35, 0.33, 0.36, 1.0),
                    );
                }
                ctx.draw_rect(
                    Rect::new(
                        crate::VIEW_LEFT,
                        GROUND_Y,
                        crate::SCREEN_W,
                        crate::VIEW_BOTTOM - GROUND_Y,
                    ),
                    Color::new(0.30 + pulse, 0.27 + pulse, 0.26 + pulse, 1.0),
                );
            },
        );

        // --- Schlote: glühen im Takt auf ---
        for (vx, h) in [(40.0, 70.0), (420.0, 90.0), (380.0, 50.0)] {
            let name = if beat {
                "amboss/schlot_an"
            } else {
                "amboss/schlot_aus"
            };
            sprite_or(ctx, name, vx - 3.0, GROUND_Y - 96.0, false, |ctx| {
                ctx.draw_rect(
                    Rect::new(vx, GROUND_Y - h, 14.0, h),
                    Color::new(0.22, 0.12, 0.08, 1.0),
                );
                ctx.draw_rect(
                    Rect::new(vx + 3.0, GROUND_Y - h - 4.0, 8.0, 4.0),
                    Color::new(0.95, 0.45 + pulse * 3.0, 0.15, 0.9),
                );
            });
        }

        // --- Grist: steht Amigo gegenüber und sinkt beim Schlag kurz ab ---
        let gx = GRIST_X;
        let g_dip = if g_down { STRIKE_DIP } else { 0.0 };
        sprite_or(
            ctx,
            "amboss/grist",
            gx - FIGURE / 2.0,
            GROUND_Y - FIGURE + g_dip,
            true,
            |ctx| {
                ctx.draw_rect(
                    Rect::new(gx - 12.0, GROUND_Y - 44.0, 24.0, 44.0),
                    Color::new(0.45, 0.38, 0.34, 1.0),
                );
                ctx.draw_rect(
                    Rect::new(gx - 8.0, GROUND_Y - 56.0, 16.0, 12.0),
                    Color::new(0.62, 0.50, 0.42, 1.0),
                );
                let (hx, hy) = if g_down {
                    (ANVIL_X + 14.0, GROUND_Y - 36.0)
                } else {
                    (gx - 20.0, GROUND_Y - 68.0)
                };
                // Arm und Stiel bis zum Hammerkopf.
                let grist_arm = if g_down {
                    Rect::new(hx + 6.0, GROUND_Y - 34.0, gx - 12.0 - (hx + 6.0), 4.0)
                } else {
                    Rect::new(gx - 16.0, hy + 4.0, 4.0, GROUND_Y - 34.0 - (hy + 4.0))
                };
                ctx.draw_rect(grist_arm, Color::new(0.55, 0.45, 0.38, 1.0));
                ctx.draw_rect(
                    Rect::new(hx, hy, 12.0, 8.0),
                    Color::new(0.25, 0.25, 0.28, 1.0),
                );
            },
        );

        // --- Amboss mit glühendem Werkstück, heller je weiter das Schmieden ist ---
        sprite_or(
            ctx,
            "amboss/amboss",
            ANVIL_X - 28.0,
            GROUND_Y - 46.0,
            false,
            |ctx| {
                ctx.draw_rect(
                    Rect::new(ANVIL_X - 30.0, GROUND_Y - 26.0, 60.0, 10.0),
                    Color::new(0.45, 0.45, 0.5, 1.0),
                );
                ctx.draw_rect(
                    Rect::new(ANVIL_X - 12.0, GROUND_Y - 16.0, 24.0, 16.0),
                    Color::new(0.35, 0.35, 0.4, 1.0),
                );
            },
        );
        let stage = self.pattern.min(WORKPIECE.len() - 1);
        sprite_or(
            ctx,
            WORKPIECE[stage],
            ANVIL_X - 11.0,
            GROUND_Y - 46.0,
            false,
            |ctx| {
                let heat = 0.4 + 0.2 * stage as f32;
                ctx.draw_rect(
                    Rect::new(ANVIL_X - 10.0, GROUND_Y - 30.0, 20.0, 4.0),
                    Color::new(1.0, heat, 0.2, 1.0),
                );
            },
        );

        // --- Amigo mit Kupferarm ---
        let ax = AMIGO_X;
        let a_dip = if a_down { STRIKE_DIP } else { 0.0 };
        let before = ctx.sprites.len();
        ctx.draw_frame(
            "amigo",
            0,
            RenderVec2::new(ax - FIGURE / 2.0, GROUND_Y - FIGURE + a_dip),
        );
        let amigo_sprite = ctx.sprites.len() > before;
        if !amigo_sprite {
            ctx.draw_rect(
                Rect::new(ax - 6.0, GROUND_Y - 22.0, 12.0, 22.0),
                Color::new(0.9, 0.85, 0.7, 1.0),
            );
        }
        // Der Arm schlägt: waagerecht zum Amboss, sonst erhoben. Mit Sprite
        // nur der Schlag selbst, der Arm in Ruhe ist Teil der Figur.
        if a_down {
            ctx.draw_rect(
                Rect::new(ax + 8.0, GROUND_Y - 38.0, ANVIL_X - 26.0 - (ax + 8.0), 4.0),
                Color::new(0.55, 0.20, 0.07, 1.0),
            );
        } else if !amigo_sprite {
            ctx.draw_rect(
                Rect::new(ax + 6.0, GROUND_Y - 44.0, 5.0, 26.0),
                Color::new(0.85, 0.5, 0.25, 1.0),
            );
        }

        // Funken beim Aufschlag
        if g_down || a_down {
            for i in 0..6 {
                let f = i as f32;
                ctx.draw_rect(
                    Rect::new(
                        ANVIL_X - 14.0 + f * 5.0,
                        GROUND_Y - 52.0 - (f % 3.0) * 6.0,
                        2.0,
                        2.0,
                    ),
                    Color::new(1.0, 0.8, 0.3, 1.0),
                );
            }
        }

        draw_hud(ctx, player, "Amboss", &Genre::FarmingCrafting, locale);

        match self.phase {
            Phase::Intro(line) => {
                ctx.draw_rect(
                    Rect::new(60.0, 76.0, 360.0, 58.0),
                    Color::new(0.05, 0.03, 0.02, 0.85),
                );
                let text = locale.get(INTRO_KEYS[line.min(INTRO_LINES - 1)]);
                for (i, row) in intro_lines(&text).iter().take(INTRO_MAX_LINES).enumerate() {
                    ctx.draw_text(
                        row,
                        70.0,
                        86.0 + i as f32 * 12.0,
                        Color::new(0.95, 0.85, 0.7, 1.0),
                    );
                }
                ctx.draw_text(
                    &locale.get("amboss_continue"),
                    70.0,
                    116.0,
                    Color::new(0.6, 0.55, 0.5, 1.0),
                );
            }
            Phase::Forging => self.draw_metronome(ctx, locale),
        }

        if let Some((j, _)) = self.judge {
            let (key, c) = match j {
                Judgement::Perfect => ("amboss_perfect", Color::new(1.0, 0.85, 0.3, 1.0)),
                Judgement::Good => ("amboss_good", Color::new(0.6, 0.9, 0.5, 1.0)),
                Judgement::Miss => ("amboss_miss", Color::new(0.9, 0.35, 0.3, 1.0)),
            };
            ctx.draw_text(&locale.get(key), AMIGO_X - 20.0, GROUND_Y - 80.0, c);
        }

        ctx.draw_text(
            &locale.get("amboss_controls"),
            crate::HINT_X,
            crate::HINT_Y,
            Color::new(0.55, 0.5, 0.45, 0.8),
        );
    }

    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        Some((AMIGO_X - 26.0, GROUND_Y - 48.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Welt direkt nach der Einführung, Tick 0 des Einzähl-Takts.
    fn forging() -> AmbossWorld {
        let mut w = AmbossWorld::new();
        let mut p = PlayerData::default();
        for _ in 0..INTRO_LINES {
            w.step(true, &mut p);
        }
        assert_eq!(w.phase, Phase::Forging);
        assert_eq!(w.t, 0);
        w
    }

    /// Läuft bis Tick `until` (exklusiv); schlägt in den Ticks aus `strikes`.
    fn run_until(
        w: &mut AmbossWorld,
        p: &mut PlayerData,
        until: u32,
        strikes: &[u32],
    ) -> Option<WorldAction> {
        while w.t < until {
            let a = w.step(strikes.contains(&w.t), p);
            if a != WorldAction::Continue {
                return Some(a);
            }
        }
        None
    }

    // --- AC-02 ---------------------------------------------------------------

    #[test]
    fn ac02_intro_advances_per_strike_then_counts_in() {
        let mut w = AmbossWorld::new();
        let mut p = PlayerData::default();
        w.step(false, &mut p);
        assert_eq!(w.phase, Phase::Intro(0), "ohne Taste keine neue Zeile");
        w.step(true, &mut p);
        assert_eq!(w.phase, Phase::Intro(1));
        w.step(true, &mut p);
        assert_eq!(w.phase, Phase::Intro(2));
        w.step(true, &mut p);
        assert_eq!(w.phase, Phase::Forging);
        assert_eq!(w.current_bar(), Bar::CountIn);

        // Im Einzähl-Takt schlägt Grist nicht, Schläge haben keine Wirkung.
        let mut w = forging();
        for t in 0..BAR_TICKS {
            w.step(t % 5 == 0, &mut p);
            assert_eq!(w.grist_swing, 0, "Grist schlägt nicht beim Einzählen");
        }
        assert!(w.judge.is_none() && !w.missed);
        assert_eq!(w.current_bar(), Bar::Call, "danach folgt der Ruf");
    }

    // --- AC-03 / AC-04 -------------------------------------------------------

    #[test]
    fn ac03_bar_sequence_without_gaps() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let mut seen = Vec::new();
        for _ in 0..(BAR_TICKS * 7) {
            if seen.last() != Some(&w.current_bar()) {
                seen.push(w.current_bar());
                assert_eq!(w.t % BAR_TICKS, 0, "Taktwechsel nur auf Taktgrenzen");
            }
            w.step(false, &mut p);
        }
        use Bar::*;
        assert_eq!(
            seen,
            vec![CountIn, Call, Answer, Result, Call, Answer, Result]
        );
    }

    #[test]
    fn ac04_grist_strikes_on_pattern_steps_and_player_is_ignored_outside_window() {
        let mut w = forging();
        let mut p = PlayerData::default();
        run_until(&mut w, &mut p, BAR_TICKS, &[]);
        let mut grist_steps = Vec::new();
        for _ in 0..BAR_TICKS {
            let before = w.t;
            // Schläge des Spielers im Ruf außerhalb des Fensters: wirkungslos.
            let strike = before < 2 * BAR_TICKS - GOOD_TICKS;
            w.step(strike, &mut p);
            if w.grist_swing > 0 && (before - BAR_TICKS).is_multiple_of(STEP_TICKS) {
                grist_steps.push((before - BAR_TICKS) / STEP_TICKS);
            }
        }
        assert_eq!(grist_steps, PATTERNS[0].1.to_vec());
        assert!(!w.missed && w.judge.is_none(), "Ruf-Schläge zählen nicht");
    }

    // --- AC-05 / AC-06 -------------------------------------------------------

    #[test]
    fn ac05_judgement_by_distance() {
        let cases = [
            (0i32, Some(Judgement::Perfect)),
            (4, Some(Judgement::Perfect)),
            (-4, Some(Judgement::Perfect)),
            (5, Some(Judgement::Good)),
            (-8, Some(Judgement::Good)),
            (8, Some(Judgement::Good)),
            (9, Some(Judgement::Miss)),
        ];
        for (off, expect) in cases {
            let mut w = forging();
            let mut p = PlayerData::default();
            // Zweiter Antwort-Zeitpunkt (Schritt 2), damit ±9 im Fenster liegt.
            let target = w.answer_start() + 2 * STEP_TICKS;
            let at = (target as i32 + off) as u32;
            run_until(&mut w, &mut p, at + 1, &[at]);
            assert_eq!(w.judge.map(|j| j.0), expect, "Abstand {off}");
        }
    }

    #[test]
    fn ac05_miss_does_not_consume_and_double_strike_is_miss() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let a = w.answer_start();
        // Daneben 9 Ticks vor Schritt 2 (zweiter Antwort-Zeitpunkt), danach
        // Schritt 2 perfekt: Das Daneben hat ihn nicht verbraucht.
        let s2 = a + 2 * STEP_TICKS;
        run_until(&mut w, &mut p, s2 + 1, &[s2 - 9, s2]);
        assert!(w.missed);
        assert_eq!(w.judge.map(|j| j.0), Some(Judgement::Perfect));
        assert!(w.hit[1], "Daneben hat den Zeitpunkt nicht verbraucht");

        // Zweiter Schlag auf denselben Zeitpunkt: Daneben.
        let mut w = forging();
        let a = w.answer_start();
        run_until(&mut w, &mut p, a + 3, &[a, a + 2]);
        assert!(w.hit[0]);
        assert_eq!(w.judge.map(|j| j.0), Some(Judgement::Miss));
        assert!(w.missed);
    }

    #[test]
    fn ac06_window_starts_eight_ticks_before_answer() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let a = w.answer_start();
        run_until(&mut w, &mut p, a - GOOD_TICKS + 1, &[a - GOOD_TICKS]);
        assert_eq!(w.judge.map(|j| j.0), Some(Judgement::Good));

        let mut w = forging();
        run_until(&mut w, &mut p, a - GOOD_TICKS, &[a - GOOD_TICKS - 1]);
        assert!(
            w.judge.is_none() && !w.missed,
            "9 Ticks davor: keine Wirkung"
        );
        assert!(!w.in_window(a - GOOD_TICKS - 1));
        assert!(w.in_window(a - GOOD_TICKS));
        assert!(w.in_window(a + BAR_TICKS - GOOD_TICKS - 1));
        assert!(!w.in_window(a + BAR_TICKS - GOOD_TICKS));
    }

    // --- AC-07 / AC-08 / AC-09 / AC-12 ---------------------------------------

    /// Perfekte Schläge für das aktuelle Muster des Versuchs ab `attempt`.
    fn perfect_strikes(pattern: usize, attempt_start: u32) -> Vec<u32> {
        PATTERNS[pattern]
            .1
            .iter()
            .map(|s| attempt_start + BAR_TICKS + s * STEP_TICKS)
            .collect()
    }

    #[test]
    fn ac07_success_moves_to_next_pattern_after_result_bar() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let start = w.attempt_start;
        let strikes = perfect_strikes(0, start);
        run_until(&mut w, &mut p, start + 2 * BAR_TICKS, &strikes);
        assert_eq!(w.pattern, 1);
        assert_eq!(w.last_success, Some(true));
        assert_eq!(w.retries, 0);
        assert_eq!(
            w.attempt_start,
            start + 3 * BAR_TICKS,
            "nach dem Ergebnis-Takt"
        );
        assert_eq!(w.hit.len(), PATTERNS[1].1.len());
    }

    #[test]
    fn ac08_failed_answer_repeats_pattern_and_counts_retry() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let start = w.attempt_start;
        let mut strikes = perfect_strikes(0, start);
        strikes.pop(); // letzten Schlag auslassen
        let ended = run_until(&mut w, &mut p, start + 3 * BAR_TICKS, &strikes);
        assert!(ended.is_none(), "Welt bricht nicht ab");
        assert_eq!(w.pattern, 0);
        assert_eq!(w.retries, 1);
        assert_eq!(w.last_success, Some(false));
        assert_eq!(
            w.current_bar(),
            Bar::Call,
            "Grist ruft dasselbe Muster erneut"
        );

        // Alle getroffen, aber ein zusätzliches Daneben: ebenfalls Wiederholung.
        let mut w = forging();
        let start = w.attempt_start;
        let mut strikes = perfect_strikes(0, start);
        strikes.push(start + BAR_TICKS + 7 * STEP_TICKS);
        run_until(&mut w, &mut p, start + 3 * BAR_TICKS, &strikes);
        assert_eq!((w.pattern, w.retries), (0, 1));
    }

    #[test]
    fn ac09_ac12_perfect_player_completes_with_three_stars() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let mut result = None;
        for _ in 0..3 {
            let start = w.attempt_start;
            let strikes = perfect_strikes(w.pattern, start);
            result = run_until(&mut w, &mut p, start + 3 * BAR_TICKS, &strikes);
            if result.is_some() {
                break;
            }
        }
        assert_eq!(result, Some(WorldAction::Complete { stars: 3 }));
        assert_eq!(w.retries, 0);
    }

    #[test]
    fn ac09_stars_by_retries() {
        for (retries, stars) in [(0, 3), (1, 2), (2, 2), (3, 1), (9, 1)] {
            let mut w = forging();
            w.retries = retries;
            assert_eq!(w.stars(), stars, "{retries} Wiederholungen");
        }
    }

    #[test]
    fn ac12_silent_player_never_completes_one_retry_per_answer() {
        let mut w = forging();
        let mut p = PlayerData::default();
        let attempts = 5;
        let end = BAR_TICKS + attempts * 3 * BAR_TICKS;
        assert!(run_until(&mut w, &mut p, end, &[]).is_none());
        assert_eq!(w.retries, attempts);
        assert_eq!(w.pattern, 0);
    }

    // --- AC-10 (Belohnung in der Welt; Flag/Loom im Integrationstest) --------

    fn complete(p: &mut PlayerData) -> Option<WorldAction> {
        let mut w = forging();
        for _ in 0..3 {
            let start = w.attempt_start;
            let strikes = perfect_strikes(w.pattern, start);
            if let Some(a) = run_until(&mut w, p, start + 3 * BAR_TICKS, &strikes) {
                return Some(a);
            }
        }
        None
    }

    /// Wer die fertige Welt weiter tickt (Aufzeichnung, Test), bekommt wieder
    /// den Abschluss. Vorher stand `pattern` hinter dem letzten Muster, und
    /// ein Schlag griff hinter das Ende von `PATTERNS`.
    #[test]
    fn a_finished_world_keeps_answering_complete() {
        let mut p = PlayerData::default();
        let mut w = forging();
        let mut done = None;
        for _ in 0..3 {
            let start = w.attempt_start;
            let strikes = perfect_strikes(w.pattern, start);
            done = run_until(&mut w, &mut p, start + 3 * BAR_TICKS, &strikes);
        }
        let done = done.expect("drei Muster geschafft");
        for strike in [true, false, true] {
            assert_eq!(w.step(strike, &mut p), done);
        }
        assert_eq!(p.inventory.count("iron_bloom"), 1);
    }

    #[test]
    fn ac10_iron_bloom_only_on_first_completion() {
        let mut p = PlayerData::default();
        assert!(complete(&mut p).is_some());
        assert_eq!(p.inventory.count("iron_bloom"), 1);

        p.worlds_completed.insert("amboss".into());
        p.inventory.remove("iron_bloom", 1);
        assert!(complete(&mut p).is_some());
        assert_eq!(p.inventory.count("iron_bloom"), 0);
    }

    // --- Anzeige nach der Auswertung ------------------------------------------

    /// Zwischen Auswertung (letzter Fenster-Tick) und nächstem Ruf zeigt die
    /// Anzeige das ausgewertete Muster mit seinen Treffern – nicht schon den
    /// nächsten Versuch.
    #[test]
    fn display_keeps_evaluated_attempt_until_next_call() {
        // Misslungen: Treffer bleiben sichtbar.
        let mut w = forging();
        let mut p = PlayerData::default();
        let start = w.attempt_start;
        let mut strikes = perfect_strikes(0, start);
        strikes.pop();
        let after_eval = start + 2 * BAR_TICKS - GOOD_TICKS + 1;
        run_until(&mut w, &mut p, after_eval, &strikes);
        assert_eq!(w.current_bar(), Bar::Answer);
        assert_eq!(w.shown(), (0, &[true, true, true, false][..]));
        run_until(&mut w, &mut p, start + 2 * BAR_TICKS + 10, &[]);
        assert_eq!(w.current_bar(), Bar::Result);
        assert_eq!(w.shown(), (0, &[true, true, true, false][..]));

        // Geschmiedet: im Ergebnis-Takt noch das alte Muster, im Ruf das neue.
        let mut w = forging();
        let strikes = perfect_strikes(0, start);
        run_until(&mut w, &mut p, start + 2 * BAR_TICKS + 10, &strikes);
        assert_eq!(w.shown().0, 0);
        run_until(&mut w, &mut p, start + 3 * BAR_TICKS, &[]);
        assert_eq!(w.current_bar(), Bar::Call);
        assert_eq!(w.shown(), (1, &[false; 5][..]));
    }

    /// Regression aus der Fenster-Prüfung: Grists erste Zeile lief rechts aus
    /// dem Kasten. Jede Einführungszeile passt umbrochen in zwei Zeilen.
    #[test]
    fn intro_lines_fit_the_panel_in_both_languages() {
        let mut locale = GameLocale::load_embedded();
        for _ in 0..2 {
            for key in INTRO_KEYS {
                let lines = intro_lines(&locale.get(key));
                assert!(lines.len() <= INTRO_MAX_LINES, "{key}: {lines:?}");
                assert!(lines.iter().all(|l| l.chars().count() <= INTRO_LINE_CHARS));
            }
            locale.toggle_language();
        }
    }

    // --- ADR-002 Schritt 3: Sprites ------------------------------------------

    use amigo_engine::amigo_render::sprite_batcher::SpriteInstance;
    use amigo_engine::amigo_render::texture::TextureId;

    fn tex(name: &str) -> TextureId {
        let i = SPRITES.iter().position(|s| s.0 == name).unwrap_or(99);
        TextureId(200 + i as u32)
    }

    fn ctx_with_sprites() -> GameContext {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        for (name, w, h) in SPRITES {
            ctx.register_sprite_texture(name.to_string(), tex(name), w, h);
        }
        ctx
    }

    fn draw_list(w: &AmbossWorld, ctx: &GameContext) -> Vec<SpriteInstance> {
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

    fn one<'a>(list: &'a [SpriteInstance], name: &str) -> &'a SpriteInstance {
        let hits: Vec<_> = list.iter().filter(|s| s.texture_id == tex(name)).collect();
        assert_eq!(hits.len(), 1, "{name}: {} mal gezeichnet", hits.len());
        hits[0]
    }

    #[test]
    fn ac17_sprites_when_loaded_rectangles_otherwise() {
        let w = forging();
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let bg = one(&list, "amboss/hintergrund");
        assert_eq!((bg.x, bg.y), (crate::VIEW_LEFT, crate::VIEW_TOP));
        assert_eq!((bg.width, bg.height), (crate::SCREEN_W, crate::SCREEN_H));
        one(&list, "amboss/amboss");
        one(&list, "amboss/grist");
        one(&list, "amigo");
        let vents = list
            .iter()
            .filter(|s| {
                s.texture_id == tex("amboss/schlot_an") || s.texture_id == tex("amboss/schlot_aus")
            })
            .count();
        assert_eq!(vents, 3);

        // Ohne geladene Sprites: die Szene aus Rechtecken.
        let bare = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        let rects = draw_list(&w, &bare);
        assert!(rects.iter().all(|s| s.texture_id == TextureId(0)));
        assert!(rects.len() >= 20, "nur {} Rechtecke", rects.len());
    }

    #[test]
    fn ac18_figures_are_64_high_stand_on_the_ground_and_face_each_other() {
        let w = forging();
        let ctx = ctx_with_sprites();
        let list = draw_list(&w, &ctx);
        let amigo = one(&list, "amigo");
        let grist = one(&list, "amboss/grist");
        let anvil = one(&list, "amboss/amboss");
        for f in [amigo, grist] {
            assert_eq!((f.width, f.height), (64.0, 64.0));
            assert_eq!(f.y + f.height, GROUND_Y, "Füße auf der Bodenlinie");
        }
        assert_eq!(anvil.y + anvil.height, GROUND_Y);
        assert!(grist.flip_x && !amigo.flip_x, "Grist ist gespiegelt");
        let mid = |s: &SpriteInstance| s.x + s.width / 2.0;
        assert!(mid(amigo) < mid(anvil) && mid(anvil) < mid(grist));
    }

    #[test]
    fn ac19_striking_figure_dips_and_workpiece_follows_the_pattern() {
        let ctx = ctx_with_sprites();
        let mut w = forging();
        let rest = draw_list(&w, &ctx);
        let (amigo_y, grist_y) = (one(&rest, "amigo").y, one(&rest, "amboss/grist").y);
        one(&rest, "amboss/werkstueck_0");

        w.grist_swing = SWING_TICKS;
        let list = draw_list(&w, &ctx);
        assert_eq!(one(&list, "amboss/grist").y, grist_y + STRIKE_DIP);
        assert_eq!(one(&list, "amigo").y, amigo_y);

        w.grist_swing = 0;
        w.amigo_swing = SWING_TICKS;
        let list = draw_list(&w, &ctx);
        assert_eq!(one(&list, "amigo").y, amigo_y + STRIKE_DIP);
        assert_eq!(one(&list, "amboss/grist").y, grist_y);

        for (pattern, (_, steps)) in PATTERNS.iter().enumerate() {
            w.pattern = pattern;
            w.hit = vec![false; steps.len()];
            let list = draw_list(&w, &ctx);
            one(&list, &format!("amboss/werkstueck_{pattern}"));
        }
    }

    // --- AC-11 ---------------------------------------------------------------

    #[test]
    fn ac11_patterns_get_harder() {
        for pair in PATTERNS.windows(2) {
            assert!(pair[1].1.len() > pair[0].1.len(), "mehr Schläge");
        }
        assert!(
            PATTERNS
                .iter()
                .any(|(_, steps)| steps.windows(2).any(|s| s[1] == s[0] + 1)),
            "mindestens ein Achtel-Paar"
        );
        for (_, steps) in PATTERNS {
            assert!(steps.iter().all(|s| *s < STEPS_PER_BAR));
            assert!(steps.windows(2).all(|s| s[0] < s[1]), "aufsteigend");
        }
    }

    // --- AC-14 ----------------------------------------------------------------

    /// Keys, die nicht als String-Literal im Locale-Aufruf stehen und deshalb
    /// der Scanner in tests/consistency.rs nicht findet.
    #[test]
    fn ac14_indirect_locale_keys_exist_in_both_languages() {
        let de = include_str!("../../../../assets/locale/de.ron");
        let en = include_str!("../../../../assets/locale/en.ron");
        let mut keys: Vec<&str> = INTRO_KEYS.to_vec();
        keys.extend(PATTERNS.iter().map(|(k, _)| *k));
        keys.extend([
            "amboss_perfect",
            "amboss_good",
            "amboss_miss",
            "amboss_count_in",
            "amboss_call",
            "amboss_answer",
            "amboss_success",
            "amboss_retry",
        ]);
        for k in keys {
            let needle = format!("\"{k}\":");
            assert!(de.contains(&needle), "{k} fehlt in de.ron");
            assert!(en.contains(&needle), "{k} fehlt in en.ron");
        }
    }

    #[test]
    fn ac14_bessi_has_a_position() {
        assert!(AmbossWorld::new()
            .companion_pos(&PlayerData::default())
            .is_some());
    }
}
