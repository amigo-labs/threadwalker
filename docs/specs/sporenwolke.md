---
status: todo
created: 2026-12-01
size: M
design: [threadwalker-spec.md Welt 7, scope-vertical-slice-plan.md §2 §4 §6]
worlds: [sporenwolke]
---

# Welt 7: Die Sporenwolke (Sammeln mit Ködern)

## Context

Der Amboss (Welt 6) gibt die Eisenblüte, die die Sporenwolke auf dem Loom entsperrt. Die
Sporenwolke ist noch der „Coming soon“-Platzhalter. Sie gibt das Sporenecho, das die Frequenz
entsperrt (`worlds.ron`).

Laut GDD fängt Amigo Symbionten nicht im Kampf, sondern mit einem Ködersystem: Er pflanzt die
richtige Pilzsorte und wartet. Gebundene Symbionten haben Fähigkeiten, die in der Welt weiterhelfen.
Nach dem Scope-Plan §2 (breadth-first) bekommt die Welt **eine** Mechanik mit drei Symbionten statt
32:

- Amigo legt einen Köder, weicht zurück und wartet.
- Der passende Symbiont kommt aus seinem Nest und frisst.
- Solange er frisst, schleicht Amigo heran und bindet ihn mit dem Arm.
- Der erste gebundene Symbiont leuchtet und macht dunkle Felder begehbar. Der zweite gräbt und
  räumt Geröll weg. Der dritte trägt das Sporenecho.

Die Nutzerin bzw. der Nutzer hat am 2026-12-01 „weiter“ gesagt, ohne Rückfragen zu wollen. Offene
Punkte stehen deshalb als begründete Annahmen unten.

Begriffe:

- **Feld**: ein 16×16-Tile. **Amigos Feld**: das Feld, in dem sein Mittelpunkt liegt.
- **Abstand in Feldern**: euklidischer Abstand zweier Punkte in Pixeln geteilt durch 16. Bezugspunkte
  sind Amigos Mittelpunkt, die Position des Symbionten und bei Köder und Nest die Feldmitte.
- **Köder**: eine von drei Pilzsorten (Glutkappe, Blauling, Goldröhrling), die auf einem Feld liegt.
  Es liegt höchstens ein Köder zugleich, damit immer klar ist, auf welchen Köder ein Symbiont
  reagiert.
- **Bindereichweite**: höchstens 1,5 Felder zwischen Amigo und einem fressenden Symbionten.
- **Nest**: das Heimatfeld eines Symbionten. Es trägt die Farbe seines Köders.
- **Symbiont**: Leuchter (mag Glutkappe), Gräber (mag Blauling), Echo (mag Goldröhrling).
- **Zustände eines Symbionten**: im Nest, unterwegs zum Köder, frisst, auf dem Heimweg, gebunden.
  Es gibt nur einen Heimweg-Zustand, egal ob der Symbiont verscheucht wurde oder ruhig heimkehrt.
  Auf dem Heimweg reagiert er auf nichts.
- **Verscheucht**: Ein Symbiont tritt den Heimweg an, weil Amigo ihm unterwegs zu nahe kam. Nur das
  erhöht den Verscheucht-Zähler.
- **Ruhezeit**: 2 Sekunden nach der Ankunft im Nest, in denen der Symbiont nicht angelockt werden
  kann. Sie verhindert, dass er ohne Zutun des Spielers immer wieder losfliegt und verscheucht wird.
- **Geschwindigkeiten**: Amigo 60 px/s, Symbiont zum Köder 40 px/s, auf dem Heimweg 80 px/s.
- **Sperrend** sind Riesenpilze (Wände), dunkle Felder ohne gebundenen Leuchter und Geröll ohne
  gebundenen Gräber.

## Scope

### In scope

- Ein Pilzwald in einem Level mit drei Nestern, dunklen Feldern und Geröll.
- Köder wählen und legen, Symbionten anlocken, binden.
- Zwei Fähigkeiten gebundener Symbionten (Leuchten, Graben), die den Weg zum nächsten Nest öffnen.
- Sterne nach Anzahl verscheuchter Symbionten. Das Sporenecho gibt es nur beim Erstabschluss.
- Bessi ist dabei. Alle Texte stehen in `de.ron` und `en.ron`.

### Out of scope

- 32 Symbionten und das Geheimgebiet (GDD) — because nach breadth-first reichen drei, die die
  Mechanik und ihre Verkettung zeigen.
