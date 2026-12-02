---
status: todo
created: 2026-11-30
size: M
design: [threadwalker-spec.md Welt 5, scope-vertical-slice-plan.md §2 §4 §5 §6, ../adrs/002-aufloesung-und-sprites.md Schritt 2]
worlds: [meer]
---

# Welt 5: Das Meer das Erinnert (Stealth + Rätsel)

## Context

Der Vertical Slice (M1: Meridian, Kippfels, Rostgarten, Kabinett) ist fertig. Der M2-Playtest
steht noch aus. Die Nutzerin bzw. der Nutzer hat am 2026-11-30 entschieden, trotzdem weiterzubauen:
Welt 5 ist die nächste echte Welt. Das Meer ist schon in `worlds.ron` verdrahtet. Es wird durch den
Schattenschlüssel aus dem Kabinett frei und gibt die Tiefenkoralle, die den Amboss freischaltet.
Bisher fängt der „Coming soon“-Platzhalter die Welt ab, damit endet die Item-Kette nach dem Kabinett.

Nach dem Scope-Plan (§2, breadth-first) bekommt die Welt **eine** prägnante Mechanik und kein
volles Stealth-Genre:

- Amigo schleicht durch eine Kanalstadt, an Wachen vorbei (die „Vergesslichen“).
- Mit dem Arm schaut er ins Wasser (der **Faden-Blick**). Das Wasser zeigt, was früher war, und
  deckt so verborgene Stege auf.
- Jeder Blick kostet Erinnerung.

Die Welt nutzt denselben orthogonalen Bewegungskern wie das Kabinett (Scope-Plan §4).

Begriffe:

- **Feld**: ein Tile der Karte, 32×32 Pixel (ADR-002).
- **Amigos Feld**: das Feld, in dem sein Mittelpunkt liegt.
- **Begehbar** sind Stege (auch die statischen Flöße, die nur anders aussehen), aufgedeckte
  verborgene Stege, Laternen, der Start und das Korallen-Feld.
- **Sperrend** sind Wasser, noch nicht aufgedeckte verborgene Stege und Wände (Häuser).
- **Besuch**: vom Betreten vom Loom aus bis zum Verlassen zum Loom (Escape oder Abschluss).
  Pause, Overlays und Rücksetzer beenden keinen Besuch.
- **Rücksetzer**: Rückkehr an den letzten Checkpoint nach Entdeckung oder bei Erinnerung 0.

## Scope

### In scope

- Eine spielbare Kanalstadt in einem Level mit Start, Laternen-Checkpoints und dem Fundort der
  Tiefenkoralle als Ziel.
- Wachen mit fest vorgegebenen Patrouillen und Sichtkegel.
- Die Erinnerungs-Ressource mit Anzeige.
- Der Faden-Blick, der verborgene Stege aufdeckt.
- Sterne nach Rücksetzern, die Tiefenkoralle beim Erstabschluss.
- Bessi ist sichtbar dabei.
- Alle neuen Texte stehen in `de.ron` und `en.ron`.

### Out of scope

- Weitere Vergangenheits-Hinweise wie Codes oder geheime Türen — because nach breadth-first reicht
  eine Rätsel-Idee.
- Gedächtnis-Essenz als Schutz gegen Erinnerungsverlust (GDD) — because die Daten sehen den
  Schattenschlüssel als Schloss vor und es gibt kein solches Item. Eine zweite Abhängigkeit änderte
  Daten über diese Welt hinaus.
- Kristallglas für Grist (GDD) — because der Amboss ist noch Platzhalter, es gäbe keinen Abnehmer.
- Rewind-Unterstützung im Meer — because Checkpoints übernehmen hier das Zurücksetzen. Rewind folgt
  mit dem Engine-Feature (ADR-001).
- Licht-, Audio- und Post-Processing-Profil des Meeres (`TODO(M3)`-Systeme) — because diese
  Systeme sind in keiner Welt verdrahtet, das ist ein eigener Auftrag.
- Wachen, die verfolgen oder suchen — because breadth-first: geskriptete Patrouillen reichen für
  die eine Mechanik.
- Level aus einer RON-Datei — because alle M1-Welten bauen ihr Level im Code. Ein Level-Format
  wäre eine eigene Formatentscheidung.
