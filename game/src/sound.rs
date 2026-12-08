//! Erster Ton des Spiels (Spec `ton`): ein kleiner Synthesizer, der beim
//! Start jeden Effekt und die Weberin-Melodie als WAV im Speicher erzeugt
//! und der Engine übergibt. Es gibt keine Audiodateien im Repository.
//!
//! Der Ton ist Darstellung, kein Spielzustand: Er steht in keinem Hash, und
//! `f32::sin` darf hier rechnen.

use std::f32::consts::TAU;
use std::sync::{Arc, OnceLock};

use amigo_engine::prelude::*;

/// Abtastrate aller erzeugten Töne.
pub const SAMPLE_RATE: u32 = 44_100;
/// Höchste Spitze eines Tons (−1,4 dBFS, unter der Grenze von −1 dBFS).
pub const PEAK: f32 = 0.85;
/// Name der Weberin-Melodie in der Engine.
pub const MUSIC: &str = "music/weberin";
/// Tempo der Melodie.
pub const MELODY_BPM: f32 = 70.0;
/// Länge der Melodie in Schlägen (acht Takte in 4/4).
pub const MELODY_BEATS: f32 = 32.0;

const MUSIC_FADE_IN: f32 = 1.0;
const MUSIC_FADE_OUT: f32 = 0.6;

/// Ein Effekt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// Auswahl bewegt (Loom, Journal, Inventar, Einstellungen).
    Move,
    Confirm,
    Back,
    Pause,
    /// Ein Hinweis (Toast) erscheint.
    Notice,
    /// Welt geschafft.
    Complete,
    /// Thread-Sense: das Zurückspulen beginnt.
    Rewind,
    /// Kippfels: Schwerkraft umgekehrt.
    Flip,
    /// Kippfels: an einen Anker geklinkt.
    Latch,
    /// Kippfels: Memento oder Kristall eingesammelt.
    Pickup,
    /// Kippfels: Sturz, zurück zum Wegpunkt.
    Fall,
    /// Amboss: Hammerschlag.
    Strike,
    /// Kabinett: Schnitt.
    Cut,
}

impl Cue {
    pub const ALL: [Cue; 13] = [
        Cue::Move,
        Cue::Confirm,
        Cue::Back,
        Cue::Pause,
        Cue::Notice,
        Cue::Complete,
        Cue::Rewind,
        Cue::Flip,
        Cue::Latch,
        Cue::Pickup,
        Cue::Fall,
        Cue::Strike,
        Cue::Cut,
    ];

    /// Der Name, unter dem der Effekt in der Engine geladen ist.
    pub fn name(self) -> &'static str {
        match self {
            Cue::Move => "sfx/ui_move",
            Cue::Confirm => "sfx/ui_confirm",
            Cue::Back => "sfx/ui_back",
            Cue::Pause => "sfx/ui_pause",
            Cue::Notice => "sfx/notice",
            Cue::Complete => "sfx/world_complete",
            Cue::Rewind => "sfx/rewind",
            Cue::Flip => "sfx/kippfels_flip",
            Cue::Latch => "sfx/kippfels_latch",
            Cue::Pickup => "sfx/kippfels_pickup",
            Cue::Fall => "sfx/kippfels_fall",
            Cue::Strike => "sfx/amboss_strike",
            Cue::Cut => "sfx/kabinett_cut",
        }
    }
}

/// Eine Note der Melodie: MIDI-Tonhöhe, Beginn und Dauer in Schlägen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub midi: u8,
    pub start: f32,
    pub beats: f32,
}

const fn note(midi: u8, start: f32, beats: f32) -> Note {
    Note { midi, start, beats }
}

