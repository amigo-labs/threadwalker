---
status: implemented
created: 2026-12-05
size: L
design: [threadwalker-spec.md Welt 13, ../scripts/threadwalker-drehbuch.md Welt 13 / Die letzte Konfrontation / Endings, drehbuch-umsetzung.md §3, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [archiv]
---

# Welt 13: Archiv der Gelöschten (Roguelike-Finale und Enden)

## Summary

> Completed: 2026-12-05

- Welt 13 als Roguelike-Lauf durch die Fragment-Räume Sprung, Flucht und Wacht in je nach Lauf anderer Reihenfolge, mit Leben und Archiv-Splittern als Meta-Fortschritt.
- Szene vor dem Kern mit Sevra und Orin je nach früheren Entscheidungen, Gespräch mit Vela und die Wahl zwischen Ende A und dem geheimen Ende B.
- Ende A als Kampf gegen Vela mit Fadenknoten und einmaligen Hilfen, Ende B als Verwandlung; Epilog, Abspann, `archiv_complete` und `all_worlds_complete`.
- Referenzspieler und Durchläufe mit echten Tastenereignissen für beide Enden; alle Zeilen in de und en.

## Context

Der Inverse Meridian (Welt 12) gibt den Inversen Faden, der das Archiv entsperrt (`worlds.ron`).
Das Archiv ist das Finale: laut GDD ein Roguelike aus Fragmenten gelöschter Welten, Permadeath im
Lauf, Meta-Fortschritt zwischen den Läufen, am Ende Vela. Das Drehbuch macht daraus ein Gespräch
(„Kein Kampf. Ein Gespräch.“) und zwei Enden: Ende A „Der Preis“ (Vela öffnen, alle Welten frei,
Amigos Welt und Bessi zerfallen) und das geheime Ende B „Der Weber“ (der Arm wird zur Brücke und
webt eine neue Flickwerk-Welt; Voraussetzung: ein Gegenstand aus jeder Welt). Die
Drehbuch-Umsetzung §3 hängt an Ende A einen Kampf, dessen Härte von Story-Flags abhängt, und lässt
Ende B ohne Kampf in eine Verwandlung übergehen.

Nach Scope-Plan §2 bekommt jede Welt eine Mechanik; das Archiv bekommt den Lauf durch drei
Fragment-Räume mit je einer Mechanik früherer Welten, dazu Gespräch, Wahl und einen kurzen Kampf.

## Scope

### In scope

- Ein Lauf aus drei Fragment-Räumen in je nach Lauf anderer Reihenfolge: **Sprung**
  (Platformer-Fragment aus `assets/levels/archiv.amigo`), **Flucht** (Datenströme ausweichen,
  Shmup-Fragment), **Wacht** (Schatten vom Kern fernhalten, Verteidigungs-Fragment).
- Lebenspunkte je Lauf, Lauf-Ende bei 0, Meta-Fortschritt über Archiv-Splitter (Story-Flags).
- Vor dem Kern: Sevra und Orin je nach früheren Entscheidungen; das Gespräch mit Vela (gekürzt nach
  dem Drehbuch); die Wahl; Kampf (Ende A) oder Verwandlung (Ende B); Epilog und Abspann.

### Out of scope

- Grists Rückkehr als eigene Szene, Bessis Projektionen, Musik, die sich zusammensetzt; mehr als
  drei Raum-Arten; die Weberin im Epilog; ein Spielstand nach dem Ende (das Spiel kehrt zum Loom
  zurück).

## Acceptance criteria

- [x] AC-01 (event): Wenn das Spiel das Archiv betritt, dann beginnt Lauf 1 im ersten von drei
  Räumen; die Reihenfolge Sprung/Flucht/Wacht hängt nur von der Laufnummer ab und ist in Lauf 1, 2
  und 3 jeweils eine andere.
- [x] AC-02 (always): Ein Lauf beginnt mit 3 Leben plus einem je gefundenem Archiv-Splitter
  (`archiv_splitter_sprung`, `archiv_splitter_flucht`, `archiv_splitter_wacht`); fällt er auf 0, dann
  beginnt der nächste Lauf im ersten Raum mit voller Lebenszahl, und der Lauf zählt als verloren.
- [x] AC-03 (always): Sprung: Amigo läuft 4 Felder pro Sekunde, springt mit W/↑/Space knapp drei
  Felder hoch und fällt mit Schwerkraft; feste Felder kommen aus dem Level (Kollision der Engine).
  Fällt er unten aus dem Raum, kostet das ein Leben und er steht wieder auf `player_spawn`. Am
  `ausgang` ist der Raum geschafft.
- [x] AC-04 (always): Flucht: Amigo bewegt sich frei; Datenströme fliegen von rechts nach links.
  Ein Treffer kostet ein Leben und macht ihn eine Sekunde unverwundbar. Nach 12 Sekunden ist der
  Raum geschafft.
- [x] AC-05 (always): Wacht: Acht Schatten laufen von links und rechts auf den Kern zu; Aktion
  löscht den nächsten Schatten in Reichweite. Jeder Schatten, der den Kern erreicht, kostet ein
  Leben. Ist der letzte Schatten fort, ist der Raum geschafft.
- [x] AC-06 (event): Wenn Amigo in einem Raum den Splitter berührt (Sprung: auf einem schweren
  Sims, `splitter`; Flucht: erscheint nach 6 Sekunden für 3 Sekunden; Wacht: der fünfte Schatten
  trägt ihn), dann wird der Splitter-Flag des Raums gesetzt; er bleibt über Läufe und Spielstände.
- [x] AC-07 (event): Wenn der dritte Raum geschafft ist, dann folgt die Szene vor dem Kern: eine
  Zeile von Sevra, wenn `sevra_allied`, und eine von Orin je nach `orin_forgiven` /
  `orin_not_forgiven`; danach das Gespräch mit Vela, Zeile für Zeile mit Aktion.
- [x] AC-08 (event): Wenn das Gespräch endet, dann steht die Wahl: „Vela öffnen“ (Ende A) immer;
  „Weben“ (Ende B) nur, wenn das geheime Ende offen ist, sonst ausgegraut mit Hinweis.
- [x] AC-09 (always): Das geheime Ende ist offen, wenn alle elf Gegenstände der Welten 2–12
  (`gravitit_crystal` … `inverse_thread`) im Inventar liegen und alle drei Archiv-Splitter gefunden
  sind; dann wird `secret_ending_available` gesetzt.
- [x] AC-10 (event): Wenn Ende A gewählt wird, dann wird `ending_a_chosen` gesetzt und der Kampf
  beginnt: Vela (8 Treffer, mit `four_worlds_lost` 10) feuert Datenkugeln; leuchtende Fadenknoten
  erscheinen nacheinander, und Aktion an einem Knoten zieht den Faden (ein Treffer an Vela). Amigo
  hat 5 Leben; bei 0 beginnt der Kampf von vorn und zählt als Fehlschlag.
- [x] AC-11 (always): Hilfen im Kampf sind je ein Moment (Drehbuch-Umsetzung §3): mit
  `sevra_allied` löscht Sevra einmal alle Kugeln, mit `orin_forgiven` heilt Orin einmal zwei Leben,
  wenn Amigo bei einem steht; mit `glaszeit_saved_child` fliegen die Kugeln langsamer, mit
  `glaszeit_saved_klangwesen` schneller.
- [x] AC-12 (event): Wenn Ende B gewählt wird, dann wird `ending_b_chosen` gesetzt, und ohne Kampf
  folgt die Verwandlung (Regenbogen-Arm) und der Epilog B.
- [x] AC-13 (event): Wenn Vela ihren letzten Treffer bekommt, dann folgt Epilog A; nach der letzten
  Epilog-Zeile und dem Abspann ist das Archiv abgeschlossen: `archiv_complete`, und
  `all_worlds_complete`, wenn damit alle 13 Welten abgeschlossen sind.
- [x] AC-14 (always): Sterne nach verlorenen Läufen plus Kampf-Fehlschlägen: 0 → 3, höchstens 2
  → 2, mehr → 1.
- [x] AC-15 (always): Ein Referenzspieler, der nur Tasten drückt, schafft einen Lauf durch alle drei
  Räume ohne Leben zu verlieren, und gewinnt den Kampf.
- [x] AC-16 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom; der
  Splitter-Fortschritt bleibt.
- [x] AC-17 (always): Die Level-Datei ist gültig, die Welt meldet dem Editor Level und
  Entity-Typen; ein Level ohne eine der Entities, mit falscher Feldgröße oder ohne feste Ebene wird
  mit Grund abgelehnt.
- [x] AC-18 (always): Das Spiel zeichnet die Räume aus `archiv/tiles`, Amigo, Schatten, Kern,
  Splitter, Datenkugeln, Fadenknoten und Vela als Sprites (Rechtecke, wenn sie fehlen); HUD: Lauf,
  Leben, Raum; im Gespräch Sprecher und Zeile, alle Texte de und en.
- [x] AC-19 (always): Mindestens 3000 Ticks Update und Draw mit Tasten laufen headless ohne Panic;
  Bessi wird gezeichnet (außer nach Ende A im Epilog, wo sie sich auflöst).
- [x] AC-20 (state, manual: braucht ein Fenster): Die drei Räume sind auf einen Blick zu
  unterscheiden; Vela, Kugeln und Fadenknoten sind im Kampf klar zu erkennen; Gespräch und Epilog
  sind lesbar.

## Technical notes

- Raum ohne Kamera: links oben bei (0, 7) im Entwurfsbereich, 15×8 Felder zu 32 Pixeln.
- Level `archiv.amigo`: Ebenen `boden` (Hintergrund aller Räume), `fels` (fest, Sprung-Raum);
  Entities `player_spawn`, `ausgang`, `splitter` (Sprung), `kern` (Wacht), `vela` (Kampf).
- Zufall: ein kleiner LCG mit festem Samen je Lauf bzw. Kampfversuch, damit Läufe
  reproduzierbar sind.
- Gesprächs- und Epilog-Zeilen sind Locale-Keys in Konstantenlisten; ein eigener Test prüft sie in
  beiden Sprachen (Gotcha: Locale-Scanner).
- Tasten: WASD/Pfeile laufen, W/↑/Space springen (Sprung), Space/E Aktion und weiter, A/D oder
  1/2 wählen.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Splitter schon gefunden | liegt nicht mehr im Raum (Wacht: der fünfte Schatten ist normal) |
| Ende B gewählt, obwohl gesperrt | geschieht nichts, Hinweis bleibt |
| Leben fällt im Kampf auf 0, während Orin noch nicht geheilt hat | Orin heilt zuerst (bei 1 Leben), erst danach kann der Kampf verloren gehen |
| Archiv ein zweites Mal abgeschlossen | Flags bleiben, Sterne als Bestwert |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Das geheime Ende braucht zusätzlich die drei Archiv-Splitter | Die Item-Kette ist linear: Wer das Archiv erreicht, hält alle elf Gegenstände. Das Drehbuch zählt „alle dreizehn“; der des Archivs sind die Splitter, sonst wäre das Ende nicht geheim | gering |
| Der Kampf gehört nur zu Ende A | Drehbuch-Umsetzung §3: Ende B ist Verwandlung statt Kampf | — |
| Splitter als Story-Flags statt eigener Spielstand-Felder | Kein neues Spielstandformat (Stopping point); Flags werden schon gespeichert | — |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_runs_start_in_the_first_room_and_reorder` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-02 | `ac02_lives_grow_with_shards_and_a_lost_run_starts_over` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-03 | `ac03_leap_walks_jumps_falls_and_exits`, `ac03_a_short_tap_jumps` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-04 | `ac04_flight_hits_cost_a_life_and_twelve_seconds_clear` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-05 | `ac05_watch_shadows_cost_lives_and_strikes_erase_them` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-06 | `ac06_each_room_holds_a_shard_that_stays`, `ac06_the_leap_shard_is_reachable_by_keys`, `ac06_the_flight_shard_is_gone_after_nine_seconds` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-07 | `ac07_the_scene_before_the_core_depends_on_earlier_choices` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-08 | `ac08_ac09_weaving_needs_every_item_and_every_shard` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-09 | `ac08_ac09_weaving_needs_every_item_and_every_shard`, `ac12_weaving_transforms_without_a_fight` (game/src/worlds/archiv/mod.rs), `archiv_secret_items_are_the_world_chain` (game/tests/consistency.rs) | verified | b80d61d |
| AC-10 | `ac10_vela_takes_hits_from_pulled_threads_and_a_lost_fight_restarts` (game/src/worlds/archiv/mod.rs; auch: Vela feuert selbst Kugeln), `ac10_a_knot_at_amigos_body_can_be_pulled_not_only_at_his_feet`, `ac10_knots_never_appear_at_velas_emitter` | verified | b80d61d |
| AC-11 | `ac11_helpers_are_one_moment_each` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-12 | `ac12_weaving_transforms_without_a_fight`, `ac12_the_secret_ending_plays_through_with_real_keys` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-13 | `ac13_ac14_the_last_hit_leads_through_the_epilogue_to_the_end` (game/src/worlds/archiv/mod.rs), `archiv_completion_sets_flag_and_its_flags_are_registered` (game/tests/consistency.rs) | verified | b80d61d |
| AC-14 | `ac13_ac14_the_last_hit_leads_through_the_epilogue_to_the_end` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-15 | `ac15_a_reference_player_clears_a_run_and_wins_the_fight` (drei Flag-Kombinationen), `ac15_the_bot_survives_every_order_of_rooms`, `ac15_the_whole_archive_plays_through_with_real_keys` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-16 | `archiv_runs_headless_with_keys_and_escape` (game/tests/smoke.rs) | verified | b80d61d |
| AC-17 | `ac17_the_level_file_is_valid_and_bad_ones_are_rejected` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-18 | `ac18_ac19_every_phase_draws_and_falls_back_to_rectangles` (auch Kacheln aus `archiv/tiles` und Amigo-Sprite), `ac18_line_keys_exist_in_both_languages` (game/src/worlds/archiv/mod.rs), `archiv_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | verified | b80d61d |
| AC-19 | `archiv_runs_headless_with_keys_and_escape` (game/tests/smoke.rs), Bessi in `ac18_ac19_every_phase_draws_and_falls_back_to_rectangles` (game/src/worlds/archiv/mod.rs) | verified | b80d61d |
| AC-20 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Sprung (Flickwerk-Fels, Splitter auf dem Sims, Portal), Flucht (blaues Datenraster, rote Kugeln), Wacht (Kern, Schatten) klar verschieden; Vela, Kugeln und Fadenknoten im Kampf gut zu sehen; Gespräch, Epilog A/B und Abspann lesbar. Phasen nach dem ersten Raum über einen lokalen Startschalter aufgenommen, der nicht eingecheckt ist. Aufnahmen `docs/art/fenster-1080p/archiv_*.png`. Den Sprung-Raum per Tasten im Fenster ohne Lebensverlust geschafft (dabei der Fehler mit kurzen Tipps aufgefallen); beide Enden laufen in `ac15_the_whole_archive_plays_through_with_real_keys` und `ac12_the_secret_ending_plays_through_with_real_keys` mit echten Tastenereignissen über `update` vom Betreten bis zum Abschluss. Nachtrag Claude, 2026-12-05, Handprobe ohne Startschalter (Spielstand mit allen Gegenständen, Loom → Archiv, nur Tasten, mit P zwischen den Schritten pausiert): zweimal Sprung, Flucht und Wacht hintereinander geschafft, dabei den Splitter der Wacht geholt; danach Gespräch mit Vela, Wahl (Weben gesperrt, „dir fehlen noch Fäden“) und Kampf „Vela öffnen“. Den Kampf habe ich mehrfach bis Vela 1–2 gebracht, aber nicht gewonnen: Mit Standbildern im Sekundenabstand weiche ich den gezielten Schüssen nicht zuverlässig aus. Zweiter Nachtrag (nach den beiden Behebungen, mit einer Sehhilfe, die aus zwei kurz aufeinanderfolgenden Aufnahmen Lage und Richtung der Kugeln ausliest; gesteuert weiter nur mit Tasten): Lauf auf Anhieb geschafft (Splitter der Wacht), Gespräch, „Vela öffnen“, Kampf mit 2 Leben übrig gewonnen; Epilog A Zeile für Zeile, Abspann „Ende A – Der Preis“, danach zurück im Loom. Gefunden und behoben: Knoten zählten nur an den Füßen, ein Knoten konnte an Velas Kugelquelle liegen. Dritter Nachtrag: Ende B von Hand – alle drei Splitter in den Räumen geholt (Sprung über die Stufe auf den Sims, Flucht im Zeitfenster, Wacht am goldenen Schatten), danach ein Lauf ohne Treffer, Wahl „Weben – eine neue Welt aus allen Fäden“ (freigeschaltet), Verwandlung, Epilog B, Abspann „Ende B – Der Weber“, zurück im Loom. Aufnahmen `archiv_vela_hand.png`, `archiv_wahl_hand.png`, `salbe_kampf.png`, `archiv_hand_sieg.png`, `archiv_hand_epilog.png`, `archiv_hand_abspann.png`, `archiv_hand_loom.png`, `archiv_hand_wahl_weben.png`, `archiv_hand_epilog_b.png`, `archiv_hand_abspann_b.png`, `archiv_hand_loom_b.png` | verified | b80d61d |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: Die letzte Kampfstufe schießt den Ring halb so oft und die Spirale seltener als
  zuerst geplant: Der Referenzspieler kam sonst nicht mehr an die Fadenknoten heran.
- 2026-12-05: Ende A heißt im Spiel „Vela öffnen“, Ende B „Weben“, wie im Drehbuch. Die GDD-Option
  „eigene Welt wiederherstellen, alle anderen zerstören“ steht im Drehbuch nicht mehr und kommt
  nicht.
- 2026-12-05 (Handprobe im Fenster): Ein Fadenknoten zählte nur in 24 Pixeln um Amigos Füße. Wer
  ihn mit dem Körper berührte, zog nichts und lief weiter ins Kugelfeuer. Jetzt zählt der Abstand
  zur ganzen Figur, von den Füßen bis zum Kopf. Treffer durch Kugeln zählen weiter nur an den
  Füßen (kleine Trefferzone, wie im Genre üblich).
- 2026-12-05 (Handprobe im Fenster): In der letzten Stufe lag ein Fadenknoten direkt unter Vela,
  wo die Spirale entsteht; dort war er mit einem Leben nicht zu holen. Knoten halten jetzt
  2,5 Felder Abstand von der Kugelquelle.