- Änderungen am Spielstandformat — because Inventar, Flags und Sterne liegen schon generisch im
  Spielstand. Der Fortschritt innerhalb eines Besuchs wird wie bei allen M1-Welten nicht gespeichert.

## Acceptance criteria

- [ ] AC-01 (event): Wenn der Spieler das Meer vom Loom aus betritt, dann startet das Spiel die echte
  Meer-Welt statt des „Coming soon“-Platzhalters. Amigo steht auf dem Start-Feld, die Erinnerung ist
  voll (100).
- [ ] AC-02 (always): Das Spiel lässt Amigos Kollisionsbox nie in ein sperrendes Feld eintreten.
- [ ] AC-03 (always): Das Spiel bewegt jede Wache mit fester Geschwindigkeit auf einer geschlossenen
  Route aus Wegpunkten. Vom letzten Wegpunkt geht sie geradlinig zum ersten und läuft ohne Halt
  weiter. Ihre Blickrichtung ist ihre aktuelle Laufrichtung.
- [ ] AC-04 (state): Solange Amigo im Sichtkegel einer Wache steht, steigt ihr Alarm. Im Sichtkegel
  heißt: höchstens 5 Felder (160 px) Abstand, höchstens 35° Abweichung von ihrer Blickrichtung und
  kein Wand-Feld auf der Sichtlinie. Wasser und Stege verdecken nicht. Bei Abstand unter einem halben
  Feld zählt Amigo unabhängig vom Winkel als gesehen.
- [ ] AC-05 (event): Wenn Amigo 0,5 s ununterbrochen im Sichtkegel derselben Wache steht, dann gilt
  er als entdeckt. Außerhalb des Kegels sinkt der Alarm mit derselben Rate, sodass kurzes Streifen
  allein nicht entdeckt.
- [ ] AC-06 (event): Wenn ein Rücksetzer passiert, dann steht Amigo auf dem zuletzt berührten
  Laternen-Feld (ohne Laterne: auf dem Start-Feld). Außerdem gilt:
  - Die Erinnerung ist wieder 100, und der Rücksetz-Zähler steigt um genau 1.
  - Alle Wachen stehen wieder am Anfang ihrer Route, mit Alarm 0.
  - Aufgedeckte Stege bleiben aufgedeckt, die HP bleiben unverändert.
- [ ] AC-07 (event): Wenn Amigos Feld ein Laternen-Feld ist, dann wird diese Laterne der letzte
  Checkpoint. Bei mehreren gilt die zuletzt berührte.
- [ ] AC-08 (state): Solange der Spieler die Blick-Taste (Leertaste oder E) hält und eins der vier
  orthogonal angrenzenden Felder von Amigos Feld Wasser oder ein verborgener Steg ist, gilt:
  - Amigo bleibt stehen und verliert 25 Erinnerung pro Sekunde.
  - Jeder verborgene Steg mit höchstens 3 Feldern Mittelpunktabstand zu Amigos Feld wird aufgedeckt
    und bleibt für den Rest des Besuchs begehbar.
- [ ] AC-09 (state): Solange die Blick-Taste nicht gehalten wird oder kein Wasser angrenzt, verliert
  Amigo keine Erinnerung, es wird nichts aufgedeckt und er bewegt sich normal. Erinnerung regeneriert
  sich nur durch einen Rücksetzer.
- [ ] AC-10 (event): Wenn die Erinnerung auf 0 fällt, dann passiert ein Rücksetzer (AC-06). Die Welt
  bricht nicht ab.
- [ ] AC-11 (event): Wenn in einem Tick sowohl Entdeckung als auch Erinnerung 0 eintreten, dann
  zählt das Spiel genau einen Rücksetzer.
- [ ] AC-12 (event): Wenn Amigos Feld das Korallen-Feld ist, dann schließt das Spiel die Welt im
  selben Tick ab, auch wenn in diesem Tick eine Entdeckung fällig wäre. Die Sterne:
  0 Rücksetzer = 3, 1–2 = 2, mehr als 2 = 1.
- [ ] AC-13 (event): Wenn das Meer abgeschlossen wird und es vorher noch nicht als abgeschlossen
  galt, dann gilt danach:
  - Eine Tiefenkoralle liegt im Inventar.
  - Das Flag `meer_complete` ist gesetzt.
  - Der Amboss ist auf dem Loom nicht mehr gesperrt.

  Ein Abschluss einer bereits abgeschlossenen Welt legt keine Tiefenkoralle dazu.