/// Die Weberin-Melodie (`docs/audio/README.md`): acht Takte, G-Dur.
pub const WEBERIN: [Note; 27] = [
    // Takt 1: d' h' a' g'
    note(62, 0.0, 1.0),
    note(71, 1.0, 1.0),
    note(69, 2.0, 1.0),
    note(67, 3.0, 1.0),
    // Takt 2: e' g' a' h'
    note(64, 4.0, 1.0),
    note(67, 5.0, 1.0),
    note(69, 6.0, 1.0),
    note(71, 7.0, 1.0),
    // Takt 3: c'' h' a' g'
    note(72, 8.0, 1.0),
    note(71, 9.0, 1.0),
    note(69, 10.0, 1.0),
    note(67, 11.0, 1.0),
    // Takt 4: a' (ganze Note)
    note(69, 12.0, 4.0),
    // Takt 5: d' h' a' g'
    note(62, 16.0, 1.0),
    note(71, 17.0, 1.0),
    note(69, 18.0, 1.0),
    note(67, 19.0, 1.0),
    // Takt 6: fis' g' a' h'
    note(66, 20.0, 1.0),
    note(67, 21.0, 1.0),
    note(69, 22.0, 1.0),
    note(71, 23.0, 1.0),
    // Takt 7: c'' es'' d'' b' (die traurige Wendung)
    note(72, 24.0, 1.0),
    note(75, 25.0, 1.0),
    note(74, 26.0, 1.0),
    note(70, 27.0, 1.0),
    // Takt 8: a' g' (je eine halbe Note)
    note(69, 28.0, 2.0),
    note(67, 30.0, 2.0),
];

/// Die Begleitung: Dreiklang (MIDI) je Abschnitt, Beginn und Dauer in
/// Schlägen. G | e | C – D | Dsus4 – D | G | H7 – e | c | D7 – G.
const CHORDS: [([u8; 3], f32, f32); 12] = [
    ([43, 50, 59], 0.0, 4.0),
    ([40, 47, 55], 4.0, 4.0),
    ([48, 52, 55], 8.0, 2.0),
    ([50, 54, 57], 10.0, 2.0),
    ([50, 55, 57], 12.0, 2.0),
    ([50, 54, 57], 14.0, 2.0),
    ([43, 50, 59], 16.0, 4.0),
    ([47, 51, 57], 20.0, 2.0),
    ([40, 47, 55], 22.0, 2.0),
    ([48, 51, 55], 24.0, 4.0),
    ([50, 54, 60], 28.0, 2.0),
    ([43, 50, 59], 30.0, 2.0),
];

/// Frequenz einer MIDI-Tonhöhe (a' = 69 = 440 Hz).
pub fn midi_hz(midi: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(midi) - 69.0) / 12.0)
}

/// Ein Ton im Bau: Abtastwerte, in die Bausteine hineinaddieren.
struct Buffer {
    samples: Vec<f32>,
    /// Zustand des Rauschgenerators (fester Start: jeder Lauf klingt gleich).
    noise: u32,
}

impl Buffer {
    fn new(seconds: f32) -> Self {
        Self {
            samples: vec![0.0; (seconds * SAMPLE_RATE as f32) as usize],
            noise: 0x2545_F491,
        }
    }

    /// Ein Sinuston ab `start` für `dur` Sekunden, der von `f0` nach `f1`
    /// gleitet und mit `decay` abklingt. 2 ms Anstieg, 5 ms Auslauf.
    fn tone(&mut self, start: f32, dur: f32, f0: f32, f1: f32, gain: f32, decay: f32) {
        let rate = SAMPLE_RATE as f32;
        let first = (start * rate) as usize;
        let count = (dur * rate) as usize;
        let mut phase = 0.0f32;
        for i in 0..count {
            let Some(slot) = self.samples.get_mut(first + i) else {
                break;
            };
            let t = i as f32 / rate;
            let freq = f0 + (f1 - f0) * (t / dur);
            phase = (phase + TAU * freq / rate) % TAU;
            *slot += phase.sin() * gain * envelope(t, dur, decay);
        }
    }

    /// Rauschen ab `start` für `dur` Sekunden, abklingend.
    fn hiss(&mut self, start: f32, dur: f32, gain: f32, decay: f32) {
        let rate = SAMPLE_RATE as f32;
        let first = (start * rate) as usize;
        let count = (dur * rate) as usize;
        for i in 0..count {
            // xorshift32
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let white = (self.noise as f32 / u32::MAX as f32) * 2.0 - 1.0;
            let Some(slot) = self.samples.get_mut(first + i) else {
                break;
            };
            let t = i as f32 / rate;
            *slot += white * gain * envelope(t, dur, decay);
        }
    }

