---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [meridian]
---

# Meridian: Level aus einer `.amigo`-Datei (ADR-003)

## Context

Vierte Welt nach Kabinett, Sporenwolke und Meer. Die Stadt (30×17 Felder: Pflaster, Stadtmauer,
Orins Haus, Brunnen, Loom-Portal, drei Figuren, Start) entsteht bisher aus Konstanten im Rust-Code.
Sie wandert in `assets/levels/meridian.amigo`. Neu gegenüber den ersten Welten: Die Figuren stehen
als Entities im Level, und Brunnen und Portal sind Entities mit festem Grundriss. Dialoge und Regeln
bleiben unverändert.

## Scope

### In scope

- `assets/levels/meridian.amigo` mit den Ebenen `pflaster`, `mauer`, `dach` und den Entities
  `player_spawn`, `orin`, `haendlerin`, `waechter`, `brunnen`, `portal`.
- Ein Kachelblatt `meridian/tiles` (sechs Felder) für Spiel und Editor; die Einzel-Sprites für
  Pflaster, Mauer und Dach entfallen. Brunnen, Portal und Figuren bleiben eigene Sprites.
- Die Welt entsteht aus einem geladenen Level; die Konstanten für Kartengröße, Gebäude und
  Figurenpositionen entfallen. Laden von der Platte, Neuladen im Betrieb und Meldung an den Editor
  wie in den anderen Welten.

### Out of scope

- Änderungen an Stadt, Dialogen oder Regeln; Dialogdaten ins Level; Logik in die Engine ziehen.

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/meridian.amigo` ist ein gültiges Level der Engine: 30×17
  Felder zu 32 Pixeln, Ebenen `pflaster`, `mauer`, `dach`, je genau eine Entity `player_spawn`,
  `orin`, `haendlerin`, `waechter`, `brunnen`, `portal`, Metadatum `tileset` = `meridian/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: dieselben festen Felder (Rand,
  Haus auf den Feldern 3–7 × 3–5, Brunnen 13–16 × 7–9, Portal 26–28 × 7–9), Start auf (15, 14),
  Orin auf (9, 4), Händlerin auf (14, 12), Wächter auf (25, 8) (jeweils in Feldern), und das Portal
  löst an derselben Stelle aus wie zuvor.
- [ ] AC-03 (always): Das Spiel zeichnet Pflaster, Mauer und Dach aus dem Kachelblatt
  `meridian/tiles`; welches Bild wo liegt, bestimmen die Ebenen. Unter Brunnen und Portal liegt
  Pflaster. Fehlt das Kachelblatt, zeichnet es Rechtecke wie bisher.
- [ ] AC-04 (event): Wenn ein Level ohne `player_spawn`, ohne eine der drei Figuren, ohne `brunnen`
  oder `portal`, mit falscher Feldgröße oder ohne die Ebene `mauer` geladen wird, dann lehnt das
  Spiel es mit einer Meldung ab, die den Grund nennt, und behält die bisherige Welt.
- [ ] AC-05 (event): Wenn das Spiel Meridian betritt und die Datei auf der Platte liegt, dann baut
  es die Welt aus dieser Datei; sonst aus der eingebetteten Fassung. Wenn sich die Datei im Betrieb
  ändert, dann baut das Spiel die Welt neu; ein laufender Dialog endet dabei.
- [ ] AC-06 (always): Alle bisherigen Tests von Meridian bleiben grün (`meridian-sprites.md`,
  Smoke-Tests, Dialog-Konsistenz).
- [ ] AC-07 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` in
  Meridian läuft, öffnet F9 `meridian.amigo` und zeigt Karte und Kachelblatt.

## Technical notes

- Vorbild: `MeerWorld::from_level`.
- Kachel-Nummern: 1–3 Pflaster (Ebene `pflaster`), 4–5 Mauer (Ebene `mauer`), 6 Dach (Ebene
  `dach`). Fest ist ein Feld, wenn `mauer` oder `dach` dort belegt ist oder es im Grundriss von
  Brunnen oder Portal liegt.
- `brunnen` und `portal` stehen auf dem Feld ihrer **linken oberen Ecke**; der Grundriss ist 4×3
  bzw. 3×3 Felder (die Größe ihrer Sprites).
- Die Figuren stehen auf dem Punkt ihrer Entity (Pixel). Name, Sprite und Dialog je Typ bleiben im
  Code.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Brunnen oder Portal ragt über den Kartenrand | der Grundriss wird am Rand abgeschnitten |
| Kachel-Nummer außerhalb des Bereichs einer Ebene | erstes Bild der Ebene |
| Karte kleiner als das Bild | die Kamera bleibt wie bisher mittig stehen |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Grundriss von Brunnen und Portal aus der Entity statt aus einer Sperr-Ebene | Eine Sperr-Ebene bräuchte ein unsichtbares Kachelbild, das der Editor nicht kennt | Die Größe des Grundrisses steht im Code |
| Jede Figur genau einmal | Der Dialog des Wächters führt zum Loom; ohne ihn bliebe nur ESC | Keine zweite Händlerin per Editor |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_ac01_file_is_a_valid_engine_level_with_the_expected_parts` (game/src/worlds/meridian/mod.rs) | built |        |
| AC-02 | `level_ac02_world_from_the_file_matches_the_former_town`, `ac01_fields_are_32_pixels_and_everything_keeps_its_field` (game/src/worlds/meridian/mod.rs) | built |        |
| AC-03 | `level_ac03_frames_come_from_the_layers`, `ac03_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/meridian/mod.rs) | built |        |
| AC-04 | `level_ac04_unusable_levels_are_rejected_with_a_reason` (game/src/worlds/meridian/mod.rs) | built |        |
| AC-05 | `level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/meridian/mod.rs); das Neuladen im Betrieb über ein echtes Dateiereignis ist nur im Kabinett von Hand geprüft | built |        |
| AC-06 | alle Tests aus `meridian-sprites.md` (game/src/worlds/meridian/mod.rs), Smoke-Tests (game/tests/smoke.rs), Dialog- und Sprite-Konsistenz (game/tests/consistency.rs), volle Gates | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02: in Meridian öffnet F9 `meridian.amigo` (30×17, 3 Ebenen, 6 Entities, Kachelblatt `meridian/tiles`); Aufnahmen `docs/art/fenster-1080p/meridian_level_editor.png` und `meridian_level_spiel.png`. Nichts gemalt, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-02: Auf „Editor Lücken schließen, dann weiter“ der Nutzerin bzw. des Nutzers.
- 2026-12-02: Die Level-Datei wurde einmalig aus der bisherigen Welt erzeugt (Wegwerf-Test).
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
  Die früheren Gebäude-Bereiche stehen als `HOUSE`, `FOUNTAIN`, `PORTAL` nur noch im Test.
- 2026-12-02 (spec-build): Der Rand ist kein Sonderfall mehr; er ist fest, weil die Ebene `mauer`
  dort belegt ist. Außerhalb der Karte bleibt alles fest.
