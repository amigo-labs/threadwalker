---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [rostgarten]
---

# Rostgarten: Level aus einer `.amigo`-Datei (ADR-003)

## Context

Sechste und letzte der Welten mit Karte. Das Gitter des Rostgartens (32×18 Felder) und der Weg der
Creeps (vier Bahnen, 115 Felder, am Ende der Kern) entstehen bisher aus `build_path` im Rust-Code.
Sie wandern in `assets/levels/rostgarten.amigo`; der Weg ist ein **Pfad** des Level-Formats, im
Editor mit dem Pfad-Werkzeug zu ziehen. Wellen, Türme und Regeln (`rostgarten-sprites.md`) bleiben
unverändert.

## Scope

### In scope

- `assets/levels/rostgarten.amigo` mit den Ebenen `boden` und `pfad`, dem Pfad `creeps` (nur seine
  Eckpunkte) und der Entity `cursor_start`.
- Ein Kachelblatt `rostgarten/tiles` (sechs Felder) für Spiel und Editor; die Einzel-Sprites für
  Boden und Pfad entfallen. Kern, Türme und Creeps bleiben eigene Sprites.
- Die Welt entsteht aus einem geladenen Level; `build_path` und die festen Gittermaße entfallen.
  Ein Neustart nach der Niederlage behält das geladene Level. Laden von der Platte, Neuladen im
  Betrieb und Meldung an den Editor wie in den anderen Welten.

### Out of scope

- Änderungen an Weg, Wellen oder Balance; Wellen als Daten; das TD-Modul der Engine nutzen.

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/rostgarten.amigo` ist ein gültiges Level der Engine: 32×18
  Felder zu 32 Pixeln, Ebenen `boden` und `pfad`, ein offener Pfad `creeps` mit acht Eckpunkten,
  eine Entity `cursor_start`, Metadatum `tileset` = `rostgarten/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: Die Creeps laufen dieselben
  115 Felder in derselben Reihenfolge wie das frühere `build_path`, der Kern steht auf (4, 14),
  dieselben Felder sind bebaubar, und der Bau-Cursor beginnt auf (5, 5).
- [ ] AC-03 (always): Das Spiel zeichnet Boden und Pfad aus dem Kachelblatt `rostgarten/tiles`;
  welches Bild wo liegt, bestimmen die Ebenen. Fehlt das Kachelblatt, zeichnet es Rechtecke wie
  bisher.
- [ ] AC-04 (event): Wenn ein Level ohne den Pfad `creeps`, mit einem Pfad aus weniger als zwei
  Punkten, mit einem schrägen Pfad-Abschnitt, mit falscher Feldgröße oder ohne die Ebene `boden`
  geladen wird, dann lehnt das Spiel es mit einer Meldung ab, die den Grund nennt, und behält die
  bisherige Welt.
- [ ] AC-05 (event): Wenn das Spiel den Rostgarten betritt und die Datei auf der Platte liegt, dann
  baut es die Welt aus dieser Datei; sonst aus der eingebetteten Fassung. Wenn sich die Datei im
  Betrieb ändert, dann baut das Spiel die Welt neu (die laufende Partie beginnt von vorn).
- [ ] AC-06 (event): Wenn nach einer Niederlage neu gestartet wird, dann beginnt die Partie auf
  demselben Level wie zuvor, auch wenn es von der Platte kam.
- [ ] AC-07 (always): Alle bisherigen Tests des Rostgartens bleiben grün (`rostgarten-sprites.md`,
  Smoke-Test), insbesondere der Referenzspieler über drei Wellen.
- [ ] AC-08 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` im
  Rostgarten läuft, öffnet F9 `rostgarten.amigo` und zeigt Karte, Kachelblatt und den Weg der
  Creeps.

## Technical notes

- Vorbild: `MeerWorld::from_level`.
- Kachel-Nummern: 1–4 Boden (Ebene `boden`), 5–6 Pfad (Ebene `pfad`).
- Der Pfad `creeps` nennt nur Eckpunkte (Pixel). Das Spiel füllt die Felder dazwischen auf; zwei
  aufeinanderfolgende Punkte müssen in derselben Spalte oder Reihe liegen. Der letzte Punkt ist der
  Kern.
- Bebaubar ist ein Feld, das nicht auf dem Weg liegt und in der Ebene `pfad` leer ist.
- Ohne `cursor_start` beginnt der Cursor auf (5, 5), auf das Gitter begrenzt.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Pfad-Punkt außerhalb des Gitters | wird auf das Randfeld gezogen |
| Weg-Feld ohne Pfad-Kachel | nicht bebaubar, gezeichnet als Boden |
| Pfad-Kachel abseits des Wegs | nicht bebaubar (Zierde) |
| Neuladen mitten in einer Welle | Partie beginnt von vorn, das Bessi-Intro wird übersprungen, wenn Bessi schon gefunden ist |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Der Weg steht doppelt im Level: als Pfad (Logik) und als Kacheln (Bild) | Der Editor zeigt Pfade nur als Linie; ohne Kacheln sähe man den Weg im Spiel nicht aus dem Blatt | Beides kann auseinanderlaufen; die Regel „Pfad-Kachel = nicht bebaubar“ fängt das halb ab |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_ac01_file_is_a_valid_engine_level_with_the_expected_parts` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-02 | `level_ac02_world_from_the_file_matches_the_former_garden` (game/src/worlds/rostgarten/mod.rs), Feld für Feld gegen das frühere `build_path` | built |        |
| AC-03 | `level_ac03_frames_come_from_the_layers`, `ac06_ac07_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-04 | `level_ac04_unusable_levels_are_rejected_with_a_reason` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-05 | `level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/rostgarten/mod.rs); das Neuladen im Betrieb (samt übersprungenem Intro) über ein echtes Dateiereignis ist nicht geprüft | built |        |
| AC-06 | `level_ac06_retry_keeps_a_changed_level` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-07 | alle Tests aus `rostgarten-sprites.md` (game/src/worlds/rostgarten/mod.rs, darunter der Referenzspieler), Smoke-Tests (game/tests/smoke.rs), volle Gates | built |        |
| AC-08 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02: im Rostgarten öffnet F9 `rostgarten.amigo` (32×18, 2 Ebenen, 1 Entity, 1 Pfad, Kachelblatt `rostgarten/tiles`), der Weg der Creeps liegt als Linie auf den Pfad-Kacheln; Aufnahmen `docs/art/fenster-1080p/rostgarten_level_editor.png` und `rostgarten_level_spiel.png`. Nichts gemalt oder gezogen, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-02: Auf „Editor Lücken schließen, dann weiter“ der Nutzerin bzw. des Nutzers.
- 2026-12-02: Die Level-Datei wurde einmalig aus `build_path` erzeugt (Wegwerf-Test).
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
  Das frühere `build_path` steht nur noch im Test, als Vergleich für die Datei.
- 2026-12-02 (spec-build): Der Neustart nach der Niederlage baute bisher `RostgartenWorld::new()`
  und hätte damit ein Level von der Platte verworfen; er setzt jetzt die Partie auf dem
  vorhandenen Gitter neu auf (AC-06).
