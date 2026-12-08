//! Zustands-Hash und Eingabe-Aufzeichnung (Spec `replays`).
//!
//! Die Welten rechnen mit festem Tick und ohne Uhr; gleiche Eingaben müssen
//! deshalb denselben Zustand ergeben. [`StateHash`] macht das prüfbar: ein
//! FNV-1a-Hash (64 Bit) über die Felder, die sich im Spielverlauf ändern.
//! Die Engine nutzt ihn über `Game::state_hash` für ihre eigenen Replays
//! (`amigo run --record` / `--replay`).
//!
//! Der Test-Teil ([`Tape`], [`Recording`], `check_golden`) zeichnet die
//! Eingaben der Referenzspieler auf und spielt sie gegen die hinterlegten
//! Hashes in `game/tests/replays/` wieder ab.

use std::fmt::Debug;

use crate::player::PlayerData;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a über 64 Bit. Eigene Fassung statt des Engine-Hashers, damit ein
/// Engine-Update die hinterlegten Hashes nicht verschiebt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateHash(u64);

impl Default for StateHash {
    fn default() -> Self {
        Self::new()
    }
}

impl StateHash {
    pub fn new() -> Self {
        Self(FNV_OFFSET)
    }

    pub fn bytes(&mut self, data: &[u8]) -> &mut Self {
        for &b in data {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
        self
    }

    pub fn u(&mut self, v: u64) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    pub fn i(&mut self, v: i64) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    pub fn b(&mut self, v: bool) -> &mut Self {
        self.bytes(&[u8::from(v)])
    }

    /// Das Bitmuster, nicht der gerundete Wert: Auch die letzte Stelle zählt.
    pub fn f(&mut self, v: f32) -> &mut Self {
        self.bytes(&v.to_bits().to_le_bytes())
    }

    /// Text mit Länge, damit „ab“ + „c“ nicht wie „a“ + „bc“ hasht.
    pub fn s(&mut self, v: &str) -> &mut Self {
        self.u(v.len() as u64).bytes(v.as_bytes())
    }

    /// Verschachtelte Zustände (Phasen, Listen, Optionen) über ihre
    /// `Debug`-Darstellung: Sie nennt jedes Feld, auch später ergänzte, und
    /// schreibt Kommazahlen eindeutig (kürzeste Form, die denselben Wert
    /// ergibt). Nicht für `HashMap`/`HashSet`: deren Reihenfolge ist zufällig.
    pub fn dbg(&mut self, v: &impl Debug) -> &mut Self {
        self.s(&format!("{v:?}"))
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}

/// Amigos Daten, soweit eine Welt sie verändert: Leben, Gold, Arm,
/// Inventar, Story-Flags, besuchte und abgeschlossene Welten, Sterne.
/// Mengen und Karten gehen sortiert ein. Spielzeit und Journal bleiben
/// draußen (die Spielzeit läuft außerhalb der Welt, das Journal folgt den
/// Flags).
pub fn hash_player(h: &mut StateHash, player: &PlayerData) {
    h.u(u64::from(player.hp))
        .u(u64::from(player.max_hp))
        .u(u64::from(player.gold))
        .u(u64::from(player.total_stars))
        .dbg(&player.arm_state)
        .dbg(&player.current_act);
    let mut items: Vec<(&String, &u32)> = player.inventory.items.iter().collect();
    items.sort();
    h.dbg(&items);
    for set in [
        &player.story_flags,
        &player.worlds_visited,
        &player.worlds_completed,
    ] {
        let mut names: Vec<&String> = set.iter().collect();
        names.sort();
        h.dbg(&names);
    }
    let mut stars: Vec<(&String, &u8)> = player.world_stars.iter().collect();
    stars.sort();
    h.dbg(&stars);
}

#[cfg(test)]
pub(crate) use recording::*;

#[cfg(test)]
mod recording {
    use std::path::PathBuf;

    use serde::de::DeserializeOwned;
    use serde::{Deserialize, Serialize};

    use super::{hash_player, StateHash};
    use crate::player::PlayerData;
    use crate::systems::rewind::{GameRewind, GameSnapshot};
    use crate::worlds::{World, WorldAction};

    /// Abstand der hinterlegten Hashes in Ticks (eine Sekunde).
    pub(crate) const HASH_INTERVAL: u64 = 60;

    /// Wer diese Variable setzt, schreibt die Aufzeichnungen neu:
    /// `THREADWALKER_REPLAY_UPDATE=1 cargo test -p threadwalker replay_`.
    pub(crate) const UPDATE_ENV: &str = "THREADWALKER_REPLAY_UPDATE";

    /// Eine Welt, die sich mit ihrer Tick-Eingabe abspielen lässt.
    pub(crate) trait ReplayWorld: World {
        type Input: Clone + PartialEq + std::fmt::Debug + Serialize + DeserializeOwned;

        fn replay_step(&mut self, input: Self::Input, player: &mut PlayerData) -> WorldAction;
    }

    /// Hash über Welt und Spieler nach einem Tick.
    pub(crate) fn hash_of<W: World>(world: &W, player: &PlayerData) -> u64 {
        let mut h = StateHash::new();
        h.u(world.state_hash().unwrap_or(0));
        hash_player(&mut h, player);
        h.finish()
    }

    /// Eine aufgezeichnete Sitzung in einer Welt.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub(crate) struct Recording<I> {
        /// Story-Flags, die vor dem ersten Tick gesetzt waren.
        pub flags: Vec<String>,
        pub ticks: u64,
        /// Eingaben als Läufe: (Anzahl Ticks, Eingabe).
        pub inputs: Vec<(u64, I)>,
        /// Hash nach jedem [`HASH_INTERVAL`]-ten Tick.
        pub hashes: Vec<u64>,
        /// Hash nach dem letzten Tick.
        pub final_hash: u64,
    }

    impl<I: Clone> Recording<I> {
        /// Die Eingaben Tick für Tick.
        pub fn per_tick(&self) -> impl Iterator<Item = I> + '_ {
            self.inputs
                .iter()
                .flat_map(|(n, input)| std::iter::repeat_n(input.clone(), *n as usize))
        }
    }