    /// Bringt die Spitze auf `level` (höchstens [`PEAK`]).
    fn finish(mut self, level: f32) -> Vec<f32> {
        normalize(&mut self.samples, level.min(PEAK));
        self.samples
    }
}

fn envelope(t: f32, dur: f32, decay: f32) -> f32 {
    let attack = (t / 0.002).min(1.0);
    let release = ((dur - t) / 0.005).clamp(0.0, 1.0);
    attack * release * (-decay * t).exp()
}

fn normalize(samples: &mut [f32], level: f32) {
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.0 {
        let scale = level / peak;
        for s in samples.iter_mut() {
            *s *= scale;
        }
    }
}

/// Die Abtastwerte eines Effekts (−1 bis 1, Mono, [`SAMPLE_RATE`]).
pub fn samples_of(cue: Cue) -> Vec<f32> {
    match cue {
        Cue::Move => {
            let mut b = Buffer::new(0.05);
            b.tone(0.0, 0.05, 880.0, 880.0, 1.0, 60.0);
            b.finish(0.3)
        }
        Cue::Confirm => {
            let mut b = Buffer::new(0.22);
            b.tone(0.0, 0.09, 784.0, 784.0, 1.0, 25.0);
            b.tone(0.07, 0.15, 1175.0, 1175.0, 1.0, 18.0);
            b.finish(0.45)
        }
        Cue::Back => {
            let mut b = Buffer::new(0.2);
            b.tone(0.0, 0.08, 1175.0, 1175.0, 1.0, 25.0);
            b.tone(0.06, 0.14, 784.0, 740.0, 1.0, 20.0);
            b.finish(0.4)
        }
        Cue::Pause => {
            let mut b = Buffer::new(0.3);
            b.tone(0.0, 0.14, 392.0, 392.0, 1.0, 12.0);
            b.tone(0.12, 0.18, 294.0, 294.0, 1.0, 10.0);
            b.finish(0.4)
        }
        Cue::Notice => {
            let mut b = Buffer::new(0.34);
            b.tone(0.0, 0.16, 784.0, 784.0, 1.0, 16.0);
            b.tone(0.07, 0.16, 988.0, 988.0, 1.0, 16.0);
            b.tone(0.14, 0.2, 1175.0, 1175.0, 1.0, 12.0);
            b.finish(0.45)
        }
        Cue::Complete => {
            // Der Anfang der Weberin-Melodie, eine Oktave höher, dann G-Dur.
            let mut b = Buffer::new(0.95);
            for (i, midi) in [74u8, 83, 81, 79].into_iter().enumerate() {
                let hz = midi_hz(midi);
                b.tone(i as f32 * 0.11, 0.3, hz, hz, 1.0, 9.0);
            }
            for midi in [67u8, 71, 74] {
                let hz = midi_hz(midi);
                b.tone(0.44, 0.5, hz, hz, 0.6, 5.0);
            }
            b.finish(0.6)
        }
        Cue::Rewind => {
            let mut b = Buffer::new(0.36);
            b.tone(0.0, 0.36, 900.0, 250.0, 1.0, 4.0);
            b.tone(0.0, 0.36, 1350.0, 375.0, 0.4, 6.0);
            b.finish(0.4)
        }
        Cue::Flip => {
            let mut b = Buffer::new(0.18);
            b.tone(0.0, 0.18, 220.0, 660.0, 1.0, 8.0);
            b.finish(0.45)
        }
        Cue::Latch => {
            let mut b = Buffer::new(0.08);
            b.tone(0.0, 0.04, 1400.0, 1400.0, 1.0, 90.0);
            b.tone(0.03, 0.05, 2100.0, 2100.0, 0.7, 70.0);
            b.finish(0.4)
        }
        Cue::Pickup => {
            let mut b = Buffer::new(0.24);
            b.tone(0.0, 0.12, 1319.0, 1319.0, 1.0, 20.0);
            b.tone(0.06, 0.18, 1760.0, 1760.0, 1.0, 14.0);
            b.finish(0.45)
        }
        Cue::Fall => {
            let mut b = Buffer::new(0.42);
            b.tone(0.0, 0.42, 420.0, 70.0, 1.0, 3.0);
            b.finish(0.5)
        }
        Cue::Strike => {
            // Metall: Teiltöne, die nicht in der Obertonreihe liegen.
            let mut b = Buffer::new(0.6);
            for (ratio, gain, decay) in [
                (1.0, 1.0, 7.0),
                (2.76, 0.6, 10.0),
                (5.4, 0.35, 15.0),
                (8.93, 0.2, 22.0),
            ] {
                b.tone(0.0, 0.6, 523.0 * ratio, 523.0 * ratio, gain, decay);
            }
            b.hiss(0.0, 0.02, 0.8, 150.0);
            b.finish(0.6)
        }
        Cue::Cut => {
            let mut b = Buffer::new(0.14);
            b.hiss(0.0, 0.14, 1.0, 28.0);
            b.tone(0.0, 0.12, 1800.0, 600.0, 0.5, 20.0);
            b.finish(0.4)
        }
    }
}

