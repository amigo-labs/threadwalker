---
status: todo
created: 2026-12-01
size: M
design: [threadwalker-spec.md Welt 8, scope-vertical-slice-plan.md §2 §4 §6]
worlds: [frequenz]
---

# Welt 8: Frequenz (Rhythmus-Shmup)

## Context

Die Sporenwolke (Welt 7) gibt das Sporenecho, das die Frequenz auf dem Loom entsperrt. Die Frequenz
ist noch der „Coming soon“-Platzhalter. Sie gibt den Rhythmus-Splitter, der den Knochenhain
entsperrt (`worlds.ron`).

Laut GDD fliegt Amigo als Lichtpunkt durch eine Klang-Landschaft. Feinde sind Dissonanz. Schüsse im
Rhythmus des Beats machen doppelten Schaden, Schüsse daneben schwächen Amigo, und der Beat ändert
sich mit jeder Phase. Am Ende wartet der Boss „Static“. Nach dem Scope-Plan §2 (breadth-first)
bekommt die Welt genau diese **eine** Mechanik: schießen auf den Beat. Sie teilt die Takt-Logik in
Ticks mit dem Amboss (Scope-Plan §4, Kern „Audio-Sync / Rhythmus“).

Die Nutzerin bzw. der Nutzer hat am 2026-12-01 „weiter mit der Frequenz“ gesagt. Offene Punkte
stehen als begründete Annahmen unten.

Begriffe:

- **Tick**: ein Simulationsschritt, 60 pro Sekunde. Alle Zeiten zählen in Ticks.
- **Phase**: einer von drei Abschnitten mit eigenem Tempo. Phase 1: 36 Ticks pro Beat (100 BPM),
  Phase 2: 30 (120 BPM), Phase 3: 24 (150 BPM).
- **Phasen-Tick**: Ticks seit Beginn der laufenden Phase. Ein **Beat** fällt auf jeden Phasen-Tick,
  der ein Vielfaches der Beat-Länge ist.
- **Auf dem Beat**: Der Phasen-Tick im Moment des Schusses liegt höchstens 4 Ticks vor oder nach
  einem Beat der laufenden Phase. Es zählt immer das Raster der Phase, die in diesem Tick läuft.
- **Beat verbraucht**: Pro Beat zählt nur der erste Schuss als auf dem Beat. Jeder weitere Schuss im
  selben Beat-Fenster gilt als daneben. So lohnt Dauerfeuer im Fenster nicht.
- **Schuss**: ein Tick, in dem die Leertaste oder K neu gedrückt wird. Beide im selben Tick zählen
  als ein Schuss.
- **Resonanz**: Amigos weltlokale Kraft, 0 bis 100. Sie wird nicht gespeichert und hat nichts mit
  den HP zu tun.
- **Dissonanz**: ein Feind. Er erscheint mit seinem Mittelpunkt am oberen Rand (y = 0) und sinkt
  mit fester Geschwindigkeit senkrecht nach unten.
- **Durchbruch**: Der Mittelpunkt einer Dissonanz erreicht den unteren Rand (y = 270).
- **Treffer**: Ein Schuss ist ein Punkt. Er trifft, wenn er höchstens den Trefferradius vom
  Mittelpunkt des Ziels entfernt ist. Eine Dissonanz berührt Amigo, wenn ihre Mittelpunkte
  höchstens 15 px auseinander liegen (9 + 6).
- **Flugbereich**: Amigos Mittelpunkt bleibt in x von 6 bis 474 und in y von 100 bis 264. Den Boss
  am oberen Rand kann er also nicht berühren.
- **Neustart**: Die laufende Phase beginnt von vorn, weil die Resonanz auf 0 gefallen ist.
- **Spielfeld**: der ganze Bildschirm, 480 × 270 Pixel.

## Scope

### In scope

- Ein Spielfeld, in dem Amigo sich frei bewegt und nach oben schießt.
- Ein sichtbarer Beat (kein Ton), dessen Tempo sich je Phase ändert.
- Zwei Phasen mit Dissonanz-Wellen nach festem Plan, eine dritte mit dem Boss „Static“.
- Resonanz mit Anzeige. Sie steigt durch Schüsse auf dem Beat und fällt durch Schüsse daneben,
  Treffer und Durchbrüche.