- Symbionten-Fähigkeiten in anderen Welten und im Spielstand — because das wäre eine Änderung am
  Spielstandformat (Stopping point) und braucht eine eigene Spec. Gebundene Symbionten gelten nur
  für den laufenden Besuch.
- Pilzzucht mit Lebend-Samen und Tiefenwasser (GDD) — because die Daten sehen nur die Eisenblüte als
  Schloss vor. Weitere Abhängigkeiten änderten Daten über diese Welt hinaus.
- Achievement „Kreatur gebunden“ (`on_creature_bound`) — because Welten haben keinen Zugriff auf die
  Achievements und es gibt dazu keine Achievement-Daten. Das bleibt `TODO(M3)`.
- Licht-, Audio- und Post-Processing-Profil — because diese `TODO(M3)`-Systeme sind in keiner Welt
  verdrahtet.
- Rewind — because die Welt hat keinen Fehlschlag-Zustand, ein Symbiont kommt einfach wieder.
- Level aus RON — because alle bisherigen Welten bauen ihr Level im Code.

## Acceptance criteria

- [ ] AC-01 (event): Wenn der Spieler die Sporenwolke vom Loom aus betritt, dann startet das Spiel
  die echte Welt statt des „Coming soon“-Platzhalters. Amigo steht am Start, kein Symbiont ist
  gebunden, es liegt kein Köder, die Glutkappe ist gewählt und der Verscheucht-Zähler steht auf 0.
- [ ] AC-02 (always): Das Spiel lässt Amigos Kollisionsbox nie in ein sperrendes Feld eintreten.
- [ ] AC-03 (event): Wenn der Spieler 1, 2 oder 3 drückt, dann ist Glutkappe, Blauling bzw.
  Goldröhrling als Köder gewählt. Ein schon liegender Köder ändert sich dadurch nicht.
- [ ] AC-04 (event): Wenn der Spieler die Aktions-Taste (Leertaste oder E) drückt und gerade kein
  Symbiont frisst, dann liegt der gewählte Köder auf Amigos Feld. Ein vorher gelegter Köder
  verschwindet. Ein Symbiont, der zu ihm unterwegs war, tritt den Heimweg an, ohne als verscheucht
  zu zählen.
- [ ] AC-20 (state): Solange ein Symbiont frisst, legt die Aktions-Taste keinen Köder. Außerhalb der
  Bindereichweite bleibt sie ohne Wirkung auf Köder und Symbiont, und das Spiel zeigt den Hinweis,
  näher heranzugehen.
- [ ] AC-05 (event): Wenn ein Symbiont im Nest ist, seine Ruhezeit vorbei ist, ein Köder seiner Sorte
  höchstens 6 Felder von seinem Nest liegt, Amigo mindestens 4 Felder vom Köder und mindestens
  3 Felder vom Nest entfernt steht, dann bricht der Symbiont auf. Einmal unterwegs, fliegt er mit 40 px/s geradlinig zum Köder,
  auch wenn Amigo danach näher an den Köder herangeht.
- [ ] AC-06 (state): Solange der Köder nicht zur Sorte passt, weiter als 6 Felder vom Nest liegt, Amigo
  näher als 4 Felder am Köder oder näher als 3 Felder am Nest steht oder die Ruhezeit läuft, bricht
  ein Symbiont im Nest nicht auf.
- [ ] AC-07 (event): Wenn Amigo einem Symbionten, der unterwegs zum Köder ist, näher als 3 Felder
  kommt, dann tritt der Symbiont den Heimweg an (80 px/s). Der Verscheucht-Zähler steigt um 1, der
  Köder bleibt liegen. Nach Ankunft und Ruhezeit kann er erneut angelockt werden.
- [ ] AC-08 (event): Wenn ein Symbiont den Köder erreicht, dann frisst er 5 Sekunden lang. In dieser
  Zeit lässt er sich von Amigos Nähe nicht stören. Das ist das Zeitfenster zum Binden und damit der
  Kern der Mechanik.
- [ ] AC-09 (event): Wenn der Spieler die Aktions-Taste drückt, während ein fressender Symbiont
  in Bindereichweite ist, dann ist dieser Symbiont gebunden und der Köder verbraucht. Derselbe
  Tastendruck legt keinen neuen Köder (AC-20).