/// Die Abtastwerte der Melodie: genau 32 Schläge, als Schleife gerechnet
/// (was über das Ende hinaus klingt, läuft in den Anfang).
pub fn melody_samples() -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    let beat = 60.0 / MELODY_BPM;
    let total = (MELODY_BEATS * beat * rate).round() as usize;
    let mut out = vec![0.0f32; total];

    // Melodie: gezupfte Saite, vier Teiltöne, die höheren klingen schneller ab.
    for n in WEBERIN {
        let first = (n.start * beat * rate) as usize;
        let ring = ((n.beats * beat + 1.6) * rate) as usize;
        let hz = midi_hz(n.midi);
        for i in 0..ring {
            let t = i as f32 / rate;
            let attack = (t / 0.004).min(1.0);
            let mut v = 0.0;
            for k in 1..=4u8 {
                let k = f32::from(k);
                v += (TAU * hz * k * t).sin() / k * (-t * (1.0 + 1.1 * k)).exp();
            }
            out[(first + i) % total] += v * attack * 0.5;
        }
    }

    // Begleitung: leiser Dreiklang aus Sinustönen, weich ein- und ausgeblendet.
    for (chord, start, beats) in CHORDS {
        let first = (start * beat * rate) as usize;
        let dur = beats * beat + 0.4;
        let count = (dur * rate) as usize;
        for midi in chord {
            let hz = midi_hz(midi);
            for i in 0..count {
                let t = i as f32 / rate;
                let fade = (t / 0.3).min(1.0) * ((dur - t) / 0.4).clamp(0.0, 1.0);
                out[(first + i) % total] += (TAU * hz * t).sin() * fade * 0.07;
            }
        }
    }

    normalize(&mut out, 0.7);
    out
}

/// Verpackt Abtastwerte als WAV: Mono, 16 Bit, [`SAMPLE_RATE`].
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Ein erzeugter Ton: sein Name in der Engine und seine WAV-Bytes.
pub type Sound = (&'static str, Arc<[u8]>);

/// Alle Töne des Spiels als WAV, je Prozess einmal gerechnet.
pub fn sounds() -> &'static [Sound] {
    static SOUNDS: OnceLock<Vec<Sound>> = OnceLock::new();
    SOUNDS.get_or_init(|| {
        let mut all: Vec<Sound> = Cue::ALL
            .into_iter()
            .map(|cue| (cue.name(), wav_bytes(&samples_of(cue)).into()))
            .collect();
        all.push((MUSIC, wav_bytes(&melody_samples()).into()));
        all
    })
}

/// Übergibt der Engine alle Töne. Ein Ton, den sie nicht annimmt, wird
/// gemeldet und bleibt stumm.
pub fn load(ctx: &mut GameContext) {
    for (name, bytes) in sounds() {
        if ctx.audio.is_loaded(name) {
            continue;
        }
        if let Err(e) = ctx.audio.load_sound_from_bytes(name, Arc::clone(bytes)) {
            eprintln!("Ton {name} nicht geladen: {e}");
        }
    }
}

/// Spielt einen Effekt. Ohne geladene Töne (eine Welt ohne das Spiel
/// darum) passiert nichts, auch kein Griff nach einem Audiogerät.
pub fn cue(ctx: &mut GameContext, cue: Cue) {
    let name = cue.name();
    if ctx.audio.is_loaded(name) {
        ctx.audio.play_sfx(name);
    }
}