- Neustart der Phase bei Resonanz 0, ohne Game Over.
- Sterne nach Neustarts. Den Rhythmus-Splitter gibt es nur beim Erstabschluss.
- Bessi ist dabei. Alle Texte stehen in `de.ron` und `en.ron`.

### Out of scope

- Ton und ein Soundtrack, der auf Eingaben reagiert (GDD) — because Audio-Assets und Spatial Audio
  (`TODO(M3)`) sind in keiner Welt verdrahtet. Der Beat ist wie im Amboss rein visuell.
- Gravitit als Voraussetzung zum Schweben (GDD) — because die Daten sehen das Sporenecho als Schloss
  vor. Eine zweite Abhängigkeit änderte Daten über diese Welt hinaus.
- Resonanz-Kristall und Klangessenz (GDD) — because die Daten nennen den Rhythmus-Splitter als
  Belohnung, und die anderen Items hätten noch keinen Abnehmer.
- Die Audiobotschaft und das Schlaflied aus dem Drehbuch — because die narrative Schicht gehört zu
  M4.
- Feinde, die zurückschießen, Power-ups, Punkte — because nach breadth-first reicht die eine
  Mechanik. Nur der Boss wirft Dissonanzen ab.
- Zufall — because ein fester Wellenplan ist deterministisch testbar und fair wiederholbar.
- Rewind — because der Neustart der Phase übernimmt das Zurücksetzen.

## Acceptance criteria

- [ ] AC-01 (event): Wenn der Spieler die Frequenz vom Loom aus betritt, dann startet das Spiel die
  echte Welt statt des „Coming soon“-Platzhalters: Phase 1, Phasen-Tick 0, Resonanz 100, kein
  Neustart gezählt, keine Dissonanz und kein Schuss im Feld, Amigo bei (240, 230).
- [ ] AC-02 (always): Das Spiel hält Amigos Mittelpunkt im Flugbereich, egal wie lange der Spieler in
  eine Richtung steuert.
- [ ] AC-03 (event): Wenn der Spieler auf dem Beat schießt und dieser Beat noch nicht verbraucht ist,
  dann entsteht ein starker Schuss mit 2 Schaden, die Resonanz steigt um 5 (höchstens bis 100) und
  der Beat ist verbraucht.
- [ ] AC-04 (event): Wenn der Spieler neben dem Beat schießt oder der Beat schon verbraucht ist, dann
  entsteht ein schwacher Schuss mit 1 Schaden und die Resonanz fällt um 5.
- [ ] AC-05 (always): Jeder Schuss fliegt von Amigos Position senkrecht nach oben. Trifft er eine
  Dissonanz oder den Boss, verliert das Ziel Leben in Höhe des Schadens und der Schuss
  verschwindet. Ein Ziel mit 0 Leben verschwindet. Ein Schuss, der das Spielfeld oben verlässt,
  verschwindet.
- [ ] AC-06 (always): Das Spiel lässt die Dissonanzen einer Phase nach einem festen Plan erscheinen:
  dieselbe Phase bringt bei jedem Durchlauf dieselben Dissonanzen zur selben Zeit an derselben
  Stelle.
- [ ] AC-07 (event): Wenn eine Dissonanz Amigo berührt oder durchbricht, dann fällt die Resonanz um
  25 und die Dissonanz verschwindet.
- [ ] AC-08 (event): Wenn die Resonanz auf 0 fällt, dann beginnt die laufende Phase neu: Phasen-Tick
  0, Resonanz 100, keine Dissonanzen und Schüsse im Feld, der Boss wieder mit vollem Leben bei
  x = 240 mit Richtung rechts, und der Neustart-Zähler steigt um genau 1. Amigo bleibt, wo er ist.
  Frühere Phasen bleiben geschafft. Die Welt bricht nicht ab. Eine Meldung erscheint 2 Sekunden
  lang, das Spiel läuft dabei weiter.
- [ ] AC-09 (event): Wenn in Phase 1 oder 2 alle Dissonanzen des Plans abgeschossen sind und keine
  mehr im Feld ist, dann beginnt die nächste Phase mit ihrem eigenen Tempo bei Phasen-Tick 0. Die
  Resonanz bleibt, wie sie ist. Schüsse der alten Phase verschwinden.
