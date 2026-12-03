---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [kippfels]
---

# Kippfels: Level aus einer `.amigo`-Datei (ADR-003)

## Context

Fünfte Welt nach Kabinett, Sporenwolke, Meer und Meridian. Das Level des Kippfels (60×11 Felder:
Fels, Dornen an Boden und Decke, zwei Plattformen, Wegpunkt, Kristall, drei Faden-Anker) baut
bisher die Funktion `build_level` im Rust-Code. Es wandert in `assets/levels/kippfels.amigo`. Die
Regeln (`kippfels-sprites.md`) bleiben unverändert.

## Scope

### In scope

- `assets/levels/kippfels.amigo` mit den Ebenen `fels` und `dornen` und den Entities
  `player_spawn`, `wegpunkt`, `kristall`, `anker`.
- Ein Kachelblatt `kippfels/tiles` (vier Felder) für Spiel und Editor; die Einzel-Sprites für Fels
  und Dornen entfallen. Hintergrund, Wegpunkt, Kristall und Anker bleiben eigene Sprites.
- Die Welt entsteht aus einem geladenen Level; `build_level` und die festen Kartenmaße entfallen.
  Laden von der Platte, Neuladen im Betrieb und Meldung an den Editor wie in den anderen Welten.

### Out of scope

- Änderungen am Level oder an den Regeln; Level, die höher sind als das Bild (die Kamera folgt
  weiterhin nur waagerecht); Logik in die Engine ziehen.

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/kippfels.amigo` ist ein gültiges Level der Engine: 60×11
  Felder zu 32 Pixeln, Ebenen `fels` und `dornen`, genau ein `player_spawn`, genau ein `kristall`,
  ein `wegpunkt`, drei `anker`, Metadatum `tileset` = `kippfels/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: jedes Feld hat dieselbe Art
  wie im früheren `build_level` (Fels, Dornen, Wegpunkt auf (28, 9), Kristall auf (56, 9)), die
  Anker liegen auf denselben Punkten, und Amigo startet auf demselben Punkt.
- [ ] AC-03 (always): Das Spiel zeichnet Fels und Dornen aus dem Kachelblatt `kippfels/tiles`;
  welches Felsbild wo liegt, bestimmt die Ebene `fels`. Dornen unter festem Fels hängen
  (gespiegelt). Fehlt das Kachelblatt, zeichnet es Rechtecke wie bisher.
- [ ] AC-04 (event): Wenn ein Level ohne `player_spawn`, ohne `kristall`, mit falscher Feldgröße
  oder ohne die Ebene `fels` geladen wird, dann lehnt das Spiel es mit einer Meldung ab, die den
  Grund nennt, und behält die bisherige Welt.
- [ ] AC-05 (event): Wenn das Spiel den Kippfels betritt und die Datei auf der Platte liegt, dann
  baut es die Welt aus dieser Datei; sonst aus der eingebetteten Fassung. Wenn sich die Datei im
  Betrieb ändert, dann baut das Spiel die Welt neu.
- [ ] AC-06 (always): Alle bisherigen Tests des Kippfels bleiben grün (`kippfels-sprites.md`,
  Smoke-Test), insbesondere der Referenz-Durchlauf bis zum Kristall.
- [ ] AC-07 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` im
  Kippfels läuft, öffnet F9 `kippfels.amigo` und zeigt Karte und Kachelblatt.

## Technical notes

- Vorbild: `MeerWorld::from_level`.
- Kachel-Nummern: 1–3 Fels (Ebene `fels`), 4 Dornen (Ebene `dornen`).
- Art eines Feldes, in dieser Reihenfolge: `fels` ≠ 0 → Fels; `dornen` ≠ 0 → Dornen; Feld des
  `kristall` → Kristall; Feld eines `wegpunkt` → Wegpunkt; sonst leer.
- `player_spawn` und `anker` gelten punktgenau (Pixel); Amigos Punkt ist die Mitte seiner Box.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Level ohne Wegpunkt oder ohne Anker | gültig |
| Rewind-Schnappschuss aus der Welt vor einem Neuladen mit anderer Anker-Zahl | die eingesammelten Mementos des Schnappschusses werden nicht übernommen (wie bisher bei falscher Länge) |
| Kachel-Nummer außerhalb 1–3 in `fels` | fester Fels mit dem ersten Bild |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Dornen nur als eine Kachel, die Richtung ergibt sich aus dem Fels darüber | So zeichnet das Spiel sie schon | Im Editor sehen hängende Dornen aus wie stehende |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_ac01_file_is_a_valid_engine_level_with_the_expected_parts` (game/src/worlds/kippfels/mod.rs) | built |        |
| AC-02 | `level_ac02_world_from_the_file_matches_the_former_level` (game/src/worlds/kippfels/mod.rs), Feld für Feld gegen das frühere `build_level` | built |        |
| AC-03 | `level_ac03_rock_frames_come_from_the_rock_layer`, `ac07_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/kippfels/mod.rs) | built |        |
| AC-04 | `level_ac04_unusable_levels_are_rejected_with_a_reason` (game/src/worlds/kippfels/mod.rs) | built |        |
| AC-05 | `level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/kippfels/mod.rs); das Neuladen im Betrieb über ein echtes Dateiereignis ist nur im Kabinett von Hand geprüft | built |        |
| AC-06 | alle Tests aus `kippfels-sprites.md` (game/src/worlds/kippfels/mod.rs, darunter der Referenz-Durchlauf), Smoke-Tests (game/tests/smoke.rs), volle Gates | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02: im Kippfels öffnet F9 `kippfels.amigo` (60×11, 2 Ebenen, 6 Entities, Kachelblatt `kippfels/tiles`); Aufnahmen `docs/art/fenster-1080p/kippfels_level_editor.png` und `kippfels_level_spiel.png`. Nichts gemalt, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-02: Auf „Editor Lücken schließen, dann weiter“ der Nutzerin bzw. des Nutzers.
- 2026-12-02: Die Level-Datei wurde einmalig aus `build_level` erzeugt (Wegwerf-Test).
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
  Das frühere `build_level` steht nur noch im Test, als Vergleich für die Datei.
- 2026-12-02 (spec-build): Die senkrechte Kamera hängt jetzt an der Höhe des geladenen Levels
  statt an einer Konstante; für das 11 Felder hohe Level ändert sich nichts.