- [ ] AC-10 (event): Wenn ein Symbiont 5 Sekunden gefressen hat, ohne gebunden zu werden, dann ist der
  Köder verbraucht und der Symbiont tritt den Heimweg an. Das zählt nicht als verscheucht.
- [ ] AC-11 (state): Solange der Leuchter gebunden ist, sind dunkle Felder begehbar. Solange der Gräber
  gebunden ist, ist Geröll begehbar. Beides gilt bis zum Ende des Besuchs.
- [ ] AC-12 (always): Für das Level gilt:
  - Das Leuchter-Nest ist vom Start aus anlockbar, ohne dunkle Felder oder Geröll zu betreten.
  - Das Gräber-Nest ist nur anlockbar, wenn dunkle Felder begehbar sind.
  - Das Echo-Nest ist nur anlockbar, wenn zusätzlich Geröll begehbar ist.

  „Anlockbar“ heißt: Es gibt ein erreichbares Köder-Feld höchstens 6 Felder vom Nest und ein
  erreichbares Feld mindestens 4 Felder von diesem Köder-Feld entfernt.
- [ ] AC-19 (event): Wenn ein Spieler nacheinander für Leuchter, Gräber und Echo den passenden Köder
  legt, zurückweicht, wartet und in der Fresszeit bindet, dann schließt das Spiel die Welt mit
  3 Sternen ab. Ein geskripteter Durchlauf über die echten Eingaben prüft so, dass das Level
  lösbar ist, einschließlich Weg zum Binden innerhalb der 5 Sekunden.
- [ ] AC-13 (event): Wenn das Echo gebunden wird, dann schließt das Spiel die Welt ab. Sterne nach
  Verscheucht-Zähler: 0 = 3, 1–2 = 2, mehr als 2 = 1. Die Schwellen sind dieselben wie in Kabinett,
  Meer und Amboss. Verscheuchen ist der einzige Fehler, den die Mechanik kennt, darum misst es die
  Sterne.
- [ ] AC-14 (event): Wenn die Sporenwolke abgeschlossen wird und sie vorher noch nicht als
  abgeschlossen galt, dann gilt danach:
  - Ein Sporenecho liegt im Inventar.
  - Das Flag `sporenwolke_complete` ist gesetzt.
  - Die Frequenz ist auf dem Loom nicht mehr gesperrt.

  Ein Abschluss einer bereits abgeschlossenen Welt legt kein Sporenecho dazu.
- [ ] AC-15 (event): Wenn der Spieler Escape drückt und weder Journal noch Inventar offen ist, dann
  kehrt das Spiel ohne Abschluss, Belohnung oder Flag zum Loom zurück.
- [ ] AC-16 (always): Das Spiel zeichnet Bessi in der Sporenwolke. Alle Texte der Welt (Name des
  gewählten Köders, Verscheucht-Zähler, Meldungen beim Binden und Verscheuchen, Steuerungshinweis)
  kommen aus Locale-Keys, die es in Deutsch und Englisch gibt. Keys, die nicht als Literal im Code
  stehen, prüft ein eigener Test.
- [ ] AC-17 (event): Wenn das Spiel headless in die Sporenwolke geht und mindestens 600 Ticks lang
  Update und Draw läuft, mit Köderwahl, Köderlegen und Bewegung, dann tritt keine Panic auf. Escape
  führt zurück zum Loom.
- [ ] AC-21 (always): Das Spiel zeichnet die Sporenwolke mit Feldern von 32×32 Pixeln.
  Geschwindigkeiten und Reichweiten bleiben in Feldern gemessen gleich: Amigo läuft 3,75 Felder pro
  Sekunde, ein Symbiont fliegt mit 2,5 an und mit 5 heim, und alle Kriterien oben, die in Feldern
  rechnen, gelten unverändert.
- [ ] AC-22 (always): Die Kamera folgt Amigo und zeigt nie etwas außerhalb der Karte: Der Bildrand
  liegt immer innerhalb der Karte (1024×576 Pixel bei 640×360 Bildgröße).
- [ ] AC-23 (always): Sind die Sprites der Sporenwolke geladen, zeichnet das Spiel damit Waldboden,
  Riesenpilze, dunkle Durchgänge, Geröll, Nester, Köder, Symbionten und Amigo. Fehlt ein Sprite,
  zeichnet es an derselben Stelle farbige Rechtecke wie bisher, statt nichts zu zeichnen.
