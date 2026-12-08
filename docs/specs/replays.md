---
status: todo
created: 2026-12-08
size: M
design: [../adrs/001-rewind-system.md, amigo-engine-access-spec.md]
worlds: [kippfels, rostgarten, glaszeit, knochenhain, inverse_meridian, archiv]
---

# Eingaben aufzeichnen, Zustand hashen, Aufzeichnungen prüfen

## Context

Das Spiel rechnet mit festem Tick (60 pro Sekunde) und ohne Uhr, aber nichts prüfte bisher, dass
gleiche Eingaben wirklich denselben Zustand ergeben. Die Referenzspieler der Welten zeigen, dass
eine Welt lösbar ist; ob sich ihr Verhalten unbemerkt verschiebt, zeigen sie nicht. Vorbilder sind
die Schwester-Projekte: hinterlegte Aufzeichnungen mit einem Hash je Tick (FNV-1a) und
Level-Replays, die bei jeder Verhaltensänderung rot werden.

Die Engine bringt Replays auf Tastenebene mit (`amigo run --record` / `--replay`) und fragt das
Spiel dafür nach einem Zustands-Hash (`Game::state_hash`). Diese Spec liefert den Hash und prüft
auf der Ebene der Welten, wo die Referenzspieler leben.

## Scope

### In scope

- Ein Zustands-Hash für die sechs Welten mit Referenzspieler und für das ganze Spiel.
- Die Eingaben der sechs Referenzspieler als Dateien in `game/tests/replays/`, mit einem Hash je
  Sekunde und einem Endhash.
- Tests, die die Dateien abspielen und die Hashes vergleichen, und eine Rewind-Prüfung im Kippfels.

### Out of scope

- Hashes für die übrigen sieben Welten — weil sie keinen Referenzspieler haben, dessen Eingaben
  sich aufzeichnen ließen; ihr Hash folgt mit dem jeweiligen Referenzspieler.
- Aufzeichnen und Abspielen im laufenden Spiel für Spielerinnen und Spieler — weil die Engine das
  schon über `amigo run --record` anbietet und kein Menü dafür verlangt ist.
- Gleiche Hashes über Betriebssysteme hinweg — weil die Welten `sin`, `cos` und `hypot` der
  Systembibliothek nutzen (siehe Assumptions).

## Acceptance criteria

- [ ] AC-01 (always): Für Kippfels, Rostgarten, Glaszeit, Knochenhain, Inversen Meridian und Archiv
  liegt je eine Aufzeichnung vor: die Start-Flags, jede Tick-Eingabe des Referenzspielers vom
  ersten Tick bis zum Abschluss der Welt, ein Hash nach jedem 60. Tick und der Hash nach dem
  letzten Tick.
- [ ] AC-02 (always): Das Spiel erreicht, wenn es die Eingaben einer Aufzeichnung in einer frisch
  gebauten Welt abspielt, an jedem hinterlegten Tick und am Ende genau den hinterlegten Hash, auch
  bei einem zweiten Durchlauf.
- [ ] AC-03 (event): Wenn der Referenzspieler einer Welt an irgendeinem Tick eine andere Eingabe
  gibt als aufgezeichnet, dann schlägt der Test dieser Welt fehl und nennt, wie neu aufgezeichnet
  wird (`THREADWALKER_REPLAY_UPDATE=1 cargo test -p threadwalker replay_`).
- [ ] AC-04 (event): Wenn das Spiel im Kippfels 1, 60, 120 oder 250 Ticks zurückspult und danach
  dieselben Eingaben erneut erhält, dann ist der Hash derselbe wie ohne Zurückspulen.
- [ ] AC-05 (always): Der Hash ändert sich, wenn sich ein einziges Bit einer Kommazahl im Zustand
  ändert oder eine einzige Eingabe einer Aufzeichnung anders ist.
- [ ] AC-06 (always): Der Hash hängt nicht davon ab, in welcher Reihenfolge Story-Flags,
  Gegenstände und besuchte Welten dazukamen.
- [ ] AC-07 (always): Zwei Sitzungen des ganzen Spiels mit denselben Tastendrücken (vier Welten
  betreten, laufen, handeln, zurückspulen, verlassen) haben nach jedem Tick denselben Hash.
- [ ] AC-08 (error): Wenn eine Aufzeichnungsdatei fehlt oder sich nicht lesen lässt, dann schlägt
  der Test fehl und nennt Datei und Aufzeichnungs-Befehl.

## Technical notes

- Hash: FNV-1a, 64 Bit, über die Felder, die sich im Spielverlauf ändern; Kommazahlen mit ihrem
  Bitmuster. Karte, Level-Daten und Animationen gehören nicht hinein.