- [ ] AC-19 (event): Wenn eine Dissonanz des Plans durchbricht oder Amigo berührt, dann gilt sie nicht
  als erledigt: Sie erscheint am Ende des Plans erneut an derselben Stelle. Ohne Treffer kommt man
  also durch keine Phase.
- [ ] AC-10 (state): Solange Phase 3 läuft, ist der Boss „Static“ im Feld. Er pendelt waagerecht am
  oberen Rand. Ab Beat 4 der Phase wirft er alle 2 Beats eine Dissonanz an seiner Position ab.
- [ ] AC-11 (event): Wenn der Boss 0 Leben hat, dann schließt das Spiel die Welt im selben Tick ab,
  auch wenn in diesem Tick die Resonanz auf 0 fiele. Sterne nach
  Neustarts: 0 = 3, 1–2 = 2, mehr als 2 = 1. Die Schwellen sind dieselben wie in den anderen
  Welten. Neustarts messen, wie oft der Spieler den Takt verloren hat.
- [ ] AC-12 (event): Wenn die Frequenz abgeschlossen wird und sie vorher noch nicht als abgeschlossen
  galt, dann gilt danach:
  - Ein Rhythmus-Splitter liegt im Inventar.
  - Das Flag `frequenz_complete` ist gesetzt.
  - Der Knochenhain ist auf dem Loom nicht mehr gesperrt.

  Ein Abschluss einer bereits abgeschlossenen Welt legt keinen Rhythmus-Splitter dazu.
- [ ] AC-13 (event): Wenn ein Spieler waagerecht unter das jeweils tiefste Ziel fliegt (ohne Dissonanz
  im Feld: unter den Boss) und nur genau auf dem Beat schießt, sobald er höchstens 4 px daneben
  steht, dann schließt das Spiel die Welt ohne Neustart mit 3 Sternen ab. Ein geskripteter
  Durchlauf über die Welt-Eingaben prüft so, dass alle drei Phasen lösbar sind.
- [ ] AC-14 (event): Wenn ein Spieler 3600 Ticks lang nie schießt und sich nie bewegt, dann schließt
  das Spiel in dieser Zeit nicht ab, bleibt in Phase 1 und zählt mindestens 3 Neustarts.
- [ ] AC-15 (event): Wenn der Spieler Escape drückt und weder Journal noch Inventar offen ist, dann
  kehrt das Spiel ohne Abschluss, Belohnung oder Flag zum Loom zurück.
- [ ] AC-16 (always): Das Spiel zeichnet Bessi in der Frequenz. Alle Texte der Welt (Phasenname,
  Resonanz, Neustart-Zähler, Meldung beim Neustart, Steuerungshinweis) kommen aus Locale-Keys, die
  es in Deutsch und Englisch gibt. Keys, die nicht als Literal im Code stehen, prüft ein eigener
  Test.
- [ ] AC-17 (event): Wenn das Spiel headless in die Frequenz geht und mindestens 900 Ticks lang Update
  und Draw läuft, mit Bewegung und Schüssen, dann tritt keine Panic auf. Escape führt zurück zum
  Loom.
- [ ] AC-20 (always): Sind die Sprites der Frequenz geladen, zeichnet das Spiel damit den
  Hintergrund über das ganze Bild (640×360), Amigo als Lichtpunkt, die Dissonanzen, den Boss
  „Static“ und die Schüsse (stark und schwach verschieden). Jedes Sprite sitzt mittig auf der
  Position, mit der die Spiellogik rechnet. Fehlt ein Sprite, zeichnet das Spiel an derselben
  Stelle farbige Rechtecke wie bisher, statt nichts zu zeichnen.
- [ ] AC-21 (state): Solange eine Dissonanz im Feld ist, wechselt sie alle 6 Ticks zwischen zwei
  Bildern; der Boss wechselt alle 5 Ticks durch drei Bilder. Das Bild hängt nur vom Phasen-Tick ab.