- [ ] AC-24 (state): Solange Amigo läuft, spielt seine Lauf-Animation; steht er, die
  Stand-Animation. Läuft er nach links, ist er gespiegelt.
- [ ] AC-25 (always): Amigo ist 64 Pixel hoch, der untere Rand seines Sprites liegt am unteren Rand
  der Kollisionsbox. Ein Riesenpilz ist 48 Pixel hoch und steht auf seinem Feld. Was weiter unten
  steht, verdeckt, was weiter oben steht: Amigo vor einem Pilz verdeckt ihn, hinter einem Pilz
  wird er verdeckt.
- [ ] AC-26 (always): Für jeden Sprite-Namen, den die Sporenwolke verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`. Die Dateien der Symbionten enthalten den Tag `huepf`.
- [ ] AC-27 (state, manual: braucht ein Fenster): Solange die Sporenwolke in einem Fenster läuft,
  sind Wald, Nester, Köder, Symbionten und Amigo als Pixel-Art zu sehen (keine Rechtecke), der
  Köder-Ring und die Texte bleiben lesbar.
- [ ] AC-18 (state, manual: Spielgefühl): Solange jemand, der die Spec nicht kennt, die Sporenwolke
  spielt, findet er ohne Erklärung heraus, welcher Köder zu welchem Nest gehört und dass er
  zurückweichen muss. Er bindet den ersten Symbionten in höchstens 5 Minuten.

## Technical notes

- Bewegung, Kollision, Kamera und Companion-Position wie im Meer.
- Symbionten bewegen sich geradlinig und ignorieren das Gelände (sie schweben als Sporenwesen).
- „Vorher noch nicht abgeschlossen“ heißt: `sporenwolke` fehlt in `worlds_completed`.
- Die Aktions-Taste wirkt erst, nachdem sie seit dem Betreten einmal losgelassen wurde (Gotcha in
  `AGENTS.md`: Space betritt die Welt aus dem Loom). Sie wirkt pro Tastendruck, nicht beim Halten.
- Reihenfolge in einem Tick: Escape → Köderwahl → Bewegung → Aktion (Binden vor Legen) →
  Symbionten.

## Edge cases

| Scenario | Expected behavior |
| -------- | ----------------- |
| Falscher Köder direkt neben einem Nest | Der Symbiont bleibt im Nest (AC-06) |
| Amigo bleibt neben dem Köder stehen | Kein Symbiont kommt, bis Amigo 4 Felder Abstand hat (AC-06) |
| Amigo nähert sich einem fressenden Symbionten | Er flieht nicht (AC-08), Binden ist möglich (AC-09) |
| Aktions-Taste neben fressendem Symbionten | Binden, kein neuer Köder (AC-09) |
| Neuer Köder, während ein Symbiont zum alten unterwegs ist | Er kehrt um, zählt nicht als verscheucht (AC-04) |
| Aktions-Taste knapp außerhalb der Bindereichweite, während ein Symbiont frisst | Kein neuer Köder, der Symbiont frisst weiter, Hinweis „näher heran“ (AC-20) |
| Amigo wartet direkt am Nest, weit weg vom Köder | Der Symbiont bricht nicht auf und wird nicht verscheucht, bis Amigo 3 Felder Abstand zum Nest hat |
| Köder passt zu einem schon gebundenen Symbionten | Nichts passiert, der Köder bleibt liegen |
| Köder liegt auf dem Nest-Feld | Der Symbiont bricht auf und frisst sofort (Abstand 0), sofern Amigo 4 Felder entfernt ist |
| Amigo steht still nahe der Flugbahn, der Symbiont wurde verscheucht | Nach Heimweg und Ruhezeit bricht er erneut auf und wird erneut verscheucht. Der Zähler steigt dann höchstens alle paar Sekunden, die Meldung zeigt dem Spieler den Grund |
| Passender Köder wird gelegt, während der Symbiont auf dem Heimweg ist | Er fliegt erst heim und bricht nach der Ruhezeit auf |
| Wiederholung nach Erstabschluss | Kein zweites Sporenecho (AC-14) |

## Assumptions

| Assumption | Reason | Risk |
| ---------- | ------ | ---- |
| Drei Symbionten in fester Reihenfolge | Zeigt Mechanik und Verkettung in 10–15 Minuten | Wenig Sammel-Gefühl gegenüber dem GDD |
| Köder sind unbegrenzt | Ohne Ressourcen-Druck bleibt die Welt ein Ton-Kontrast (Scope-Plan §6: Levity). Probieren ist frei, nur Ungeduld (Verscheuchen) kostet Sterne | Keine |
| Tasten 1/2/3 und Leertaste/E | Direkte Wahl ohne Durchschalten. Leertaste/E ist die Aktions-Taste wie im Meer | Leertaste betritt auch die Welt, siehe Technical notes |
| Nest in Köderfarbe als einziger Hinweis | Lesbar ohne Text, prüft AC-18 | Farbsehschwäche: Formen wären besser |
| Werte (6 / 4 / 3 / 1,5 Felder, 5 s) | Startwerte für den Playtest, als Konstanten anpassbar | Balancing |
| Gebundene Symbionten gelten nur im laufenden Besuch | Kein neues Spielstandformat | Fähigkeiten in anderen Welten fehlen noch |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_initial_state` (game/src/worlds/sporenwolke/mod.rs), `sporenwolke_runs_headless_with_bait_and_escape` (game/tests/smoke.rs) | built |        |
| AC-02 | `ac02_ac11_dark_and_rubble_block_until_symbiont_is_bound` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-03 | `ac03_number_keys_select_bait_without_changing_lying_bait` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-04 | `ac04_new_bait_replaces_old_and_sends_symbiont_home_unscared` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-05 | `ac05_matching_bait_in_range_lures_at_fixed_speed_in_a_straight_line` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-06 | `ac06_wrong_bait_far_bait_near_amigo_or_rest_keeps_symbiont_home` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-07 | `ac07_approaching_symbiont_is_scared_by_amigo_and_can_return_later` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-08 | `ac08_eating_symbiont_ignores_amigo_for_five_seconds` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-09 | `ac09_action_in_range_binds_and_does_not_place_bait` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-10 | `ac10_unbound_symbiont_finishes_eating_and_goes_home_unscared` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-11 | `ac02_ac11_dark_and_rubble_block_until_symbiont_is_bound` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-12 | `ac12_nests_open_up_one_after_another` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-13 | `ac13_binding_the_echo_completes_with_stars_by_scared_count` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-14 | `ac14_spore_echo_only_on_first_completion` (game/src/worlds/sporenwolke/mod.rs), `sporenwolke_completion_sets_flag_and_unlocks_frequenz` (game/tests/consistency.rs) | built |        |
| AC-15 | `sporenwolke_runs_headless_with_bait_and_escape` (game/tests/smoke.rs) | built |        |
| AC-16 | `ac16_bessi_has_a_position`, `ac16_indirect_locale_keys_exist_in_both_languages` (game/src/worlds/sporenwolke/mod.rs), `locale_files_have_identical_key_sets`, `locale_keys_used_in_code_exist` (game/tests/consistency.rs) | built |        |
| AC-17 | `sporenwolke_runs_headless_with_bait_and_escape` (game/tests/smoke.rs) | built |        |
| AC-18 |      | open   |        |
| AC-19 | `ac19_scripted_playthrough_binds_all_three_with_three_stars` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-20 | `ac20_action_places_no_bait_while_a_symbiont_eats` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-21 | `ac21_fields_are_32_pixels_and_speeds_keep_their_field_values` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-22 | `ac22_camera_never_shows_anything_outside_the_map` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-23 | `ac23_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-24 | `ac24_animation_and_mirroring_follow_the_movement` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-25 | `ac25_figures_stand_on_their_field_and_lower_ones_cover_higher_ones` (game/src/worlds/sporenwolke/mod.rs) | built |        |
| AC-26 | `sporenwolke_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-27 | manual: Claude checked Wald, Nest, Köder mit Ring, Symbiont (Anflug, Fressen, gebunden), hellen Durchgang, Geröll und Texte im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahmen `docs/art/fenster-1080p/sporenwolke_sprites_*.png`. Bewegung nur in Standbildern, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-01: Ohne Rückfrage spezifiziert („weiter“). Die Entscheidungen stehen als Annahmen oben.
- 2026-12-01 (Sichtprüfung beim Bau): AC-04 geändert und AC-20 ergänzt. Ursprünglich legte die
  Aktions-Taste außerhalb der Bindereichweite einen neuen Köder und schickte den fressenden
  Symbionten heim. In der Sichtprüfung ist genau das passiert: ein Tastendruck knapp zu früh
  zerstörte den Moment, auf den die Mechanik hinarbeitet. Jetzt legt die Taste während des Fressens
  keinen Köder.
