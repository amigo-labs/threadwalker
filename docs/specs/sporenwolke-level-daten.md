---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [sporenwolke]
---

# Sporenwolke: Level aus einer `.amigo`-Datei (ADR-003)

## Context

Zweite Welt nach dem Piloten Kabinett (`kabinett-level-daten.md`). Die Karte der Sporenwolke
(32×18 Felder, drei Lichtungen, dunkler Durchgang, Geröll, drei Nester, Start) steht bisher als
Zeichenkette `MAP` im Rust-Code. Sie wandert in `assets/levels/sporenwolke.amigo`. Die Regeln
(`sporenwolke.md`) bleiben unverändert.

## Scope

### In scope

- `assets/levels/sporenwolke.amigo` mit den Ebenen `boden`, `pilze` (fest) und `sperren` (dunkel,
  Geröll) und den Entities `player_spawn`, `nest_leuchter`, `nest_graeber`, `nest_echo`.
- Ein Kachelblatt `sporenwolke/tiles` (acht Felder) für Spiel und Editor; die Einzel-Sprites der
  Felder entfallen. Die hohen Pilze bleiben eigene Sprites.
- Die Welt entsteht aus einem geladenen Level; `MAP` entfällt. Laden von der Platte und Neuladen im
  Betrieb wie im Kabinett.

### Out of scope

- Änderungen am Level oder an den Regeln; Logik in die Engine ziehen.

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/sporenwolke.amigo` ist ein gültiges Level der Engine: 32×18
  Felder zu 32 Pixeln, Ebenen `boden`, `pilze`, `sperren`, genau ein `player_spawn` und je genau
  ein `nest_leuchter`, `nest_graeber`, `nest_echo`, Metadatum `tileset` = `sporenwolke/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: Start auf Feld (2, 16), Nester
  auf (4, 3), (17, 3), (28, 3), dunkle Felder auf (11, 8) und (11, 9), Geröll auf (22, 8) und
  (22, 9), und dieselben festen Felder wie die frühere Karte.
- [ ] AC-03 (always): Das Spiel zeichnet Boden, Dickicht, dunkle Felder (dunkel und erhellt) und
  Geröll aus dem Kachelblatt `sporenwolke/tiles`; welches Bodenfeld wo liegt, bestimmt die Ebene
  `boden`. Fehlt das Kachelblatt, zeichnet es Rechtecke wie bisher.
- [ ] AC-04 (event): Wenn ein Level ohne `player_spawn`, ohne eines der drei Nester, mit falscher
  Feldgröße oder ohne die Ebene `pilze` geladen wird, dann lehnt das Spiel es mit einer Meldung ab,
  die den Grund nennt, und behält die bisherige Welt.
- [ ] AC-05 (event): Wenn das Spiel die Sporenwolke betritt und die Datei auf der Platte liegt,
  dann baut es die Welt aus dieser Datei; sonst aus der eingebetteten Fassung. Wenn sich die Datei
  im Betrieb ändert, dann baut das Spiel die Welt neu.
- [ ] AC-06 (always): Alle bisherigen Tests der Sporenwolke bleiben grün (AC-01 bis AC-26 aus
  `sporenwolke.md`, Smoke-Test), insbesondere die Erreichbarkeit der Nester in der vorgesehenen
  Reihenfolge und der Referenz-Durchlauf.
- [ ] AC-07 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` läuft,
  lässt sich `sporenwolke.amigo` im Editor öffnen und zeigt Karte und Kachelblatt.

## Technical notes

- Vorbild: `KabinettWorld::from_level`.
- Kachel-Nummern: 1–4 Boden, 5 Dickicht (Ebene `pilze`), 6 dunkel, 7 dunkel erhellt (nur im
  Spiel), 8 Geröll (Ebene `sperren`).
- Der Editor öffnet beim Start die alphabetisch erste Level-Datei (`kabinett.amigo`); die
  Sporenwolke öffnet man über File → Open.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Nest in einem festen Feld | Konsistenz über AC-06 (Erreichbarkeit) schlägt fehl |
| Unbekannte Kachel in `sperren` | zählt als freier Boden |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Drei Entity-Typen für die Nester statt einer Eigenschaft | Der Editor hat keine Eingabe für Eigenschaften | Mehr Typen zum Eintippen |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_ac01_file_is_a_valid_engine_level_with_the_expected_parts` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-02 | `level_ac02_world_from_the_file_matches_the_former_map` (game/src/worlds/sporenwolke/mod.rs), gegen die frühere Karte Feld für Feld | built |        |
| AC-03 | `level_ac03_floor_frames_come_from_the_floor_layer`, `ac23_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-04 | `level_ac04_unusable_levels_are_rejected_with_a_reason` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-05 | `level_ac05_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/sporenwolke/mod.rs); das Neuladen im Betrieb über ein echtes Dateiereignis ist nur im Kabinett von Hand geprüft | built |        |
| AC-06 | alle Tests aus `sporenwolke.md` (game/src/worlds/sporenwolke/mod.rs, 25 Tests), `sporenwolke_runs_headless_with_bait_and_escape` (game/tests/smoke.rs), volle Gates | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02: File → Open → `sporenwolke.amigo` zeigt die Karte (32×18, Ebenen `boden`, `pilze`, `sperren`, 4 Entities, Kachelblatt `sporenwolke/tiles`); Aufnahme `docs/art/fenster-1080p/sporenwolke_level_editor.png`. Nichts gemalt, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-02: Nach dem Kabinett-Piloten, auf „Mach“ der Nutzerin bzw. des Nutzers zum Vorschlag
  „erst den Editor-Weg prüfen, dann die Sporenwolke umziehen“.
- 2026-12-02: Die Level-Datei wurde einmalig aus `MAP` erzeugt (Wegwerf-Test).
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
  Die frühere Karte steht als `FORMER_MAP` nur noch im Test, als Vergleich für die Datei.
- 2026-12-02 (spec-build): Das Geröll im Kachelblatt liegt schon auf Boden, damit es im Editor als
  ganzes Feld erscheint; im Spiel wird es wie bisher als Gegenstand über den Boden gezeichnet.
- 2026-12-02 (Fenster-Prüfung): Der Editor zeigt beim Öffnen das Kabinett, auch wenn das Spiel in
  der Sporenwolke steht. Das ist die bekannte Engine-Lücke „öffnet die erste Level-Datei“.
- 2026-12-02: Die Sporenwolke meldet dem Editor in `init` ihr Level und ihre vier Entity-Typen; F9 öffnet damit `sporenwolke.amigo`, wenn man in der Sporenwolke steht (Engine: `editor-game-hints`).