- [ ] AC-14 (always): Für das Level gilt:
  - Das Korallen-Feld ist vom Start-Feld aus über begehbare Felder nicht erreichbar, solange alle
    verborgenen Stege verdeckt sind. Sind alle aufgedeckt, ist es erreichbar.
  - Jeder verborgene Steg grenzt an ein Feld, von dem aus der Faden-Blick ihn aufdecken kann.
  - Start und Laternen liegen außerhalb jedes Sichtkegels einer Wache am Anfang ihrer Route.
  - Es gibt mindestens zwei Laternen.
- [ ] AC-15 (event): Wenn der Spieler Escape drückt und kein Overlay offen ist, dann kehrt das Spiel
  ohne Abschluss, Belohnung oder Flag zum Loom zurück.
- [ ] AC-16 (always): Das Spiel zeichnet Bessi im Meer neben Amigo. Alle Texte der Welt (HUD,
  Erinnerungsanzeige, Steuerungshinweis, Rücksetz-Meldung) gibt es in Deutsch und Englisch, ohne
  fest eingebaute Strings.
- [ ] AC-17 (event): Wenn das Spiel headless ins Meer geht und Update und Draw einige Sekunden lang
  läuft, während Blick- und Bewegungstasten gehalten werden, dann tritt keine Panic auf. Escape führt
  zurück zum Loom.
- [ ] AC-19 (always): Das Spiel zeichnet das Meer mit Feldern von 32×32 Pixeln. Geschwindigkeiten
  und Reichweiten bleiben in Feldern gemessen gleich: Amigo läuft 3,75 Felder pro Sekunde, eine
  Wache 1,875, und alle Kriterien oben, die in Feldern rechnen, gelten unverändert.
- [ ] AC-20 (always): Die Kamera folgt Amigo und zeigt nie etwas außerhalb der Karte: Der Bildrand
  liegt immer innerhalb der Karte (1024×576 Pixel bei 640×360 Bildgröße).
- [ ] AC-21 (always): Sind die Sprites des Meeres geladen, zeichnet das Spiel damit Wasser, Stege,
  aufgedeckte Stege, Dächer, Laternen, die Koralle, die Wachen und Amigo. Fehlt ein Sprite, zeichnet
  es an derselben Stelle ein farbiges Rechteck wie bisher, statt nichts zu zeichnen.
- [ ] AC-22 (state): Solange Amigo läuft, spielt seine Lauf-Animation; steht er oder schaut er ins
  Wasser, die Stand-Animation. Läuft er nach links, ist er gespiegelt. Eine Wache, die nach links
  läuft, ist gespiegelt.
- [ ] AC-23 (always): Figuren stehen mit den Füßen auf ihrem Feld: Der untere Rand des 64 Pixel hohen
  Sprites liegt am unteren Rand der Kollisionsbox, und weiter unten stehende Figuren verdecken
  weiter oben stehende.
- [ ] AC-24 (always): Für jeden Sprite-Namen, den das Meer verwendet, liegt eine `.aseprite`-Datei
  unter `assets/sprites/`. Amigos Datei enthält die Tags `stand` und `lauf`.
- [ ] AC-25 (state, manual: braucht ein Fenster): Solange das Meer in einem Fenster läuft, sind Tiles
  und Figuren als Pixel-Art zu sehen (keine Rechtecke), Amigo läuft animiert, und nichts flackert
  oder reißt an den Feldkanten.
- [ ] AC-18 (state, manual: Spielgefühl): Solange jemand, der die Spec nicht kennt, das Meer spielt,
  kommt er ohne Erklärung in höchstens 10 Minuten zur Tiefenkoralle. Sichtkegel, Erinnerungsanzeige
  und aufgedeckte Stege sind dabei klar erkennbar.

## Technical notes

- Bewegung und Kollision wie in `KabinettWorld`, alle Pixelwerte gegenüber der ersten Fassung
  verdoppelt (Feld 32 statt 16).
