---
status: implemented
created: 2026-12-05
size: M
design: [threadwalker-spec.md Welt 12, drehbuch-umsetzung.md §2.1, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [inverse_meridian]
---

# Welt 12: Der Inverse Meridian (Lügen durchschauen, Orin vergeben)

## Context

Die Glaszeit (Welt 11) gibt die Glaserinnerung, die den Inversen Meridian entsperrt. Er gibt den
Inversen Faden, der das Archiv öffnet (`worlds.ron`).

Laut GDD ist der Inverse Meridian die Schattenkopie der Hub-Stadt: dieselben Straßen, aber die
Bewohner lügen. Das Erinnerungsknochen-Item aus dem Knochenhain lässt Lügen durchschauen. Nach dem
Drehbuch (§2.1) erfährt Amigo hier Orins volle Wahrheit und entscheidet durch eine Handlung, ob er
ihm vergibt: sich neben ihn setzen oder zur Tür gehen. Nach Scope-Plan §4 nutzt die Welt die Karte
von Meridian wieder (Kern „Iso-Tilemap + Dialog“).

## Scope

### In scope

- Die Stadt aus `assets/levels/inverse_meridian.amigo` (Ebenen wie Meridian, Kachelblatt
  `meridian/tiles` dunkel getönt); Entities `player_spawn`, fünf Bewohner (`haendler`, `wirtin`,
  `waechter`, `dieb`, `bettler`, je mit Eigenschaft `zeigt` = a/b/c), drei `truhe` (Eigenschaft
  `name` = a/b/c, genau eine mit `echt` = ja), `orin`, `bank`, `tuer`.
- Ansprechen, Truhe öffnen, Orins Wahrheit, die Entscheidung.

### Out of scope

- Echos aus Meridian (verschonter Dieb wird Verbündeter); Velas Thron; längere Dialogbäume.

## Acceptance criteria

- [x] AC-01 (event): Wenn das Spiel den Inversen Meridian betritt, dann steht Amigo auf
  `player_spawn`; die Stadt ist dunkel getönt.
- [x] AC-02 (always): Amigo läuft mit 5 Feldern pro Sekunde; feste Ebenen halten ihn auf.
- [x] AC-03 (event): Wenn Aktion in höchstens 1,5 Feldern Abstand zu einem Bewohner gedrückt wird,
  dann zeigt das Spiel seine Aussage: in welcher Truhe (a westlich, b nördlich, c östlich) der
  Schlüssel liege. Wer nicht die echte Truhe nennt, lügt.
- [x] AC-04 (state): Solange Amigo das Knochenmark (`bone_marrow`) trägt, steht bei der Aussage
  eines Lügners, dass die Knochen summen.
- [x] AC-05 (event): Wenn Aktion in höchstens 1,5 Feldern Abstand zu einer Truhe gedrückt wird,
  dann: echte Truhe → Amigo hat den Schlüssel; falsche → eine Falle schickt ihn zurück auf
  `player_spawn`, der Fehlerzähler steigt um 1, eine Meldung sagt es.
- [x] AC-06 (event): Wenn Amigo mit dem Schlüssel Orin anspricht, dann erzählt Orin seine volle
  Wahrheit, `orin_full_truth` wird gesetzt, und die Entscheidung ist offen. Ohne Schlüssel bittet
  Orin, erst wiederzukommen.
- [x] AC-07 (event): Wenn bei offener Entscheidung Aktion auf dem Feld der Bank gedrückt wird, dann
  wird `orin_forgiven` gesetzt; betritt Amigo stattdessen das Feld der Tür, wird
  `orin_not_forgiven` gesetzt. Nach 3 Sekunden mit einer Zeile dazu ist die Welt abgeschlossen.
  Nur die erste Entscheidung zählt.
- [x] AC-08 (always): Sterne nach Fehlern: 0 → 3, 1 → 2, mehr → 1.
- [x] AC-09 (event): Wenn der Inverse Meridian zum ersten Mal abgeschlossen wird, dann kommt einmal
  der Inverse Faden (`inverse_thread`) ins Inventar und `inverse_meridian_complete` wird gesetzt,
  was das Archiv entsperrt.
- [x] AC-10 (always): In der ausgelieferten Stadt nennen drei Bewohner die echte Truhe und zwei
  verschiedene falsche; die Mehrheit führt also zur richtigen.
- [x] AC-11 (always): Ein Referenzspieler, der nur Tasten drückt (alle befragen, der Mehrheit
  folgen, Orin anhören, sich setzen), schließt fehlerfrei mit 3 Sternen ab.
- [x] AC-12 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [x] AC-13 (always): Die Level-Datei ist gültig, die Welt meldet dem Editor Level und
  Entity-Typen; ein Level ohne einen der Bewohner, ohne drei Truhen, ohne genau eine echte Truhe,
  ohne `orin`, `bank`, `tuer` oder feste Ebene wird mit Grund abgelehnt.
- [x] AC-14 (always): Das Spiel zeichnet die Stadt aus `meridian/tiles`, Bewohner und Orin mit den
  Figuren aus Meridian (getönt), Truhen und Bank als Sprites (Rechtecke, wenn sie fehlen); HUD:
  Schlüssel, Fehler; Aussagen und Orins Worte in einem Kasten.
- [x] AC-15 (always): Mindestens 2000 Ticks Update und Draw laufen headless ohne Panic; Bessi wird
  gezeichnet.
- [x] AC-16 (state, manual: braucht ein Fenster): Die Stadt wirkt wie Meridian, nur falsch; wer
  gerade spricht, ist klar.

## Technical notes

- Kamera wie Meridian; Figuren-Sprites `meridian/haendlerin`, `meridian/waechter`, `meridian/orin`,
  mit Tönung unterschieden.
- Tasten: WASD laufen, Space/E sprechen/öffnen/setzen.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Zweimal dieselbe falsche Truhe | jedes Mal ein Fehler |
| Echte Truhe ein zweites Mal | geschieht nichts |
| Tür vor Orins Wahrheit | geschieht nichts |
| Zweiter Besuch mit der anderen Entscheidung | die erste bleibt (`a_second_visit_does_not_overturn_the_decision_about_orin`) |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Das Knochenmark ist der „Erinnerungsknochen“ des GDD | Es ist das Item, das der Knochenhain im Spiel gibt | — |
| Ohne Knochenmark hilft die Mehrheit | Die Kette verlangt das Knochenmark nicht zum Betreten | Der Hinweis wird beiläufig |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_ac02_start_and_walk_five_fields_a_second` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-02 | `ac01_ac02_start_and_walk_five_fields_a_second` (game/src/worlds/inverse_meridian/mod.rs; auch: eine Wand hält Amigo auf) | verified | 5e17742 |
| AC-03 | `ac03_ac04_ac10_statements_majority_and_humming_bones` (game/src/worlds/inverse_meridian/mod.rs), `ac03_ac05_reach_is_one_and_a_half_fields_and_the_box_names_the_chest` | verified | 5e17742 |
| AC-04 | `ac03_ac04_ac10_statements_majority_and_humming_bones` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-05 | `ac05_wrong_chest_traps_right_chest_gives_the_key` (game/src/worlds/inverse_meridian/mod.rs), `ac03_ac05_reach_is_one_and_a_half_fields_and_the_box_names_the_chest` | verified | 5e17742 |
| AC-06 | `ac06_ac07_orin_tells_the_truth_with_the_key_then_the_choice` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-07 | `ac06_ac07_orin_tells_the_truth_with_the_key_then_the_choice` (game/src/worlds/inverse_meridian/mod.rs; auch: nur die erste Entscheidung zählt), `ac07_the_world_completes_three_seconds_after_the_choice_with_its_line` | verified | 5e17742 |
| AC-08 | `ac08_ac09_stars_by_mistakes_and_the_thread_once` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-09 | `ac08_ac09_stars_by_mistakes_and_the_thread_once` (game/src/worlds/inverse_meridian/mod.rs), `inverse_meridian_completion_sets_flag_and_unlocks_archiv` (game/tests/consistency.rs) | verified | 5e17742 |
| AC-10 | `ac03_ac04_ac10_statements_majority_and_humming_bones` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-11 | `ac11_a_reference_player_follows_the_majority_and_forgives` (game/src/worlds/inverse_meridian/mod.rs) | verified | 5e17742 |
| AC-12 | `inverse_meridian_runs_headless_with_talk_and_escape` (game/tests/smoke.rs) | verified | 5e17742 |
| AC-13 | `ac13_the_level_file_is_valid_and_bad_ones_are_rejected` (game/src/worlds/inverse_meridian/mod.rs; auch die Entity-Typen für den Editor) | verified | 5e17742 |
| AC-14 | `ac14_town_figures_and_props_are_drawn_tinted` (game/src/worlds/inverse_meridian/mod.rs; auch Bank-Sprite, getönte Figuren, Rechteck-Rückfall, HUD-Zeilen über `hud_lines`, Kasten bei Rede) | verified | 5e17742 |
| AC-15 | `inverse_meridian_runs_headless_with_talk_and_escape` (game/tests/smoke.rs), Bessi in `ac14_town_figures_and_props_are_drawn_tinted` | verified | 5e17742 |
| AC-16 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Stadt dunkel getönt, Aussage im Kasten lesbar (mit Anführungszeichen); Händler und Wirtin sahen gleich aus, die Bewohner tragen jetzt Namen über dem Kopf. Aufnahme `docs/art/fenster-1080p/inverser_meridian.png`. Nachtrag Claude, 2026-12-05, Vergleich mit Meridian im selben Fenster: dasselbe Pflaster, dieselben Figuren und derselbe Rand wie in Meridian, aber violett-dunkel getönt, ohne Brunnen, und bekannte Gesichter stehen in falschen Rollen (die Händlerin aus Meridian ist hier „Händler“ und „Wirtin“, Orins Figur ist der „Dieb“). Die Stadt wirkt wie Meridian, nur falsch. Wer spricht, ist klar: Der Name steht über dem Kopf, und der Kasten beginnt mit dem Namen („Händler: „Der Schlüssel liegt in der nördlichen Truhe.““). Aufnahmen `inverser_meridian_sprecher.png`, `meridian_vergleich.png` | verified | 5e17742 |

## Summary

> Completed: 2026-12-05

- Welt 12 als `InverseMeridianWorld`: die Stadt aus `assets/levels/inverse_meridian.amigo`, aus
  Meridians Kachelblatt dunkel getönt, mit Bewohnern und Orin in Meridians Figuren (getönt, Namen
  über dem Kopf), Truhen- und Bank-Sprites und Rechteck-Rückfall.
- Fünf Bewohner nennen eine Truhe, zwei lügen; das Knochenmark lässt Lügen summen. Die echte Truhe
  gibt den Archivar-Schlüssel, eine falsche ist eine Falle zurück auf den Start mit Fehlerzähler.
- Mit dem Schlüssel erzählt Orin seine volle Wahrheit (`orin_full_truth`); Bank oder Tür setzen
  `orin_forgiven` bzw. `orin_not_forgiven`, nach 3 Sekunden ist die Welt abgeschlossen (Sterne
  nach Fehlern, einmal der Inverse Faden, der das Archiv entsperrt).
- Level-Validierung mit Gründen, Editor-Anbindung (Level und Entity-Typen), Referenzspieler,
  Headless-Smoke-Test und Fenster-Abnahme der Stadt.

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
- 2026-12-05 (spec-build): Der Referenzspieler hatte zuerst einen eigenen Fehler (legte sein Truhen-Ziel jeden Tick neu an); die Welt selbst war richtig.