- Dateien: RON, Eingaben lauflängenkodiert `(Anzahl Ticks, Eingabe)`.
- Neu aufzeichnen ist eine Entscheidung, keine Reparatur: Der Commit, der eine Aufzeichnung
  ändert, begründet die Verhaltensänderung.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Sitzung endet nicht auf einem 60. Tick | der Endhash deckt die restlichen Ticks ab |
| Welt ohne Hash (sieben Welten) | trägt zum Spiel-Hash nichts bei; Spieler- und Spielzustand gehen weiter ein |
| Rewind über den Puffer hinaus (mehr als 299 Ticks) | nicht Teil der Prüfung; der Puffer fasst 300 Zustände |
| Neues Feld im Zustand einer Welt, im Hash vergessen | fällt nicht auf; verschachtelte Zustände (Phasen, Listen) gehen deshalb vollständig über ihre Debug-Darstellung ein |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Die Aufzeichnungen gelten für Linux x86-64 (CI und Cloud-Sitzungen) | `f32::sin`, `cos` und `hypot` kommen aus der Systembibliothek und sind nicht auf das letzte Bit festgelegt | Auf macOS oder Windows können die Golden-Tests abweichen; dann ist das ein Befund für diese Plattform, kein Grund neu aufzuzeichnen |
| Abhängigkeiten sind nicht festgeschrieben (`Cargo.lock` ist nicht versioniert) | Bestand des Repositories | Ein Update von `ron` oder der Engine könnte das Dateiformat oder das Verhalten verschieben; die Tests melden es |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `replay_ac01_ac02_ac03_<welt>_golden` in den sechs Welten (game/src/worlds/<welt>/mod.rs), Dateien `game/tests/replays/<welt>.ron` | built |        |
| AC-02 | `replay_ac01_ac02_ac03_<welt>_golden` (spielt die Datei zweimal ab, `replay::check_golden`) | built |        |
| AC-03 | `replay_ac01_ac02_ac03_<welt>_golden` (Vergleich frische Aufnahme gegen Datei) | built |        |
| AC-04 | `replay_ac04_rewinding_and_replaying_ends_in_the_same_state` (game/src/worlds/kippfels/mod.rs) | built |        |
| AC-05 | `replay_ac05_the_hash_sees_single_bits_and_text_boundaries` (game/src/replay.rs), `replay_ac05_a_changed_input_changes_the_hash` (Kippfels) | built |        |
| AC-06 | `replay_ac06_the_player_hash_ignores_insertion_order` (game/src/replay.rs) | built |        |
| AC-07 | `replay_ac07_two_identical_sessions_hash_the_same_every_tick` (game/tests/smoke.rs) | built |        |
| AC-08 | `replay_ac01_ac02_ac03_<welt>_golden`: roter Lauf ohne Dateien, siehe Decisions | built |        |

## Decisions

- 2026-12-08: Auf „mach alles“ der Nutzerin bzw. des Nutzers zum Vergleich der vier Spiel-Repos
  (Vorbilder: Level-Replays in clove, Golden-Replays mit FNV-1a in metropolis).
- 2026-12-08: Aufgezeichnet wird die Tick-Eingabe der Welt, nicht die Taste: Die Referenzspieler
  sehen den Zustand ihrer Welt und geben deren Eingabe-Struktur. Tasten-Replays bleiben Sache der
  Engine; das Spiel liefert ihr über `Game::state_hash` den Hash.
- 2026-12-08: Eigener FNV-1a statt des Hashers der Engine, damit ein Engine-Update die
  hinterlegten Hashes nicht verschiebt.
- 2026-12-08: Die Referenzspieler-Tests der sechs Welten laufen jetzt über ein Band (`Tape`), das
  jede Eingabe weiterreicht und mitschreibt; ihre Prüfungen sind unverändert. Die Eingabe-Typen der
  sechs Welten sind dafür im Crate sichtbar und serialisierbar.
- 2026-12-08: Im Archiv ist die Sitzung mit beiden Helfern aufgezeichnet (`sevra_allied`,
  `orin_forgiven`, `glaszeit_saved_child`); die beiden anderen Flag-Sätze prüft weiter der
  bestehende Test.
- 2026-12-08 (roter Lauf): `cargo test -p threadwalker --lib replay_` vor dem Aufzeichnen: 7 von 7
  rot, sechs mit „…/tests/replays/<welt>.ron: No such file or directory … Aufzeichnen mit
  THREADWALKER_REPLAY_UPDATE=1 …“ (zugleich der Beleg für AC-08), die Rewind-Prüfung mit einem zu
  spät gewählten Tick (die Sitzung hat 633 Ticks; korrigiert auf 200, 400, 600 und das Ende).
- 2026-12-08 (Befund): Alle sechs Welten sind deterministisch. Zwei getrennte Prozesse und das
  doppelte Abspielen ergeben dieselben Hashes; es gibt keine Uhr und keinen Zufall ohne festen
  Startwert im Tick (das Archiv würfelt mit einem eigenen, aus der Laufnummer gesetzten Generator).