- Sprite-Namen: `amigo` (Tags `stand`, `lauf`), `meer/wache`, `meer/tiles` (Kachelblatt:
  Wasser, Stege, Geistersteg, Dach; seit `meer-level-daten.md`), `meer/steg_schatten`,
  `meer/laterne_aus`, `meer/laterne_an`, `meer/koralle`. Die Engine lädt sie aus `assets/sprites/`.
- Der Sichtkegel der Wachen und das HUD bleiben gezeichnete Rechtecke.
- Die Wache ist vorerst Orin aus seinem Figurenblatt, grau-blau eingefärbt (Platzhalter).
- Erinnerung und Alarm sind weltlokal. Sie liegen nicht in `PlayerData` und werden nicht gespeichert.
- „Vorher noch nicht abgeschlossen“ (AC-13) heißt: `meer` fehlt in `worlds_completed`. Das
  Inventar entscheidet es nicht, weil die Koralle später am Amboss verbraucht werden soll.
- Q ist global das Rewind und bleibt frei. Space/E für den Faden-Blick kollidieren mit keinen
  globalen Tasten (J, I, P, Q, F5, F9, F10, Escape).
- Reihenfolge innerhalb eines Ticks: Escape → Blick/Bewegung → Laterne → Koralle → Erinnerung 0 /
  Entdeckung (höchstens ein Rücksetzer).

## Edge cases

| Scenario | Expected behavior |
| -------- | ----------------- |
| Erinnerung 0 und Entdeckung im selben Tick | Genau ein Rücksetzer (AC-11) |
| Blick-Taste gehalten, aber kein Wasser angrenzend | Keine Wirkung, Amigo bewegt sich normal (AC-09) |
| Bewegung und Blick-Taste gleichzeitig am Wasser | Amigo bleibt stehen und schaut. Der Blick hat Vorrang, damit Schauen eine bewusste Entscheidung mit Risiko ist |
| Rücksetzer, bevor eine Laterne berührt wurde | Zurück auf das Start-Feld |
| Amigo berührt eine frühere Laterne nach einer späteren | Die zuletzt berührte gilt (AC-07) |
| Koralle erreicht im Tick einer Entdeckung | Abschluss gewinnt (AC-12) |
| Wiederholung nach Erstabschluss | Bessere Sterne zählen als Bestwert, keine zweite Koralle (AC-13) |
| Wache läuft direkt über Amigo | Gilt als gesehen, unabhängig vom Winkel (AC-04) |
| Blick-Taste ist beim Betreten (Space aus dem Loom) oder über einen Rücksetzer hinweg gedrückt | Kein Blick, bis die Taste einmal losgelassen wurde |
| Escape bei offenem Journal-Overlay | Schließt nur das Overlay (bestehendes Verhalten), die Welt bleibt |

## Assumptions

