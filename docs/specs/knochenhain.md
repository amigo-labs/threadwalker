---
status: implemented
created: 2026-12-05
size: L
design: [threadwalker-spec.md Welt 9, scope-vertical-slice-plan.md §2 §4 §6, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [knochenhain]
---

# Welt 9: Knochenhain (Survival mit Tag und Nacht)

## Summary

> Completed: 2026-12-05

- Welt 9 als Survival mit Tag und Nacht: Holz hacken, Barrikaden auf Wurzelwegen bauen, nachts das Lagerfeuer gegen Wurzeln halten; drei Nächte öffnen die Sperre zum Ur-Baum.
- Karte, Wurzelwege und Entities aus `assets/levels/knochenhain.amigo`, im Editor bearbeitbar, mit Ablehnung unbrauchbarer Level.
- Abschluss mit Sternen nach erloschenen Feuern, Knochenmark, `knochenhain_complete` und `vela_question_3`; Referenzspieler beweist drei Nächte ohne erloschenes Feuer.
- Sprites aus `knochenhain/tiles` und eigenen `.aseprite`-Dateien, Nachtschleier unter den Figuren, Flamme schrumpft mit der Glut.

## Context

Die Frequenz (Welt 8) gibt den Rhythmus-Splitter, der den Knochenhain auf dem Loom entsperrt. Der
Knochenhain ist noch der „Coming soon“-Platzhalter. Er gibt das Knochenmark, das das Parlament
entsperrt (`worlds.ron`).

Laut GDD ist der Knochenhain ein Wald aus Knochenbäumen, die an gelöschte Welten erinnern. Tagsüber
sammelt Amigo Knochenholz und baut sein Lager aus, nachts greifen die „wilden“ Bäume mit ihren
Wurzeln an. Ziel ist der Ur-Baum. Nach Scope-Plan §2 (breadth-first) bekommt die Welt genau diese
eine Mechanik: tagsüber vorbereiten, nachts das Lagerfeuer halten. Die Karte liegt von Anfang an in
einer Level-Datei (ADR-003), die Wurzelwege sind Pfade des Level-Formats.

Die Nutzerin bzw. der Nutzer hat am 2026-12-05 „mach das Spiel fertig“ gesagt. Offene Punkte
stehen als begründete Annahmen unten.

Begriffe:

- **Tag** / **Nacht**: die zwei Phasen. Es gibt drei Nächte; nach der dritten öffnet sich der Weg
  zum Ur-Baum.
- **Lagerfeuer**: ein festes Feld in der Mitte des Lagers mit 10 Glut. Erlischt es, beginnt die
  Nacht von vorn.
- **Wurzel**: ein Gegner, der nachts am Anfang eines Wurzelwegs erscheint und ihm bis zum Feuer
  folgt.
- **Barrikade**: ein Knochenzaun auf einem Feld eines Wurzelwegs, den Wurzeln erst durchnagen
  müssen.

## Scope

### In scope

- Eine Karte in `assets/levels/knochenhain.amigo` (30×17 Felder zu 32 Pixeln): Ebenen `boden`,
  `pfad` (Zierde), `knochen` (fest), `sperre` (Dornen vor dem Ur-Baum); Entities `player_spawn`,
  `lager`, `urbaum`; Pfade `wurzel_*`.
- Tag: Holz hacken, Barrikaden bauen, die Nacht rufen. Nacht: Wurzeln erschlagen, Feuer halten.
- Drei Nächte, danach öffnet sich die Sperre; der Ur-Baum schließt die Welt ab.
- Sprites als `.aseprite`, Texte in Deutsch und Englisch, Bessi ist dabei.

### Out of scope

- Hunger, Durst, Kälte; ein Inventar über Holz hinaus; Gegner außer Wurzeln.
- Die Mark-Salbe, die in allen Welten heilt (GDD) — braucht ein weltübergreifendes Heilsystem.

## Acceptance criteria

- [x] AC-01 (event): Wenn das Spiel den Knochenhain betritt, dann beginnt Tag 1 mit Amigo auf dem
  Feld von `player_spawn`, 0 Holz und einem Feuer mit 10 Glut.
- [x] AC-02 (always): Amigo läuft mit 4 Feldern pro Sekunde; Knochenbäume, das Feuer und die Sperre
  halten ihn auf (Kachel-Kollision der Engine).
- [x] AC-03 (event): Wenn am Tag Aktion gedrückt wird und ein Knochenbaum auf einem der acht Felder
  um Amigo steht, dann gibt es 1 Holz (2 mit der Eisenblüte aus dem Amboss); danach ruht Hacken
  0,3 Sekunden.
- [x] AC-04 (event): Wenn Bauen gedrückt wird und ein freies Feld eines Wurzelwegs (nicht Anfang,
  nicht Ende) höchstens 1,5 Felder entfernt liegt und Amigo 3 Holz hat, dann steht dort eine
  Barrikade mit 8 Haltbarkeit, und das Holz sinkt um 3. Sonst geschieht nichts.
- [x] AC-05 (event): Wenn der Tag 45 Sekunden alt ist oder am Tag „Nacht rufen“ gedrückt wird, dann
  beginnt die Nacht mit 10 Glut.
- [x] AC-06 (state): Solange die ersten 30 Sekunden einer Nacht laufen, erscheint am Anfang jedes
  Wurzelwegs eine Wurzel, sobald die vorige dort 6 (Nacht 1), 4,5 (Nacht 2) oder 3 Sekunden
  (Nacht 3) her ist; die erste sofort.
- [x] AC-07 (state): Eine Wurzel folgt ihrem Weg mit 1,25 Feldern pro Sekunde. Liegt das nächste
  Feld ihres Wegs unter einer Barrikade, bleibt sie stehen, und die Barrikade verliert 1 Haltbarkeit
  pro Sekunde, gleich wie viele Wurzeln davor warten; bei 0 verschwindet sie.
- [x] AC-08 (state): Solange eine Wurzel am Ende ihres Wegs steht, verliert das Feuer 1 Glut pro
  Sekunde.
- [x] AC-09 (event): Wenn nachts Aktion gedrückt wird, dann verschwindet die nächste Wurzel, deren
  Mitte höchstens 36 Pixel von Amigos Mitte entfernt ist; danach ruht der Schlag 0,4 Sekunden.
  Nachts hackt Aktion kein Holz.
- [x] AC-10 (event): Wenn das Feuer auf 0 fällt, dann beginnt dieselbe Nacht von vorn: alle Wurzeln
  verschwinden, das Feuer hat 10 Glut, Barrikaden und Holz bleiben, der Zähler der erloschenen Feuer
  steigt um 1, und eine Meldung sagt es.
- [x] AC-11 (event): Wenn eine Nacht 40 Sekunden alt ist, dann verdorren alle Wurzeln und der
  nächste Tag beginnt; nach der dritten Nacht öffnet sich stattdessen die Sperre und bleibt offen.
- [x] AC-12 (event): Wenn Amigo bei offener Sperre das Feld des Ur-Baums erreicht, dann ist die
  Welt abgeschlossen; Sterne nach erloschenen Feuern: 0 → 3, 1–2 → 2, mehr → 1.
- [x] AC-13 (event): Wenn der Knochenhain zum ersten Mal abgeschlossen wird, dann kommt einmal
  Knochenmark (`bone_marrow`) ins Inventar und `knochenhain_complete` wird gesetzt, was das Parlament
  entsperrt; zusätzlich wird `vela_question_3` gesetzt. Bei Wiederholung gibt es kein zweites
  Knochenmark.
- [x] AC-14 (always): Ein Referenzspieler, der nur Tasten drückt (tags hacken und je zwei
  Barrikaden auf zwei Wegen bauen, nachts Wurzeln am Feuer erschlagen), übersteht alle drei Nächte,
  ohne dass das Feuer erlischt, und schließt mit 3 Sternen ab. Ein Spieler, der nichts tut, verliert
  das Feuer in Nacht 1.
- [x] AC-15 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [x] AC-16 (always): Die Level-Datei ist gültig (Editor und Spiel), die Welt meldet dem Editor ihr
  Level und ihre Entity-Typen, eine geänderte Datei baut die Welt neu; ein Level ohne `lager`,
  `urbaum`, `player_spawn`, feste Ebene oder Wurzelweg wird mit Grund abgelehnt.
- [x] AC-17 (always): Das Spiel zeichnet Boden, Knochenbäume und Sperre aus `knochenhain/tiles`,
  Feuer, Barrikaden, Wurzeln, Ur-Baum und Amigo als Sprites (Rechtecke, wenn sie fehlen), nachts
  mit dunkler Tönung; HUD in den Rand: Tag/Nacht mit Restzeit, Holz, Glut.
- [x] AC-18 (always): Mindestens 3000 Ticks Update und Draw mit Bewegung und Tasten laufen headless
  ohne Panic; Bessi wird neben Amigo gezeichnet.
- [x] AC-19 (state, manual: braucht ein Fenster): Tag und Nacht sind auf einen Blick zu
  unterscheiden, Wurzeln und Barrikaden sind gut zu sehen, das Feuer wirkt bedroht.

## Technical notes

- Vorbild: `MeerWorld` (Kamera, Pfade, `from_level`), Kachel-Kollision mit `move_box`.
- Tasten: WASD bewegen, Space/E Aktion, B bauen, N Nacht rufen, Escape Loom. Space betritt die Welt
  aus dem Loom: Aktion wirkt erst nach einem Loslassen (Gotcha `look_armed`).
- Kachel-Nummern im Kachelblatt: 1–3 Boden, 4 Knochenbaum, 5 Dornensperre, 6 Wurzelpfad.
- Die Wege enden auf einem Nachbarfeld des Feuers.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Zwei Wurzelwege kreuzen sich | eine Barrikade auf dem Kreuzungsfeld hält beide auf |
| Bauen auf einem Feld mit Barrikade | geschieht nichts |
| Nacht rufen während der Nacht | geschieht nichts |
| Amigo steht bei Abschluss noch auf einer Wurzel | Abschluss gewinnt |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Erlischt das Feuer, beginnt die Nacht neu statt Game Over | Scope-Plan §6: Frust-Spitzen abfedern, wie die Laterne im Meer | Weniger Spannung |
| Barrikaden halten nur Wurzeln, nicht Amigo | Amigo soll nie hinter eigenen Zäunen festsitzen | — |
| Die Eisenblüte verdoppelt das Holz | Das GDD verlangt Ambosstahl für Werkzeug; die Eisenblüte ist das Amboss-Item des Spiels | Kein Item-Zwang, nur ein Vorteil |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_day_one_starts_at_the_spawn_with_no_wood_and_full_fire` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-02 | `ac02_amigo_walks_four_fields_a_second_and_trees_stop_him` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-03 | `ac03_chopping_needs_a_tree_nearby_and_rests_afterwards`, `held_action_from_the_loom_does_nothing_until_released` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-04 | `ac04_barricades_go_on_the_nearest_inner_path_field_for_three_wood` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-05 | `ac05_the_night_comes_after_45_seconds_or_when_called` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-06 | `ac06_roots_spawn_on_every_path_at_the_night_interval` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-07 | `ac07_roots_crawl_and_chew_barricades_once_per_second_however_many` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-08 | `ac08_each_root_at_the_end_burns_one_ember_a_second` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-09 | `ac09_strikes_reach_36_pixels_and_rest_afterwards_and_never_chop` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-10 | `ac10_a_dead_fire_restarts_the_same_night_keeping_wood_and_barricades` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-11 | `ac11_dawn_withers_the_roots_and_the_third_opens_the_gate` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-12 | `ac12_ac13_the_first_tree_completes_with_stars_and_marrow_once` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-13 | `ac12_ac13_the_first_tree_completes_with_stars_and_marrow_once` (game/src/worlds/knochenhain/mod.rs), `knochenhain_completion_sets_flag_and_unlocks_parlament` (game/tests/consistency.rs) | verified | c3834c6 |
| AC-14 | `ac14_a_reference_player_holds_three_nights_and_reaches_the_tree`, `ac14_doing_nothing_loses_the_fire_in_night_one` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-15 | `knochenhain_runs_headless_with_chopping_building_and_escape` (game/tests/smoke.rs) | verified | c3834c6 |
| AC-16 | `ac16_the_level_file_is_valid_for_editor_and_game`, `ac16_unusable_levels_are_rejected_with_a_reason`, `ac16_disk_file_wins_and_editor_hints_are_set` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-17 | `ac17_sprites_when_loaded_and_rectangles_otherwise_darker_at_night` (auch: kleinere Flamme bei wenig Glut) (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-18 | `knochenhain_runs_headless_with_chopping_building_and_escape` (game/tests/smoke.rs, 3200 Ticks), `ac18_bessi_floats_next_to_amigo` (game/src/worlds/knochenhain/mod.rs) | verified | c3834c6 |
| AC-19 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Tag und Nacht unterscheiden sich deutlich; Wurzeln waren zuerst dunkel auf dunklem Grund schwer zu sehen, der Schleier liegt jetzt unter den Figuren. Aufnahmen `docs/art/fenster-1080p/knochenhain_tag.png`, `knochenhain_nacht.png`. Nachtrag Claude, 2026-12-05: In Nacht 1 mit vier Barrikaden sind die Barrikaden (helle Zäune mit LP-Balken) auf dem dunklen Weg gut zu sehen. Das Feuer wirkte zuerst nicht bedroht, nur der Glut-Balken sank. Jetzt wird die Flamme mit sinkender Glut kleiner und röter; neben einer Wurzel am Feuer und dem halben Balken wirkt es bedroht. Aufnahme `knochenhain_bedroht.png`. Spielgefühl (Balance der Nächte) offen; echter Monitor nicht geprüft | verified | c3834c6 |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers; Reihenfolge der Item-Kette
  aus `worlds.ron`.
- 2026-12-05 (spec-build): Tests und Code entstanden in einem Schritt, ohne eigenen roten Lauf. Der
  Referenzspieler bestand beim ersten Lauf; zwei Tests hatten falsche Erwartungen (die zweite Wurzel
  erscheint genau nach 6 Sekunden).
- 2026-12-05 (Fenster-Prüfung): Der Nachtschleier liegt unter Feuer, Wurzeln und Figuren, damit sie
  nachts zu sehen sind.
- 2026-12-05 (Abnahme): Die Flamme schrumpft mit der Glut (auf 45 % bei 0) und wird röter, damit das
  Feuer im Bild bedroht wirkt und nicht nur der Balken sinkt (AC-19).
