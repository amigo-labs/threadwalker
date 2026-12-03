---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, ../engine-bestandsaufnahme.md]
worlds: [kabinett]
---

# Kabinett: Level aus einer `.amigo`-Datei (ADR-003, Pilot)

## Context

ADR-003 legt fest: erst Daten, dann Logik. Das Kabinett ist der Pilot. Seine Karte (40×28 Felder,
Möbelblöcke, Ausgang, Start, sechs Erinnerungen) steht bisher als Rust-Code in `build_dungeon()`.
Sie wandert in `assets/levels/kabinett.amigo`, das Level-Format der Engine. Das Spiel baut die Welt
aus der Datei; die Regeln bleiben im Spiel und unverändert. Danach ist das Level im Editor der
Engine (F9 mit `--features editor`) bearbeitbar.

## Scope

### In scope

- `assets/levels/kabinett.amigo` mit zwei Kachel-Ebenen (`boden`, `moebel`) und den Entities
  `player_spawn`, `ausgang`, `erinnerung`.
- Ein Kachelblatt `kabinett/tiles` (sieben Felder), das Spiel und Editor gemeinsam benutzen; die
  bisherigen Einzel-Sprites der Felder entfallen.
- Die Welt entsteht aus einem geladenen Level; `build_dungeon()` entfällt.
- Im laufenden Spiel lädt die Welt die Datei von der Platte und übernimmt Änderungen im Betrieb.

### Out of scope

- Logik in die Engine ziehen (Kollision, Kamera, Licht): eigene Schritte nach ADR-003.
- Änderungen am Level selbst: Die Datei bildet den bisherigen Stand genau ab.
- Engine-Lücken schließen (Kollisionsdaten im Format, Entity-Palette im Editor).

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/kabinett.amigo` ist ein gültiges Level der Engine: 40×28
  Felder zu 32 Pixeln, Ebenen `boden` und `moebel`, genau ein `player_spawn`, genau ein `ausgang`,
  mindestens eine `erinnerung`, Metadatum `tileset` = `kabinett/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: dieselben festen Felder
  (Rand und sechs Möbelblöcke), Start bei (3,5 | 25) Feldern, Ausgang auf Feld (36, 2), sechs
  Erinnerungen auf den bisherigen Feldern.
- [ ] AC-03 (always): Das Level ist spielbar gebaut: Start, Ausgang und jede Erinnerung liegen auf
  freien Feldern, und vom Start aus sind der Ausgang und jede Erinnerung zu Fuß erreichbar.
- [ ] AC-04 (always): Das Spiel zeichnet Boden, Möbel und Ausgang aus dem Kachelblatt
  `kabinett/tiles`; welches Bodenfeld wo liegt, bestimmt die Ebene `boden` der Datei. Fehlt das
  Kachelblatt, zeichnet es Rechtecke wie bisher.
- [ ] AC-05 (event): Wenn ein Level ohne `player_spawn` oder ohne `ausgang`, mit falscher Feldgröße
  oder ohne die Ebene `moebel` geladen wird, dann lehnt das Spiel es mit einer Meldung ab, die den
  Grund nennt, und behält die bisherige Welt.
- [ ] AC-06 (event): Wenn das Spiel das Kabinett betritt und die Datei auf der Platte liegt, dann
  baut es die Welt aus dieser Datei; liegt sie nicht dort, aus der eingebetteten Fassung. Wenn sich
  die Datei im Betrieb ändert, dann baut das Spiel die Welt neu.
- [ ] AC-07 (always): Alle bisherigen Tests des Kabinetts bleiben grün (Regeln, Kamera, Licht,
  Sortierung, Smoke-Test).