| Assumption | Reason | Risk |
| ---------- | ------ | ---- |
| Schlossitem bleibt `shadow_key` statt GDD-„Gedächtnis-Essenz“ | Daten und Kabinett-Belohnung sind schon so verdrahtet | GDD und Daten weichen voneinander ab, bis eine Doku-Bereinigung kommt |
| Sternschwellen 0 / 1–2 / >2 wie im Kabinett | Einheitliche Wertung über die Welten | Keine |
| Rücksetzer füllen die Erinnerung auf 100 | Sonst stünde Amigo mit leerer Erinnerung am Checkpoint und das Rätsel wäre unlösbar. Ein Rücksetzer kostet ohnehin Weg und Sterne | Erinnerung ist ein Budget pro Versuch, kein Budget für den ganzen Besuch |
| Mindestens zwei Laternen | Ein Checkpoint vor dem ersten Wachen-Abschnitt und einer vor dem Rätsel halten die Rückwege kurz (Scope-Plan §6: Frustrations-Spikes) | Keine |
| Wasser verdeckt keine Sicht | Offene Kanäle sind freie Sichtachsen. Deckung geben nur Häuser, das macht Schleichwege lesbar | Keine |
| Werte (80 px, 35°, 0,5 s, 25/s, 3 Felder) | Startwerte für den Playtest, als Konstanten leicht anzupassen | Balancing kann nach dem Playtest abweichen |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `meer_runs_headless_with_look_and_escape` (game/tests/smoke.rs) | built |        |
| AC-02 | `ac02_water_and_unrevealed_hidden_block_like_walls` (game/src/worlds/meer/mod.rs) | built |        |
| AC-03 | `ac03_guards_loop_their_route_without_stopping` (game/src/worlds/meer/mod.rs) | built |        |
| AC-04 | `ac04_sight_cone_range_angle_and_walls`, `ac04_water_does_not_block_sight` (game/src/worlds/meer/mod.rs); 160 Pixel: `ac19_fields_are_32_pixels_and_speeds_keep_their_field_values` | built |        |
| AC-05 | `ac05_detection_after_half_a_second_and_decay` (game/src/worlds/meer/mod.rs) | built |        |
| AC-06 | `ac06_reset_goes_to_start_without_lantern` (game/src/worlds/meer/mod.rs) | built |        |
| AC-07 | `ac07_last_touched_lantern_is_the_checkpoint` (game/src/worlds/meer/mod.rs) | built |        |
| AC-08 | `ac08_look_drains_memory_reveals_radius_and_holds_still` (game/src/worlds/meer/mod.rs) | built |        |
| AC-09 | `ac09_no_effect_without_look_or_without_water` (game/src/worlds/meer/mod.rs) | built |        |
| AC-10 | `ac10_memory_zero_resets_without_ending_world` (game/src/worlds/meer/mod.rs) | built |        |
| AC-11 | `ac11_memory_zero_and_detection_in_same_tick_is_one_reset` (game/src/worlds/meer/mod.rs) | built |        |
| AC-12 | `ac12_coral_completes_with_stars_and_wins_over_detection` (game/src/worlds/meer/mod.rs) | built |        |
| AC-13 | `ac13_coral_only_on_first_completion` (game/src/worlds/meer/mod.rs), `meer_completion_sets_flag_and_unlocks_amboss` (game/tests/consistency.rs) | built |        |
| AC-14 | `ac14_level_requires_and_allows_the_look` (game/src/worlds/meer/mod.rs) | built |        |
| AC-15 | `meer_runs_headless_with_look_and_escape` (game/tests/smoke.rs) | built |        |
| AC-16 | `ac16_bessi_is_drawn_next_to_amigo` (game/src/worlds/meer/mod.rs), `meer_runs_headless_with_look_and_escape` (game/tests/smoke.rs), `locale_files_have_identical_key_sets`, `locale_keys_used_in_code_exist` (game/tests/consistency.rs) | built |        |
| AC-17 | `meer_runs_headless_with_look_and_escape` (game/tests/smoke.rs) | built |        |
| AC-18 |      | open   |        |
| AC-19 | `ac19_fields_are_32_pixels_and_speeds_keep_their_field_values` (game/src/worlds/meer/mod.rs); alle Logik-Tests laufen mit den verdoppelten Pixelwerten unverändert | built |        |
| AC-20 | `ac20_camera_never_shows_anything_outside_the_map` (game/src/worlds/meer/mod.rs) | built |        |
| AC-21 | `ac21_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/meer/mod.rs) | built |        |
| AC-22 | `ac22_animation_and_mirroring_follow_the_movement` (game/src/worlds/meer/mod.rs) | built |        |
| AC-23 | `ac23_figures_stand_on_their_field_and_lower_ones_cover_higher_ones` (game/src/worlds/meer/mod.rs) | built |        |
| AC-24 | `meer_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-25 | manual: Claude checked Tiles, Figuren, Lauf-Animation, Laterne und Faden-Blick im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahmen in `docs/art/fenster-1080p/meer_sprites_*.png`. Flackern in Bewegung und ein echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-11-30: M2-Playtest vorerst übersprungen, das Meer wird als nächste Welt gebaut (Wunsch der
  Nutzerin bzw. des Nutzers).
- 2026-11-30: Erinnerung 0 führt zu einem sanften Reset an den Checkpoint und nicht zu einem Game
  Over, weil der Scope-Plan §6 das als Frustrations-Risiko benennt.
- 2026-11-30: Entdeckung setzt an den Checkpoint zurück, ohne HP-Schaden (klassischer Stealth).
- 2026-11-30: Der Blick ins Wasser heißt „Faden-Blick“ und liegt auf Leertaste/E, weil
  „Thread-Sense“ auf Q im Code schon das globale Rewind ist.