/// Schaltet die Melodie ein (als Schleife auf dem Musik-Kanal) oder aus.
pub fn set_music(ctx: &mut GameContext, on: bool) {
    if !on {
        ctx.audio.stop_music_with(Fade::secs(MUSIC_FADE_OUT));
    } else if ctx.audio.is_loaded(MUSIC) {
        ctx.audio.start_music(MUSIC, Fade::secs(MUSIC_FADE_IN));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcm(wav: &[u8]) -> Vec<i16> {
        wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect()
    }

    /// Leistung von `samples` bei `hz` (Goertzel).
    fn power(samples: &[f32], hz: f32) -> f32 {
        let w = TAU * hz / SAMPLE_RATE as f32;
        let coeff = 2.0 * w.cos();
        let (mut s1, mut s2) = (0.0f32, 0.0f32);
        for x in samples {
            let s0 = x + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        s1 * s1 + s2 * s2 - coeff * s1 * s2
    }

    /// Spec ton AC-01: Jeder Ton ist WAV, Mono, 16 Bit, mit einer Spitze von
    /// höchstens −1 dBFS; jeder Effekt beginnt in den ersten 5 ms und dauert
    /// höchstens eine Sekunde.
    #[test]
    fn ton_ac01_every_sound_is_a_clean_mono_wav() {
        let limit = (10f32.powf(-1.0 / 20.0) * f32::from(i16::MAX)) as i32;
        assert_eq!(sounds().len(), Cue::ALL.len() + 1);
        for (name, wav) in sounds() {
            assert_eq!(&wav[0..4], b"RIFF", "{name}");
            assert_eq!(&wav[8..16], b"WAVEfmt ", "{name}");
            assert_eq!(u16::from_le_bytes([wav[20], wav[21]]), 1, "{name}: PCM");
            assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1, "{name}: Mono");
            assert_eq!(
                u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
                SAMPLE_RATE,
                "{name}"
            );
            assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16, "{name}: Bit");
            let samples = pcm(wav);
            assert_eq!(
                u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize,
                samples.len() * 2,
                "{name}: Länge im Kopf"
            );
            let peak = samples.iter().map(|s| i32::from(*s).abs()).max();
            assert!(peak.is_some_and(|p| p > 3000), "{name} ist hörbar");
            assert!(peak.is_some_and(|p| p <= limit), "{name}: Spitze {peak:?}");
            if *name == MUSIC {
                continue;
            }
            assert!(
                samples.len() <= SAMPLE_RATE as usize,
                "{name} dauert über eine Sekunde"
            );
            let onset = samples.iter().position(|s| s.unsigned_abs() > 300);
            let five_ms = SAMPLE_RATE as usize * 5 / 1000;
            assert!(
                onset.is_some_and(|i| i <= five_ms),
                "{name} beginnt erst bei Abtastwert {onset:?}"
            );
        }
        let names: std::collections::HashSet<_> = sounds().iter().map(|(n, _)| *n).collect();
        assert_eq!(names.len(), sounds().len(), "jeder Name einmal");
    }

    /// Liest die Tonfolge aus der Tabelle in `docs/audio/README.md`:
    /// deutsche Notennamen (h = H, b = B, fis, es), ein Strich je Oktave.
    fn melody_from_readme() -> Vec<Note> {
        let readme = include_str!("../../docs/audio/README.md");
        let mut notes = Vec::new();
        for line in readme.lines() {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let Some(bar) = cells.get(1).and_then(|c| c.parse::<f32>().ok()) else {
                continue;
            };
            let melody = cells[3].split('(').next().unwrap_or("");
            let pitches: Vec<u8> = melody
                .split_whitespace()
                .map(|word| {
                    let name = word.trim_end_matches('\'');
                    let octave = (word.len() - name.len()) as u8;
                    let semitone = match name {
                        "c" => 0,
                        "d" => 2,
                        "es" => 3,
                        "e" => 4,
                        "fis" => 6,
                        "g" => 7,
                        "a" => 9,
                        "b" => 10,
                        "h" => 11,
                        other => panic!("unbekannter Notenname {other}"),
                    };
                    // c' ist das eingestrichene c, MIDI 60.
                    48 + 12 * octave + semitone
                })
                .collect();
            let beats = 4.0 / pitches.len() as f32;
            for (i, midi) in pitches.into_iter().enumerate() {
                notes.push(note(midi, (bar - 1.0) * 4.0 + i as f32 * beats, beats));
            }
        }
        notes
    }

    /// AC-02: Die Melodie trägt die Tonfolge aus `docs/audio/README.md`.
    #[test]
    fn ton_ac02_the_melody_is_the_weberin_melody_of_the_readme() {
        assert_eq!(melody_from_readme(), WEBERIN.to_vec());
    }

    /// AC-02: Genau 32 Schläge bei 70 BPM, jede Note klingt an ihrer Stelle
    /// (stärker als ihre Nachbarn im Halbtonabstand), die Schleife schließt
    /// ohne Sprung.
    #[test]
    fn ton_ac02_the_melody_lasts_32_beats_sounds_its_notes_and_loops() {
        let samples = melody_samples();
        let beat = 60.0 / MELODY_BPM * SAMPLE_RATE as f32;
        assert_eq!(samples.len(), (MELODY_BEATS * beat).round() as usize);
        assert_eq!(samples.len(), 1_209_600);

        for n in WEBERIN {
            let from = (n.start * beat) as usize + 400;
            let window = &samples[from..from + (0.5 * beat) as usize];
            let here = power(window, midi_hz(n.midi));
            for neighbour in [n.midi - 1, n.midi + 1] {
                let there = power(window, midi_hz(neighbour));
                assert!(
                    here > 4.0 * there,
                    "Schlag {}: Ton {} ({here}) gegen {neighbour} ({there})",
                    n.start,
                    n.midi
                );
            }
        }

        let largest_step = samples
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        let seam = (samples[0] - samples[samples.len() - 1]).abs();
        assert!(
            seam <= largest_step,
            "Naht {seam}, größter Schritt sonst {largest_step}"
        );
        let wav = wav_bytes(&samples);
        assert_eq!(pcm(&wav).len(), samples.len());
    }

    /// AC-08: Ohne geladene Töne macht ein Effekt nichts und öffnet kein
    /// Audiogerät.
    #[test]
    fn ton_ac08_a_cue_without_loaded_sounds_does_nothing() {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        for c in Cue::ALL {
            cue(&mut ctx, c);
            assert_eq!(ctx.audio.playing_count(c.name()), 0);
        }
        set_music(&mut ctx, true);
        assert!(ctx.audio.current_music().is_none());
        // Ein geöffnetes Gerät hätte die Engine als Kira-Manager in der Hand.
        // `kira_manager_mut` würde selbst öffnen; geprüft wird deshalb nur,
        // dass nichts spielt und nichts geladen wurde.
        assert!(!ctx.audio.is_loaded(MUSIC));
    }

    /// AC-01: Nach `load` kennt die Engine jeden Ton unter seinem Namen.
    #[test]
    fn ton_ac01_the_engine_accepts_every_generated_sound() {
        let mut ctx = GameContext::new(crate::SCREEN_W, crate::SCREEN_H, "assets");
        ctx.audio = AudioManager::new_silent("assets");
        load(&mut ctx);
        for c in Cue::ALL {
            assert!(ctx.audio.is_loaded(c.name()), "{}", c.name());
            assert_eq!(ctx.audio.sound_sample_rate(c.name()), Some(SAMPLE_RATE));
        }
        assert!(ctx.audio.is_loaded(MUSIC));
        let seconds = ctx.audio.sound_duration(MUSIC).unwrap_or(0.0);
        assert!((seconds - 32.0 * 60.0 / 70.0).abs() < 1e-3, "{seconds} s");

        cue(&mut ctx, Cue::Confirm);
        assert_eq!(ctx.audio.playing_count(Cue::Confirm.name()), 1);
        set_music(&mut ctx, true);
        assert!(ctx.audio.current_music().is_some());
        set_music(&mut ctx, true);
        assert_eq!(ctx.audio.playing_count(MUSIC), 1, "nicht neu gestartet");
        set_music(&mut ctx, false);
        assert!(ctx.audio.current_music().is_none());
    }
}