    /// Das Band, über das ein Referenzspieler seine Welt bewegt. Es reicht
    /// jede Eingabe an die Welt weiter und schreibt sie mit.
    pub(crate) struct Tape<I> {
        rec: Recording<I>,
    }

    impl<I: Clone + PartialEq> Tape<I> {
        pub fn new(player: &PlayerData) -> Self {
            let mut flags: Vec<String> = player.story_flags.iter().cloned().collect();
            flags.sort();
            Self {
                rec: Recording {
                    flags,
                    ticks: 0,
                    inputs: Vec::new(),
                    hashes: Vec::new(),
                    final_hash: 0,
                },
            }
        }

        pub fn step<W: ReplayWorld<Input = I>>(
            &mut self,
            world: &mut W,
            input: I,
            player: &mut PlayerData,
        ) -> WorldAction {
            match self.rec.inputs.last_mut() {
                Some((n, last)) if *last == input => *n += 1,
                _ => self.rec.inputs.push((1, input.clone())),
            }
            let action = world.replay_step(input, player);
            self.rec.ticks += 1;
            self.rec.final_hash = hash_of(world, player);
            if self.rec.ticks.is_multiple_of(HASH_INTERVAL) {
                self.rec.hashes.push(self.rec.final_hash);
            }
            action
        }

        pub fn finish(self) -> Recording<I> {
            self.rec
        }
    }