- [ ] AC-22 (always): Für jeden Sprite-Namen, den die Frequenz verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`.
- [ ] AC-23 (state, manual: braucht ein Fenster): Solange die Frequenz in einem Fenster läuft, sind
  Klangraum, Lichtpunkt, Dissonanzen, Boss und Schüsse als Pixel-Art zu sehen (keine Rechtecke),
  Beat-Ring, Beat-Leiste und Texte bleiben lesbar.
- [ ] AC-18 (state, manual: Spielgefühl): Solange jemand, der die Spec nicht kennt, die Frequenz
  spielt, erkennt er ohne Ton und ohne Erklärung außer dem Steuerungshinweis den Beat und merkt, dass Schüsse auf dem Beat
  stärker sind. Er schafft Phase 1 in höchstens drei Anläufen.

## Technical notes

- Werte (Startwerte für den Playtest, als Konstanten im Code):
  - Amigo: 140 px/s, Radius 6 px. Schuss: 480 px/s nach oben (8 px pro Tick).
  - Dissonanz: Trefferradius 9 px.
    - Phase 1: 2 Leben, 30 px/s, 8 Stück bei x = 120, 360, 240, 80, 400, 200, 280, 160.
      Die erste erscheint auf Beat 4, danach alle 2 Beats eine.
    - Phase 2: 4 Leben, 36 px/s, 8 Stück bei x = 240, 100, 380, 160, 320, 60, 420, 240.
      Die erste erscheint auf Beat 4, danach alle 4 Beats eine.
    - Eine entkommene Dissonanz hängt sich hinten an den Plan und erscheint im nächsten freien
      Raster-Platz, frühestens im folgenden Tick.
  - Boss: 24 Leben, pendelt mit 30 px/s zwischen x = 80 und x = 400 auf y = 40, Trefferradius
    18 px. Seine Dissonanzen: 2 Leben, 60 px/s. Bei 480 px/s Schussgeschwindigkeit wandert der Boss
    während des Schussflugs von unten höchstens 12 px, ein gerader Schuss von unten trifft also.
- Beat 0 ist Phasen-Tick 0. Jede Phase beginnt mit 4 Beats (Beat 0 bis 3) ohne Dissonanzen, damit der
  Spieler den neuen Takt sieht.
- Eine Runde dauert bei fehlerfreiem Spiel rund 1 bis 2 Minuten.
- „Vorher noch nicht abgeschlossen“ heißt: `frequenz` fehlt in `worlds_completed`.
- Reihenfolge in einem Tick: Escape → Bewegung → Schuss → Schüsse bewegen und Treffer (Boss bei 0
  Leben: Abschluss, der Tick endet hier) → Dissonanzen und Boss → Resonanz 0 prüfen (höchstens ein
  Neustart) → Phasenwechsel.
- Q ist global das Rewind und bleibt frei. Die Welt liefert keinen Snapshot, Q wirkt also nicht.

## Edge cases

| Scenario | Expected behavior |
| -------- | ----------------- |
| Schuss genau 4 Ticks neben einem Beat | Auf dem Beat (AC-03) |
| Schuss 5 Ticks neben einem Beat | Daneben (AC-04) |
| Schuss in den ersten 4 Ticks einer Phase | Auf dem Beat (Beat 0). Ticks davor gehören zur alten Phase und zählen nach deren Raster |
| Zweiter Schuss im selben Beat-Fenster (z. B. Leertaste, dann K) | Daneben: schwacher Schuss, Resonanz −5 (AC-04) |
| Dissonanz wird direkt über Amigo abgeworfen | Sie fällt normal und berührt ihn, wenn er nicht ausweicht oder sie abschießt (AC-07) |
| Zwei Dissonanzen treffen im selben Tick und die Resonanz fällt unter 0 | Genau ein Neustart (AC-08) |
| Resonanz 100 und Schuss auf dem Beat | Resonanz bleibt 100 |
| Schuss daneben bei Resonanz 5 | Resonanz 0, die Phase startet neu |
| Im Takt ins Leere schießen und alle Dissonanzen durchlassen | Die Dissonanzen kommen wieder, die Resonanz sinkt, irgendwann startet die Phase neu (AC-19) |
| Zwei Schüsse erreichen im selben Tick ein Ziel mit 1 Leben | Der erste erledigt es, der zweite fliegt weiter |
| Der Boss stirbt im selben Tick, in dem die Resonanz 0 erreicht | Der Abschluss gewinnt, weil Treffer vor der Resonanz-Prüfung ausgewertet werden |
| Journal oder Inventar mitten im Flug geöffnet | Die Welt bekommt kein Update, alles hält an (bestehendes Overlay-Verhalten) |
| Wiederholung nach Erstabschluss | Kein zweiter Rhythmus-Splitter (AC-12) |

## Assumptions

| Assumption | Reason | Risk |
| ---------- | ------ | ---- |
| Schwächung als weltlokale Resonanz statt HP | Wie Erinnerung im Meer: kein Schaden, der in andere Welten wandert, und ein sanfter Neustart (Scope-Plan §6) | Keine |
| Rein visueller Beat | Audio ist in keiner Welt verdrahtet | Rhythmus ohne Ton ist schwerer; das prüft AC-18 |
| Fenster ±4 Ticks in allen Phasen | Wie „Perfekt“ im Amboss. Bei 24 Ticks pro Beat sind das 9 von 24 Ticks, das ist anspruchsvoll, aber nicht zufällig | Phase 3 kann zu leicht oder zu schwer sein |
| Drei Phasen, die dritte nur mit Boss | „Der Beat ändert sich mit jeder Phase“ und der Boss aus dem GDD in rund 3 Minuten | Wenig Abwechslung bei den Feinden |
| Schüsse haben keine Abklingzeit, aber ein Beat zählt nur einmal | Die Resonanz bestraft Dauerfeuer selbst (−5 je Schuss daneben oder auf verbrauchtem Beat) | Ein Schuss pro Beat ist das Maximum an starkem Schaden, das ist gewollt |
| Amigo bleibt bei Neustart und Phasenwechsel an seinem Ort | Kein Ruck, der den Spieler aus dem Takt bringt | Er kann beim Neustart ungünstig stehen |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_initial_state` (game/src/worlds/frequenz/mod.rs), `frequenz_runs_headless_with_shots_and_escape` (game/tests/smoke.rs) | built |        |
| AC-02 | `ac02_amigo_stays_inside_the_flight_area` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-03 | `ac03_ac04_on_beat_window_and_resonance`, `ac03_a_beat_counts_only_once` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-04 | `ac03_ac04_on_beat_window_and_resonance`, `ac03_a_beat_counts_only_once` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-05 | `ac05_shots_fly_up_hit_and_vanish` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-06 | `ac06_wave_plan_is_fixed` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-07 | `ac07_touch_and_breakthrough_cost_resonance` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-08 | `ac08_resonance_zero_restarts_the_phase_once` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-09 | `ac09_phase_advances_when_wave_is_cleared` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-10 | `ac10_boss_sways_and_drops_every_two_beats_from_beat_four` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-11 | `ac11_boss_death_completes_with_stars_by_restarts` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-12 | `ac12_rhythm_shard_only_on_first_completion` (game/src/worlds/frequenz/mod.rs), `frequenz_completion_sets_flag_and_unlocks_knochenhain` (game/tests/consistency.rs) | built |        |
| AC-13 | `ac13_on_beat_player_under_lowest_target_completes_with_three_stars` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-14 | `ac14_silent_player_never_completes_and_keeps_restarting` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-15 | `frequenz_runs_headless_with_shots_and_escape` (game/tests/smoke.rs) | built |        |
| AC-16 | `ac16_bessi_has_a_position` (game/src/worlds/frequenz/mod.rs), `locale_files_have_identical_key_sets`, `locale_keys_used_in_code_exist` (game/tests/consistency.rs) | built |        |
| AC-17 | `frequenz_runs_headless_with_shots_and_escape` (game/tests/smoke.rs) | built |        |
| AC-18 |      | open   |        |
| AC-19 | `missed_dissonances_come_back_and_block_the_phase` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-20 | `ac20_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-21 | `ac21_frames_follow_the_phase_tick` (game/src/worlds/frequenz/mod.rs) | built |        |
| AC-22 | `frequenz_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-23 | manual: Claude checked Klangraum, Lichtpunkt, Dissonanzen, starke und schwache Schüsse, Beat-Ring, Leiste und Texte in Phase 1 im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahme `docs/art/fenster-1080p/frequenz_sprites.png`. Der Boss wurde im Fenster nicht erreicht, Bewegung nur im Standbild, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-01: Ohne Rückfrage spezifiziert („weiter mit der Frequenz“). Die Entscheidungen stehen als
  Annahmen oben.