- 2026-12-01 (spec-build): Im roten Lauf sofort grün waren `ac01_initial_state` (Startzustand aus
  dem Konstruktor), `ac02_ac11_…` (Kollision und Begehbarkeit standen schon im Rumpf) und
  `ac12_…` (prüft die Karten-Daten). `sporenwolke_completion_sets_flag_and_unlocks_frequenz` war
  sofort grün, weil Flag und Loom-Entsperrung bestehendes Verhalten sind.
- 2026-12-01 (spec-build): Der Smoke-Test lief erst grün, nachdem die Welt registriert war. Den roten
  Lauf habe ich nachgeholt, indem ich die Registrierung kurz entfernt habe.
- 2026-12-01 (spec-build): Um den Köder liegt ein Punktring im Abstand von 4 Feldern. Er ist rot,
  solange Amigo zu nah steht, und grün, sobald ein Symbiont aufbrechen kann. Über einem fressenden
  Symbionten schrumpft ein Balken mit der Fresszeit. Beides hilft AC-18.
- 2026-12-01 (spec-build): Gebundene Symbionten schweben Amigo hinterher. Das ist nur Darstellung.
- 2026-12-01 (spec-build): Die Aktions-Taste wirkt pro Tastendruck. Ein aus dem Loom gehaltenes
  Space löst deshalb nichts aus, ein eigenes Entsperren wie im Meer ist nicht nötig.