    fn golden_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("replays")
            .join(format!("{name}.ron"))
    }

    fn player_with(flags: &[String]) -> PlayerData {
        let mut p = PlayerData::default();
        for f in flags {
            p.set_flag(f);
        }
        p
    }

    /// Spielt `rec` in einer frischen Welt ab und vergleicht die Hashes.
    /// Gibt Welt und Spieler nach dem letzten Tick zurück.
    pub(crate) fn replay<W: ReplayWorld>(
        name: &str,
        rec: &Recording<W::Input>,
        mut world: W,
    ) -> (W, PlayerData) {
        let mut player = player_with(&rec.flags);
        let mut tick = 0u64;
        for input in rec.per_tick() {
            world.replay_step(input, &mut player);
            tick += 1;
            if tick.is_multiple_of(HASH_INTERVAL) {
                let want = rec.hashes.get((tick / HASH_INTERVAL - 1) as usize);
                assert_eq!(
                    Some(&hash_of(&world, &player)),
                    want,
                    "{name}: Zustand weicht bei Tick {tick} von der Aufzeichnung ab"
                );
            }
        }
        assert_eq!(tick, rec.ticks, "{name}: Zahl der Ticks");
        assert_eq!(
            hash_of(&world, &player),
            rec.final_hash,
            "{name}: Endzustand weicht von der Aufzeichnung ab"
        );
        (world, player)
    }

    /// Vergleicht die frische Aufzeichnung eines Referenzspielers mit der
    /// hinterlegten und spielt die hinterlegte in einer neuen Welt ab.
    pub(crate) fn check_golden<W: ReplayWorld>(
        name: &str,
        fresh: &Recording<W::Input>,
        new_world: impl Fn() -> W,
    ) -> Recording<W::Input> {
        let path = golden_path(name);
        if std::env::var_os(UPDATE_ENV).is_some() {
            let text = ron::to_string(fresh).expect("Aufzeichnung als RON");
            std::fs::create_dir_all(path.parent().expect("Ordner")).expect("Ordner anlegen");
            std::fs::write(&path, text + "\n").expect("Aufzeichnung schreiben");
        }
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "{}: {e}. Aufzeichnen mit {UPDATE_ENV}=1 cargo test -p threadwalker replay_",
                path.display()
            )
        });
        let golden: Recording<W::Input> =
            ron::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));

        // Der Referenzspieler drückt heute dasselbe wie bei der Aufnahme …
        let first_diff = golden
            .per_tick()
            .zip(fresh.per_tick())
            .position(|(a, b)| a != b);
        assert_eq!(
            first_diff, None,
            "{name}: Der Referenzspieler drückt ab diesem Tick anders als aufgezeichnet. \
             Ist das gewollt, mit {UPDATE_ENV}=1 neu aufzeichnen und im Commit begründen"
        );
        assert_eq!(golden.ticks, fresh.ticks, "{name}: Länge der Sitzung");
        assert_eq!(golden.flags, fresh.flags, "{name}: Start-Flags");
        // … und die hinterlegten Eingaben ergeben die hinterlegten Hashes.
        replay(name, &golden, new_world());
        // Zweimal dasselbe: kein Zufall, keine Uhr.
        let (again, again_player) = replay(name, &golden, new_world());
        assert_eq!(hash_of(&again, &again_player), golden.final_hash);
        golden
    }

    /// Spielt `rec` bis `until` ab, spult mit dem Rewind des Spiels `back`
    /// Ticks zurück und spielt dieselben Eingaben erneut. Gibt die Hashes
    /// (ohne Rewind, mit Rewind) nach Tick `until` zurück.
    pub(crate) fn rewind_and_replay<W: ReplayWorld>(
        rec: &Recording<W::Input>,
        mut world: W,
        until: usize,
        back: usize,
    ) -> (u64, u64) {
        let inputs: Vec<W::Input> = rec.per_tick().take(until).collect();
        assert_eq!(inputs.len(), until, "Aufzeichnung zu kurz");
        let mut player = player_with(&rec.flags);
        let mut rewind = GameRewind::default();
        let bessi = crate::bessi::BessiState::default();
        for (tick, input) in inputs.iter().enumerate() {
            world.replay_step(input.clone(), &mut player);
            rewind.push_snapshot(GameSnapshot {
                player: player.clone(),
                bessi: bessi.clone(),
                world_state: world.snapshot().expect("Welt mit Rewind"),
                tick: tick as u64 + 1,
            });
        }
        let straight = hash_of(&world, &player);

        rewind.start_rewind();
        assert!(rewind.is_rewinding());
        for _ in 0..back {
            let snapshot = rewind.rewind_step().expect("genug Vergangenheit");
            player = snapshot.player;
            world.restore(&snapshot.world_state);
        }
        rewind.stop_rewind();
        assert_ne!(hash_of(&world, &player), straight, "Rewind hat gewirkt");
        for input in &inputs[until - back..] {
            world.replay_step(input.clone(), &mut player);
        }
        (straight, hash_of(&world, &player))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec replays AC-05: Der Hash unterscheidet das letzte Bit einer
    /// Kommazahl und die Grenze zwischen zwei Texten.
    #[test]
    fn replay_ac05_the_hash_sees_single_bits_and_text_boundaries() {
        let float = |v: f32| StateHash::new().f(v).finish();
        let x = 1.0f32;
        assert_ne!(float(x), float(f32::from_bits(x.to_bits() + 1)));
        assert_eq!(float(x), float(1.0));
        assert_ne!(
            StateHash::new().s("ab").s("c").finish(),
            StateHash::new().s("a").s("bc").finish()
        );
        // Bekannter FNV-1a-Wert für "a" (Prüfvektor).
        assert_eq!(StateHash::new().bytes(b"a").finish(), 0xaf63_dc4c_8601_ec8c);
    }

    /// Spec replays AC-06: Die Reihenfolge, in der Flags und Gegenstände
    /// dazukamen, ändert den Hash nicht; ihr Inhalt schon.
    #[test]
    fn replay_ac06_the_player_hash_ignores_insertion_order() {
        let of = |p: &PlayerData| {
            let mut h = StateHash::new();
            hash_player(&mut h, p);
            h.finish()
        };
        let names: Vec<String> = (0..40).map(|i| format!("flag_{i}")).collect();
        let mut a = PlayerData::default();
        let mut b = PlayerData::default();
        for n in &names {
            a.story_flags.insert(n.clone());
            a.inventory.add(n, 2);
            a.worlds_visited.insert(n.clone());
        }
        for n in names.iter().rev() {
            b.story_flags.insert(n.clone());
            b.inventory.add(n, 2);
            b.worlds_visited.insert(n.clone());
        }
        assert_eq!(of(&a), of(&b));
        b.inventory.add("flag_3", 1);
        assert_ne!(of(&a), of(&b));
    }
}