- 2026-12-01 (spec-build): Im roten Lauf sofort grün waren `ac01_initial_state` (Konstruktor) und
  `ac02_…` (die Bewegung stand schon im Rumpf). `frequenz_completion_sets_flag_and_unlocks_knochenhain`
  war sofort grün, weil Flag und Loom-Entsperrung bestehendes Verhalten sind.
- 2026-12-01 (spec-build): Der Smoke-Test lief erst grün, nachdem die Welt registriert war. Den roten
  Lauf habe ich nachgeholt, indem ich die Registrierung kurz entfernt habe.
- 2026-12-01 (spec-build, korrigiert nach Review): Alle Locale-Keys der Welt stehen als Literal im
  Code. Der Scanner in `tests/consistency.rs` übersah aber Aufrufe, die rustfmt auf zwei Zeilen
  umbricht (`frequenz_phase`, `frequenz_restarts`). Der Scanner ist jetzt repariert und findet sie.
- 2026-12-01 (spec-build): Der Beat ist dreifach sichtbar: ein Ring, der sich bis zum Beat auf Amigo
  zusammenzieht und im Fenster hell wird, eine Leiste unten mit zwei Marken, die zur Mitte laufen,
  und die Wellen-Landschaft, die im Takt pulsiert. Starke Schüsse sind breit und hell, schwache
  dünn und fahl.