- 2026-12-01 (Review): AC-05 und AC-06 ergänzt: Der Symbiont bricht nur auf, wenn Amigo auch
  mindestens 3 Felder vom Nest entfernt steht. Vorher verscheuchte ein geduldig am Nest wartender
  Spieler ihn alle zwei Sekunden und verlor Sterne, fast ohne es zu sehen. Regressionstest:
  `waiting_next_to_the_nest_does_not_scare_in_a_loop`.
- 2026-12-01 (Review): Der Köder-Ring ist grau, wenn kein ungebundener Symbiont auf diesen Köder
  reagieren kann (falsche Sorte für die Lichtung oder zu weit vom Nest). Vorher war er auch dann
  grün. Test: `bait_ring_hint_knows_whether_anyone_can_come`.
- 2026-12-01 (Review): Grenzwerte (genau 6 und 4 Felder), Köder-Ersatz derselben Sorte und die
  Kollision an einer Pilz-Ecke sind jetzt eigene Testfälle. Offen bleibt: Kein Test prüft die
  Tastenbelegung selbst (1/2/3, E). Die Unit-Tests treiben die Logik ohne Tastatur, und der
  Smoke-Test kann den Welt-Zustand nicht einsehen.
- 2026-12-01 (Revision, ADR-002 Schritt 3): Die Sporenwolke bekommt 32-Pixel-Felder und geladene
  Sprites (AC-21 bis AC-27), nach dem Vorbild des Meeres. Annahmen ohne Rückfrage („Weiter ja“):
  Die Karte bleibt gleich (32×18 Felder), also sieht man 20×11 statt 30×17 Felder; Riesenpilze
  sind 48 Pixel hoch und ragen ins Feld darüber; unter Pilzen liegt dunkles Dickicht, damit die
  Wand als Wand lesbar bleibt; die Symbionten hüpfen in zwei Bildern. Die Grafiken sind erzeugt
  (`.aseprite` über Pincel) und Platzhalter für eine Überarbeitung von Hand.
- 2026-12-01 (spec-build): Roter Lauf der neuen Tests war ein Übersetzungsfehler (Konstanten und
  Felder fehlten noch), kein fehlgeschlagener Assert.
- 2026-12-01 (Fenster-Prüfung): Die Karte füllt jetzt das ganze Bild, darum liegen wie im Meer
  dunkle Streifen hinter HUD und Steuerungshinweis. Der Köder-Ring war auf dem gemusterten Boden
  kaum zu sehen und ist deckender geworden.
- 2026-12-01 (spec-build): Gebundene Symbionten schweben jetzt links hinter Amigos Schulter statt an
  seinen Füßen, damit die 64-Pixel-Figur sie nicht verdeckt.
