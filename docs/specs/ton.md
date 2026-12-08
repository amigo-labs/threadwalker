---
status: todo
created: 2026-12-08
size: M
design: [scope-vertical-slice-plan.md, drehbuch-umsetzung.md]
worlds: [meridian, kippfels, kabinett, amboss]
---

# Erster Ton: Effekte und die Weberin-Melodie

## Context

Das Spiel ist stumm: Kein Code spielt einen Ton, `docs/audio/` bereitet 267 Dateien vor, von denen
keine geliefert ist. Die Schwester-Projekte klingen längst. Die Engine bringt die Wiedergabe mit
(`ctx.audio`, Feature `audio`, schon eingeschaltet), die Einstellungen regeln seit
`eingabe-einstellungen` drei Lautstärken, die bisher nichts regeln. Diese Spec gibt dem Spiel einen
ersten, vollständig im Projekt erzeugten Satz: Effekte für die Oberfläche und für einige Aktionen
in den Welten, dazu das Leitmotiv, die Weberin-Melodie (`drehbuch-umsetzung.md` §1.3, Noten in
`docs/audio/README.md`).

## Scope

### In scope

- Ein Synthesizer im Spiel (`game/src/sound.rs`), der beim Start jeden Ton als WAV im Speicher
  erzeugt und der Engine übergibt; keine Audiodateien im Repository, keine neue Dependency.
- Effekte der Oberfläche: wählen, bestätigen, zurück, Pause, Hinweis, Welt geschafft, Zurückspulen.
- Effekte in Welten: Kippfels (Schwerkraft umkehren, Anklinken, Einsammeln, Sturz), Amboss
  (Schlag), Kabinett (Schnitt).
- Die Weberin-Melodie als Schleife im Titel, im Loom und in Meridian.

### Out of scope

- Die 267 Dateien des Manifests (Musik je Welt, Ambience, Stimmen) — weil sie von außen geliefert
  werden sollen; der erzeugte Satz ist ein Platzhalter wie die erzeugten Sprites.
- Spatial Audio (`systems/spatial_audio.rs`) — weil es `TODO(M3)` ist und unverdrahtet bleibt.
- Musik im Takt des Spiels für Amboss und Frequenz — weil das Rhythmus-Stücke mit eigener
  Abnahme sind (`docs/audio/pruefen.py`).
- Effekte in den übrigen zehn Welten — weil eine Session eine M-Aufgabe baut; das Muster steht
  danach.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel erzeugt jeden seiner Töne selbst und lädt ihn in die Engine: Nach
  dem Start ist jeder Effekt und die Melodie unter seinem Namen geladen. Jeder Ton ist WAV, Mono,
  16 Bit, mit einer Spitze von höchstens −1 dBFS; jeder Effekt beginnt in den ersten 5 ms und
  dauert höchstens eine Sekunde.
- [ ] AC-02 (always): Die Melodie trägt die Tonfolge der Weberin (acht Takte, G-Dur, 70 BPM, wie in
  `docs/audio/README.md`), dauert genau 32 Schläge und schließt als Schleife ohne Sprung.
- [ ] AC-03 (event): Wenn in der Oberfläche gewählt, bestätigt, zurückgegangen oder pausiert wird
  (Titel, Loom, Journal, Inventar, Einstellungen), dann spielt das Spiel den passenden Effekt
  genau einmal.
- [ ] AC-04 (event): Wenn ein Hinweis erscheint, das Zurückspulen beginnt oder eine Welt geschafft
  ist, dann spielt das Spiel den Effekt dafür; „Welt geschafft“ ersetzt den Hinweis-Ton desselben
  Ticks.
- [ ] AC-05 (event): Wenn Amigo im Kippfels die Schwerkraft umkehrt, sich anklinkt, etwas
  einsammelt oder stürzt, im Amboss schlägt oder im Kabinett schneidet, dann spielt das Spiel den
  Effekt dieser Aktion; eine Taste ohne Wirkung (Schnitt in der Abklingzeit, Schlag außerhalb des
  Fensters) bleibt stumm.
- [ ] AC-06 (state): Solange das Spiel im Titel, im Loom oder in Meridian ist, läuft die Melodie
  als Schleife auf dem Musik-Kanal; in jeder anderen Welt ist sie aus und kehrt im Loom zurück.
  Pause und Einstellungen ändern nichts daran.
- [ ] AC-07 (always): Der Ton ändert das Spiel nicht: Die Zustands-Hashes der Aufzeichnungen
  (`replays`) bleiben, wie sie sind.
- [ ] AC-08 (error): Wenn keine Töne geladen sind (eine Welt läuft ohne das Spiel darum, wie in
  ihren Tests), dann macht ein Effekt nichts: kein Absturz, kein Versuch, ein Audiogerät zu öffnen.
- [ ] AC-09 (manual: braucht Lautsprecher und ein Ohr): Die Effekte passen zu ihren Aktionen, die
  Melodie ist als die Weberin-Melodie erkennbar, und die Lautstärken stehen im Verhältnis (Musik
  unter den Effekten).

## Technical notes