- 2026-12-01 (Review): AC-04 geändert: Ein Schuss daneben kostet 5 statt 10 Resonanz. Eine
  Simulation mit ±6 Ticks (±100 ms) Timing-Fehler brauchte mit −10 im Mittel 3 Neustarts und lag
  bei ±8 Ticks praktisch unlösbar. Mit −5 hält die Resonanz, wer jeden zweiten Schuss trifft. Ob das
  ohne Ton passt, entscheidet AC-18.
- 2026-12-01 (Review): AC-09 geändert und AC-19 ergänzt. Vorher zählte eine durchgebrochene
  Dissonanz als erledigt. Wer in Phase 2 im Takt ins Leere schoss, kam ohne einen Treffer in Phase
  3. Jetzt kommt eine entkommene Dissonanz wieder.
- 2026-12-01 (Review): Phase 2 bringt alle 4 statt alle 3 Beats eine Dissonanz. Mit 3 Beats schaffte
  selbst der fehlerfreie Referenzspieler die Welle nur mit drei Treffern Schaden. Der Test zu AC-13
  verlangt jetzt, dass die Resonanz nie unter 100 fällt.
- 2026-12-01 (Review): Schüsse verschwinden beim Phasenwechsel (wie beim Neustart). Ein Ziel mit
  0 Leben schluckt im selben Tick keinen zweiten Schuss. Bessi bleibt auch in den Ecken im Bild.
- 2026-12-01 (Review, bewusst offen): Wer 12 bis 14 px neben der Boss-Mitte steht, trifft den Boss an
  seinen abgeworfenen Dissonanzen vorbei. Das ist ein legitimer Kniff und bleibt so. Kein Test prüft
  die Tastenbelegung selbst (K, Leertaste), siehe Sporenwolke.
- 2026-12-01 (Revision, ADR-002 Schritt 3): Die Frequenz bekommt geladene Sprites (AC-20 bis
  AC-23). Annahmen ohne Rückfrage („Mach weiter“): Das Spielfeld bleibt 480×270 und mittig, alle
  Positionen, Trefferkreise und Geschwindigkeiten bleiben unverändert, damit der Wellenplan und der
  Lösbarkeitstest gelten. Amigo bleibt ein Lichtpunkt (24 Pixel) und wird nicht die 64-Pixel-Figur
  aus ADR-002: Laut GDD fliegt er hier als Licht durch den Klang. Wellen-Landschaft, Beat-Ring und
  Beat-Leiste bleiben gezeichnete Rechtecke, weil sie sich mit dem Takt verformen.
- 2026-12-01 (spec-build): Roter Lauf der neuen Tests war ein Übersetzungsfehler (`SPRITES` und die
  Bild-Funktionen fehlten noch). Die Bilder von Dissonanz und Boss wählt der Phasen-Tick direkt,
  ohne Animations-Player; die Tags `zittern` und `rauschen` in den Dateien sind für Pincel.
- 2026-12-01 (Fenster-Prüfung): Der Lichthof hinter Amigo war mit Sprite ein graues Quadrat und
  wird nur noch im Rechteck-Rückfall gezeichnet. Damit zeigt der Lichtpunkt selbst nicht mehr, ob
  der letzte Schuss stark war; das sieht man am Schuss.