- 2026-11-30 (spec-build): AC-09 war im roten Lauf sofort grün, weil die Rumpf-Logik nichts tat
  (Negativ-Eigenschaft). Nach der Implementierung prüft derselbe Test echtes Verhalten
  (Bewegung bei Blick ohne Wasser).
- 2026-11-30 (spec-build): `meer_completion_sets_flag_and_unlocks_amboss` war sofort grün: Flag und
  Loom-Entsperrung leisten der bestehende Spielzustand und `worlds.ron`. Die weltseitige Belohnung
  prüft `ac13_coral_only_on_first_completion` (rot vor der Implementierung).
- 2026-11-30 (spec-build): Die Sichtlinie wird in Viertel-Feld-Schritten abgetastet. Das ist einfach
  und für 16-px-Felder genau genug.
- 2026-11-30 (spec-build): Der Rücksetz-Zähler steht im HUD als „Laterne: Nx“, weil er die
  Sternwertung lesbar macht.
- 2026-11-30 (Review): Der Faden-Blick wirkt erst, wenn die Blick-Taste nach dem Betreten oder einem
  Rücksetzer einmal losgelassen wurde. Ohne das würde eine aus dem Loom gehaltene Leertaste (Space
  betritt die Welt) sofort Erinnerung kosten, und eine gehaltene Taste würde Rücksetzer stapeln.
  Regressionstest: `held_look_key_needs_a_release_after_entry_and_reset`.
- 2026-11-30 (Sichtprüfung): Beim Faden-Blick schimmern verdeckte Stege als Umriss durch. Das zeigt,
  wo es sich lohnt, näher heranzugehen, und hilft AC-18. Aufgedeckt (begehbar) werden sie weiter nur
  im Radius aus AC-08.
- 2026-12-01 (Revision, ADR-002 Schritt 2): Das Meer bekommt 32-Pixel-Felder, eine scrollende
  Kamera und geladene Sprites (AC-19 bis AC-25). AC-04 nennt 160 statt 80 Pixel für fünf Felder
  und geht deshalb zurück auf offen. Die Spielregeln ändern sich nicht. Mit 20 × 11 sichtbaren
  Feldern statt der ganzen Karte sieht man die Wachen später; ob das Schleichen so noch trägt,
  entscheidet AC-18.
- 2026-12-01 (spec-build, ADR-002 Schritt 2): Die Revision hat keine eigene Klärungsrunde bekommen.
  Sie fügt nur Darstellungs-Kriterien hinzu und ändert keine Spielregel.
- 2026-12-01 (spec-build): Die Welt zeichnet weiter relativ zum Bildmittelpunkt (240, 135) und setzt
  die Engine-Kamera nicht selbst. So bleiben HUD und Rand-Konstanten für alle Welten gleich.
- 2026-12-01 (spec-build): Der äußere Ring der Karte wird als Wasser gezeichnet, nicht als Dach. Er
  bleibt unbegehbar, weil davor ohnehin Wasser liegt.
- 2026-12-01 (spec-build): Amigo wird animiert gezeichnet; ist die Animation nicht geladen, das erste
  Bild; ist auch der Sprite nicht geladen, ein Rechteck. Headless-Tests registrieren die Sprites
  mit Platzhalter-Texturen und prüfen so Position, Spiegelung und Reihenfolge.
- 2026-12-01 (Fenster-Prüfung): Über der bildfüllenden Karte war die HUD-Schrift schlecht lesbar.
  Oben und unten liegt jetzt ein dunkler, halbtransparenter Streifen.
- 2026-12-01 (Fenster-Prüfung): Geladene Sprites erscheinen in ihren echten Farben. Farben aus
  `Color::new` erscheinen heller (linear nach sRGB). Der Wasser-Schimmer und der Arm sind deshalb
  dunkler gesetzt, als sie wirken sollen.
- 2026-12-01: Die Wachen schlurfen mit einer Lauf-Animation aus Orins zwei Posen (Stand und
  Schritt). Sie bleiben ein Platzhalter: Eine Kapuzen-Variante von Hand wirkte aufgesetzt, eine
  eigene Figur für die Vergesslichen muss gezeichnet werden. Amigos Lauf läuft auch beim Gehen nach
  oben und unten in Seitenansicht.