- [ ] AC-08 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` läuft
  und das Kabinett offen ist, öffnet F9 den Editor der Engine mit dem Level des Kabinetts und
  seinem Kachelblatt.

## Technical notes

- Laden: `ctx.load_level("kabinett")` (Engine), eingebettet über `include_str!` als Rückfall und
  für Tests ohne Dateisystem-Kontext.
- Feste Felder: Ebene `moebel`, jedes Feld ≠ 0 (`LoadedLevel::collision_from_layer`).
- Kachelblatt: `.aseprite` mit sieben Bildern; die Engine legt sie nebeneinander auf eine Textur,
  damit taugt dieselbe Datei als Bildfolge fürs Spiel und als Kachelblatt für den Editor.
  Kachel-Nummern: 1–4 Boden, 5 Möbel, 6 Ausgang zu, 7 Ausgang offen.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Datei im Betrieb kaputt gespeichert | Meldung, die laufende Welt bleibt (AC-05) |
| Karte kleiner als das Bild | Kamera bleibt auf der Kartenmitte (bestehendes Verhalten) |
| Erinnerung im Möbel platziert | Konsistenztest schlägt fehl (AC-03) |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Ausgang und Erinnerungen sind Entities, kein Kacheltyp | So lassen sie sich im Editor setzen und verschieben | Die Entity-Typen muss man im Editor noch von Hand eintippen (Engine-Lücke) |
| Neuladen im Betrieb setzt die Welt zurück | Einfach und nur für die Entwicklung gedacht | Ein Spielstand mitten im Kabinett geht dabei verloren |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_ac01_file_is_a_valid_engine_level_with_the_expected_parts` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-02 | `level_ac02_world_from_the_file_matches_the_former_hand_built_one` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-03 | `level_ac03_start_exit_and_memories_are_free_and_reachable` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-04 | `level_ac04_floor_frames_come_from_the_floor_layer`, `ac03_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-05 | `level_ac05_unusable_levels_are_rejected_with_a_reason`, `level_ac06_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-06 | `level_ac06_disk_file_wins_and_a_broken_one_keeps_the_world` (game/src/worlds/kabinett/mod.rs); manual: Claude malte im Editor zwei Möbelfelder, speicherte, und das laufende Spiel zeigte sie und ließ Amigo daran abprallen (virtuelles 1080p-Fenster, 2026-12-02, `docs/art/fenster-1080p/kabinett_level_gemalt.png`) | built |        |
| AC-07 | die sieben Tests aus `kabinett-sprites.md` (game/src/worlds/kabinett/mod.rs), `kabinett_runs_headless_with_movement_cut_and_escape` (game/tests/smoke.rs), volle Gates | built |        |
| AC-08 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02: Kabinett läuft aus der Datei, F9 öffnet den Editor mit `kabinett.amigo` (40×28, Ebenen `boden` und `moebel`, 8 Entities, Kachelblatt `kabinett/tiles`); Aufnahmen `docs/art/fenster-1080p/kabinett_level_*.png`. Malen, Ebene wechseln (Tab), Speichern und Neuladen im Betrieb geprüft; Entities versetzen und echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-02: Pilot nach ADR-003; die Reihenfolge und das Vorgehen hat die Nutzerin bzw. der
  Nutzer bestätigt („ja, mach beides so und fang an“).
- 2026-12-02: Die Level-Datei wurde einmalig aus `build_dungeon()` erzeugt (Wegwerf-Test), damit
  sie den bisherigen Stand genau abbildet.
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
- 2026-12-02 (spec-build): `new()` darf nicht scheitern. Passt das eingebettete Level wider
  Erwarten nicht, entsteht ein leerer, ummauerter Raum mit Start und Ausgang statt einer Panic.
- 2026-12-02 (Fenster-Prüfung, Engine): Der Editor war mit dem Engine-Stand `0d59e66` nicht
  benutzbar. Drei Fehler, alle seit dem Sprung auf egui 0.37, sind im Engine-Repo behoben
  (amigo-engine PR #62): Absturz im ersten Bild (Textur-Änderungen ungeleert verworfen), alle
  Beschriftungen als leere Kästchen (keine Schrift ohne `default_fonts`), und bei geschlossenem
  Editor verschluckte Tasten (Tab erreichte das Spiel nicht mehr). Das Spiel hängt deshalb an
  `29b6b72`, dem Kopf dieses PR-Branches; nach dem Merge gehört der Stand auf einen Commit von
  `main`.
- 2026-12-02 (Engine-Lücken, nicht Teil dieser Spec): Im Editor gibt es keine Liste der
  Entity-Typen des Spiels (man tippt `erinnerung` von Hand), Kollision ist „Kachel ≠ 0“ je Ebene,
  und die Datei schreibt eine Kachel pro Zeile (44 KB für 40×28 Felder).
- 2026-12-02 (Fenster-Prüfung, Editor-Weg): Malen, Speichern und Neuladen im Betrieb funktionieren
  von Ende zu Ende. Dabei fiel ein vierter Engine-Fehler auf und ist im selben Engine-PR behoben:
  Tab legte den Fokus auf einen Knopf, danach waren alle Kürzel des Editors tot. Nicht behoben,
  nur notiert: Ein Mausklick, der kürzer als ein Bild dauert, malt nicht (ein Mensch klickt
  länger); die Kachel-Palette zeigt bunte Platzhalter statt der Kacheln des Blatts.
- 2026-12-02: Die drei Editor-Lücken von oben (Entity-Typen, Palette, passendes Level) sind in der Engine geschlossen (`editor-game-hints`, amigo-engine PR #62). Das Kabinett meldet dem Editor in `init` sein Level und seine drei Entity-Typen. Offen bleiben Kollisionsdaten im Format und die Größe der Level-Datei.