- `game/src/sound.rs`: `Cue` (ein Effekt, mit Namen `sfx/<name>`), `MUSIC` (`music/weberin`),
  `wav_of(cue)` und `melody_wav()` erzeugen die Bytes, `load(ctx)` übergibt sie mit
  `ctx.audio.load_sound_from_bytes`, `cue(ctx, Cue)` spielt mit `play_sfx` (Kanal Sfx),
  `set_music(ctx, on)` mit `start_music` / `stop_music_with` (Kanal Musik).
- Der Synthesizer rechnet mit `f32::sin` zur Ladezeit. Das ist Darstellung, kein Spielzustand: Er
  steht in keinem Hash.
- Oberfläche: `Threadwalker::update` vergleicht vor und nach dem Tick, was hörbar ist (Zustand,
  Auswahl, offene Overlays, Zahl der Hinweise, geschaffte Welten, Zurückspulen) und spielt die
  Effekte aus dem Unterschied. So bleibt die Logik frei von Ton-Aufrufen.
- Welten: `update` (nicht `step`) vergleicht den Zustand vor und nach dem Schritt und ruft
  `sound::cue`. Die Referenzspieler und Aufzeichnungen laufen über `step` und bleiben unberührt.
- Tests nehmen `AudioManager::new_silent` (Mock-Backend der Engine) und zählen mit
  `playing_count(name)`.
- Erzeugte Töne werden je Prozess einmal gerechnet (`OnceLock`), damit nicht jeder Test die
  Melodie neu rendert.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Kein Audiogerät (CI, Cloud-Sitzung) | die Engine meldet es einmal, das Spiel läuft stumm weiter |
| Mehrere Effekte im selben Tick (Hinweis und Auswahl) | beide spielen; nur „Welt geschafft“ verdrängt den Hinweis |
| Zurückspulen über einen Sturz hinweg | beim Spulen spielt kein Welt-Effekt (die Welt rechnet dann nicht) |
| Lautstärke Effekte auf 0 | die Effekte laufen stumm; die Auswahl im Menü bleibt bedienbar |
| Die Melodie ist schon an und der Zustand bleibt | sie wird nicht neu gestartet |

## Assumptions

- Die Engine lädt WAV aus dem Speicher (`load_sound_from_bytes`, kira mit symphonia).
- `AudioManager::maintain` läuft im Fenster jeden Frame und räumt beendete Töne ab.

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ton_ac01_every_sound_is_a_clean_mono_wav`, `ton_ac01_the_engine_accepts_every_generated_sound` (game/src/sound.rs), `ton_ac01_after_init_every_sound_is_loaded` (game/tests/smoke.rs) | built |        |
| AC-02 | `ton_ac02_the_melody_is_the_weberin_melody_of_the_readme`, `ton_ac02_the_melody_lasts_32_beats_sounds_its_notes_and_loops` (game/src/sound.rs) | built |        |
| AC-03 | `ton_ac03_the_interface_plays_one_cue_per_step` (game/tests/smoke.rs) | built |        |
| AC-04 | `ton_ac04_notice_and_rewind_have_their_cue` (game/tests/smoke.rs), `ton_ac04_a_completed_world_plays_its_cue_instead_of_notice_and_back` (game/src/states.rs) | built |        |
| AC-05 | `ton_ac05_world_actions_play_their_cue_and_idle_keys_stay_silent` (game/tests/smoke.rs), `ton_ac05_latching_and_collecting_play_their_cues` (game/src/worlds/kippfels/mod.rs) | built |        |
| AC-06 | `ton_ac06_the_melody_plays_in_title_loom_and_meridian_only` (game/tests/smoke.rs) | built |        |
| AC-07 | `ton_ac07_sound_does_not_change_the_state_hash` (game/tests/smoke.rs), die Golden-Tests der Spec `replays` unverändert | built |        |
| AC-08 | `ton_ac08_a_cue_without_loaded_sounds_does_nothing` (game/src/sound.rs) | built |        |
| AC-09 | manuell | todo |        |

## Decisions

- 2026-12-08: Auf „mach alles“ der Nutzerin bzw. des Nutzers zum Vergleich der vier Spiel-Repos.
- 2026-12-08: Töne entstehen zur Ladezeit im Spiel, nicht als Dateien aus einem Skript — so gibt
  es keine Binärdateien im Repository und keine zweite Quelle; `docs/audio/weberin.py` bleibt die
  Vorlage für gelieferte Musik.
- 2026-12-08: Die Melodie läuft in Titel, Loom und Meridian (dort summt sie die Weberin), die
  anderen Welten bleiben ohne Musik, bis ihre Stücke geliefert sind.
- 2026-12-08: Ein Effekt entsteht aus dem Unterschied des Zustands vor und nach dem Tick, nicht
  aus dem Tastendruck. Im Kippfels kehrt die Leertaste auch in der Luft um; jede Umkehr klingt.
  Ein Faden, der im selben Tick anklinkt und ankommt, bleibt stumm.
- 2026-12-08: Abtastrate 44,1 kHz für alles, auch die Melodie (1,2 Millionen Werte, einmal je
  Prozess gerechnet). Die Spitze liegt bei höchstens 0,85 (−1,4 dBFS), Oberflächen-Töne darunter.
- 2026-12-08: Niemand hat die Töne gehört: Die Cloud-Sitzung hat kein Audiogerät. Geprüft sind
  Format, Pegel, Einsatz, Tonhöhen der Melodie und wann was spielt; ob es gut klingt, ist AC-09.
