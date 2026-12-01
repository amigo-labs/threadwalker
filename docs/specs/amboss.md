---
status: todo
created: 2026-11-30
size: M
design: [threadwalker-spec.md Welt 6, threadwalker-spec.md Grist, scope-vertical-slice-plan.md §2 §4 §6, ../adrs/002-aufloesung-und-sprites.md Schritt 3]
worlds: [amboss]
---

# Welt 6: Ambosswelt – Grists Schmiede (Rhythmus-Schmieden)

## Context

Das Meer (Welt 5) gibt die Tiefenkoralle, die den Amboss auf dem Loom entsperrt. Der Amboss selbst
ist noch der „Coming soon“-Platzhalter, damit endet die Item-Kette nach dem Meer. Der Amboss gibt
die Eisenblüte, die die Sporenwolke entsperrt (`worlds.ron`).

Laut GDD sprechen die Schmiede in Hammerschlägen („Rhythmus = Sprache“), und Crafting ist ein
kleines Rhythmus-Minigame: Wer besser im Rhythmus ist, schmiedet besser. Nach dem Scope-Plan §2
(breadth-first) bekommt die Welt **eine** Mechanik: das **Ruf-und-Antwort-Schmieden**.

- Grist schlägt einen Takt lang ein Muster vor (der **Ruf**).
- Amigo schlägt es im nächsten Takt mit dem Kupferarm nach (die **Antwort**).
- Drei Muster mit steigender Schwierigkeit ergeben die Eisenblüte.

Die Nutzerin bzw. der Nutzer hat am 2026-11-30 gesagt, ich solle „so weit machen, wie ich kann“, und
bis zum nächsten Morgen keine Rückfragen gewollt. Deshalb sind alle offenen Punkte als begründete
Annahmen festgehalten. Sie stehen unten und können in einer Revision geändert werden.

Begriffe:

- **Tick**: ein Simulationsschritt, 60 pro Sekunde.
- **Schritt**: ein Achtel im Takt, 18 Ticks bei 100 BPM.
- **Takt**: 8 Schritte, also 144 Ticks.
- **Muster**: die Schritt-Positionen der Schläge in einem Takt.
- **Antwort-Zeitpunkt**: der Tick, an dem ein Schlag der Antwort erwartet wird, also Ruf-Zeitpunkt
  plus ein Takt.
- **Schlag**: ein Tick, in dem die Leertaste oder K neu gedrückt wird. Beide Tasten im selben
  Tick zählen als ein Schlag. Tastendrücke in der Einführung sind keine Schläge.
- **Antwort-Takt**: der Takt direkt nach dem Ruf. Ruf-Takt und Antwort-Takt folgen ohne Pause
  aufeinander.
- **Antwort-Fenster**: von 8 Ticks vor Beginn des Antwort-Takts bis 8 Ticks vor seinem Ende, also
  144 Ticks. Nur Schläge in diesem Fenster zählen. Das Fenster beginnt mit den letzten 8 Ticks des
  Rufs. So zählt ein knapp früher Schlag auf Schritt 0 und ein knapp später auf Schritt 7 (Tick 126
  + 8 = 134 liegt noch im Fenster).
- **Ende der Antwort**: der letzte Tick des Antwort-Fensters.
- **Ergebnis-Takt**: ein Takt Pause nach jeder Antwort, in dem Grist zeigt, ob das Muster saß.

## Scope

### In scope

- Eine Schmiede-Szene mit Amigo am Amboss, Grist gegenüber und Bessi dabei.
- Eine kurze Einführung durch Grist (drei Textzeilen, mit der Schlag-Taste weiterschalten). Drei
  Zeilen reichen für Begrüßung, Regel und Start, ohne den Rhythmus lange aufzuhalten.
- Ein sichtbares Metronom auf festem Takt (100 BPM).
- Drei Muster: Rohling, Klinge, Eisenblüte. Je ein Werkstück-Schritt, und mit einigen Minuten
  Spielzeit passt das zu breadth-first.
- Bewertung jedes Schlags der Antwort (Perfekt, Gut, Daneben) mit sichtbarer Rückmeldung.
- Wiederholung eines misslungenen Musters.
- Sterne nach Wiederholungen. Die Eisenblüte gibt es nur beim Erstabschluss.
- Alle Texte stehen in `de.ron` und `en.ron`.

### Out of scope

- Farming (Erz abbauen, Gewächshäuser) — because nach breadth-first reicht eine Mechanik.
- Grists Rezept-Crafting über alle Welten (`Forge`, Rezeptdaten) — because das ist ein
  weltübergreifendes System mit Datenformat-Entscheidung und braucht eine eigene Spec.
- Ambosstahl und veredelte Items (GDD) — because sie haben noch keinen Abnehmer (spätere Welten
  sind Platzhalter).
- Hammer-Sounds und Musik — because Audio-Assets und Spatial Audio (`TODO(M3)`) sind in keiner Welt
  verdrahtet. Das Metronom ist rein visuell.
- Orins Tagebuch im Amboss (`orin_journal_3`) — because das Journal-Pacing gehört zu M4.
- Einstellbare Timing-Fenster (Barrierefreiheit) — because `systems/difficulty.rs` ist noch nicht
  verdrahtet. Ohne Game Over gibt es ohnehin keinen Frust-Abbruch.
- Rewind im Amboss — because Wiederholen ist hier eingebaut. Die Welt liefert keinen Snapshot, und
  der Rewind-Puffer wird beim Betreten geleert. Q hat im Amboss also keine Wirkung (bestehendes
  Verhalten wie im Meer).
- Ein neuer Arm-Zustand — because der „Kupferhammer“ ist nur die Darstellung: Amigo schlägt mit dem
  Kupferarm. `ArmState` und der Spielstand bleiben unverändert.
- Muster als RON-Daten — because alle bisherigen Welten definieren ihr Level im Code. Ein
  Datenformat wäre eine eigene Entscheidung.

## Acceptance criteria

- [ ] AC-01 (event): Wenn der Spieler den Amboss vom Loom aus betritt, dann startet das Spiel die
  echte Ambosswelt statt des „Coming soon“-Platzhalters und zeigt Grists Einführung.
- [ ] AC-02 (event): Wenn der Spieler in der Einführung die Leertaste oder K drückt, dann zeigt das
  Spiel die nächste Zeile. Nach der dritten Zeile beginnt das Schmieden mit einem Einzähl-Takt. In
  ihm schlägt Grist nicht, und Schläge des Spielers haben keine Wirkung. Danach folgt der Ruf des
  ersten Musters.
- [ ] AC-03 (always): Das Spiel taktet das Schmieden ab Beginn des Einzähl-Takts mit genau 18 Ticks pro
  Schritt und 8 Schritten pro Takt. Die Takte folgen so aufeinander: Einzähl-Takt, dann je Versuch
  Ruf-Takt, Antwort-Takt und Ergebnis-Takt, ohne Lücken.
- [ ] AC-04 (state): Solange der Ruf-Takt läuft, schlägt Grist sichtbar auf jedem Schritt seines
  Musters. Außerhalb eines Antwort-Fensters (Einzähl-Takt, Ruf bis 8 Ticks vor seinem Ende,
  Ergebnis-Takt) haben Schläge des Spielers keine Wirkung.
- [ ] AC-05 (event): Wenn der Spieler im Antwort-Fenster schlägt, dann bewertet das Spiel den Schlag
  gegen den nächstgelegenen Antwort-Zeitpunkt, der noch nicht mit Perfekt oder Gut getroffen wurde.
  Ein Daneben verbraucht keinen Zeitpunkt.
  - höchstens 4 Ticks Abstand: Perfekt
  - höchstens 8 Ticks Abstand: Gut
  - mehr als 8 Ticks Abstand, oder kein offener Antwort-Zeitpunkt mehr: Daneben

  Jedes Urteil wird 0,5 s lang über Amigo angezeigt.
- [ ] AC-06 (always): Das Spiel zählt einen Schlag genau dann für die Antwort, wenn er im
  Antwort-Fenster liegt. Ein Schlag 8 Ticks vor Schritt 0 des Antwort-Takts ist Gut, einer 9 Ticks
  davor hat keine Wirkung.
- [ ] AC-07 (event): Wenn die Antwort endet und jeder Antwort-Zeitpunkt mit Perfekt oder Gut
  getroffen wurde und kein Daneben fiel, dann gilt das Muster als geschmiedet. Nach dem Ergebnis-Takt
  ruft Grist das nächste Muster.
- [ ] AC-08 (event): Wenn die Antwort endet und ein Antwort-Zeitpunkt nicht getroffen wurde oder ein
  Daneben fiel, dann ruft Grist nach dem Ergebnis-Takt dasselbe Muster erneut. Der
  Wiederholungs-Zähler steigt um 1. Die Welt bricht nicht ab.
- [ ] AC-09 (event): Wenn das dritte Muster geschmiedet ist, dann schließt das Spiel die Welt ab.
  Sterne: 0 Wiederholungen = 3, 1–2 = 2, mehr als 2 = 1. Die Schwellen sind dieselben wie im
  Kabinett und im Meer, damit die Sternwertung über die Welten gleich bleibt.
- [ ] AC-10 (event): Wenn der Amboss abgeschlossen wird und er vorher noch nicht als abgeschlossen
  galt, dann gilt danach:
  - Eine Eisenblüte liegt im Inventar.
  - Das Flag `amboss_complete` ist gesetzt.
  - Die Sporenwolke ist auf dem Loom nicht mehr gesperrt.

  Ein Abschluss einer bereits abgeschlossenen Welt legt keine Eisenblüte dazu.
- [ ] AC-11 (always): Die drei Muster werden schwerer: Jedes hat mehr Schläge als das vorige, und
  mindestens eins enthält zwei Schläge auf benachbarten Schritten (Achtel).
- [ ] AC-12 (event): Wenn ein Spieler jeden Antwort-Zeitpunkt genau trifft, dann schließt das Spiel
  die Welt ohne Wiederholung mit 3 Sternen ab. Wenn ein Spieler während der Antworten nie schlägt,
  dann schließt es nie ab und zählt eine Wiederholung pro Antwort-Takt.
- [ ] AC-13 (event): Wenn der Spieler Escape drückt und weder Journal noch Inventar offen ist, dann
  kehrt das Spiel ohne Abschluss, Belohnung oder Flag zum Loom zurück, auch mitten im Schmieden.
  Der Fortschritt dieses Besuchs verfällt, wie in allen Welten.
- [ ] AC-14 (always): Das Spiel zeichnet Bessi im Amboss (die Welt liefert eine Companion-Position).
  Alle Texte der Welt (Einführung, Urteile, Muster-Namen, HUD, Steuerungshinweis) kommen aus
  Locale-Keys, die es in Deutsch und Englisch gibt. Das prüfen die Locale-Konsistenztests.
- [ ] AC-15 (event): Wenn das Spiel headless in den Amboss geht und mindestens 900 Ticks lang Update
  und Draw läuft, mit Schlägen in Einführung, Ruf und Antwort, dann tritt keine Panic auf. Escape
  führt zurück zum Loom.
- [ ] AC-17 (always): Sind die Sprites der Schmiede geladen, zeichnet das Spiel damit den
  Hintergrund über das ganze Bild, die Schlote, den Amboss mit dem Werkstück, Grist und Amigo.
  Fehlt ein Sprite, zeichnet es an derselben Stelle die bisherigen Rechtecke statt nichts.
- [ ] AC-18 (always): Amigo und Grist sind 64 Pixel hoch und stehen mit den Füßen auf der Bodenlinie.
  Grist steht Amigo gegenüber (gespiegelt), der Amboss steht zwischen ihnen.
- [ ] AC-19 (state): Solange ein Hammerschlag gezeigt wird, sinkt die schlagende Figur sichtbar um
  2 Pixel (Grist beim Ruf, Amigo bei der Antwort). Das Werkstück zeigt eine von drei Glut-Stufen,
  passend zum aktuellen Muster.
- [ ] AC-20 (always): Für jeden Sprite-Namen, den der Amboss verwendet, liegt eine `.aseprite`-Datei
  unter `assets/sprites/`.
- [ ] AC-21 (state, manual: braucht ein Fenster): Solange der Amboss in einem Fenster läuft, ist die
  Schmiede als Pixel-Art zu sehen (keine Rechtecke), und Metronom, Texte und Figuren überdecken
  sich nicht störend.
- [ ] AC-16 (state, manual: Spielgefühl): Solange jemand, der die Spec nicht kennt, im Amboss
  schmiedet, versteht er ohne Erklärung, wann Grist ruft und wann er antworten soll. Er schmiedet
  das erste Muster in höchstens drei Versuchen. Das Metronom macht den Takt sichtbar.

## Technical notes

- Alle Zeiten werden in Ticks gezählt und nicht in Sekunden. Die Bewertung ist damit
  deterministisch und ohne Fenster testbar.
- „Vorher noch nicht abgeschlossen“ heißt: `amboss` fehlt in `worlds_completed`.
- Die Leertaste schaltet auch die Einführung weiter. K ist die zweite Schlag-Taste, weil J das
  Journal öffnet.

## Edge cases

| Scenario | Expected behavior |
| -------- | ----------------- |
| Zwei Schläge auf denselben Antwort-Zeitpunkt | Der erste zählt, der zweite ist Daneben (kein offener Zeitpunkt in Reichweite), das Muster wird wiederholt |
| Schlag genau zwischen zwei Antwort-Zeitpunkten (9 Ticks zu beiden) | Daneben, weil beide mehr als 8 Ticks entfernt sind |
| Schlag während Einzähl-Takt, Ruf oder Ergebnis-Takt (außerhalb des Fensters) | Keine Wirkung (AC-04) |
| Journal oder Inventar mitten im Schmieden geöffnet | Die Welt bekommt kein Update, der Takt hält an und läuft nach dem Schließen an derselben Stelle weiter (bestehendes Overlay-Verhalten) |
| Q gehalten | Keine Wirkung, kein Rewind-Puffer (siehe Out of scope) |
| Schlag 8 Ticks vor Schritt 0 der Antwort | Gut (AC-06) |
| Escape während der Einführung | Zurück zum Loom ohne Belohnung |
| Wiederholung nach Erstabschluss | Keine zweite Eisenblüte (AC-10). Der Sterne-Bestwert ist bestehendes Verhalten des Spielstands |

## Assumptions

| Assumption | Reason | Risk |
| ---------- | ------ | ---- |
| 100 BPM, Achtel-Raster, Fenster 4 / 8 Ticks | Gut lesbar für Einsteiger. 8 Ticks (≈133 ms) liegt unter dem halben Schrittabstand, so überlappen die Fenster nie | Kann sich zu leicht oder zu schwer anfühlen (AC-16) |
| Sterne nach Wiederholungen statt nach Perfekt-Quote | Einheitliche Wertung mit Kabinett und Meer | „Besserer Rhythmus = bessere Qualität“ aus dem GDD wirkt nur über Wiederholungen |
| Rein visuelles Metronom | Audio ist in keiner Welt verdrahtet | Rhythmus ohne Ton ist schwerer; das prüft AC-16 |
| Kein Fehlschlag-Zustand außer Wiederholen | Scope-Plan §6 (Frustrations-Spikes) | Keine |
| Darstellung „Kupferhammer“: Amigo schlägt mit dem Arm | Der Arm ist das durchgehende Element jeder Welt (Scope-Plan §3). Grist ist Schmied und nennt ihn „gute Arbeit“ | Keine, weil nur Darstellung |
| Ergebnis-Takt nach jeder Antwort, auch bei Erfolg | Ein gleichmäßiger Ablauf ist leichter zu lesen als ein wechselnder, und die Rückmeldung braucht Zeit | Pro Muster wird es etwas länger |
| Einzähl-Takt vor dem ersten Ruf | Der Spieler sieht den Takt, bevor es zählt | Keine |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `amboss_runs_headless_with_strikes_and_escape` (game/tests/smoke.rs) | built |        |
| AC-02 | `ac02_intro_advances_per_strike_then_counts_in` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-03 | `ac03_bar_sequence_without_gaps` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-04 | `ac04_grist_strikes_on_pattern_steps_and_player_is_ignored_outside_window` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-05 | `ac05_judgement_by_distance`, `ac05_miss_does_not_consume_and_double_strike_is_miss` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-06 | `ac06_window_starts_eight_ticks_before_answer` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-07 | `ac07_success_moves_to_next_pattern_after_result_bar` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-08 | `ac08_failed_answer_repeats_pattern_and_counts_retry` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-09 | `ac09_ac12_perfect_player_completes_with_three_stars`, `ac09_stars_by_retries` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-10 | `ac10_iron_bloom_only_on_first_completion` (game/src/worlds/amboss/mod.rs), `amboss_completion_sets_flag_and_unlocks_sporenwolke` (game/tests/consistency.rs) | built |        |
| AC-11 | `ac11_patterns_get_harder` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-12 | `ac09_ac12_perfect_player_completes_with_three_stars`, `ac12_silent_player_never_completes_one_retry_per_answer` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-13 | `amboss_runs_headless_with_strikes_and_escape` (game/tests/smoke.rs) | built |        |
| AC-14 | `ac14_bessi_has_a_position`, `ac14_indirect_locale_keys_exist_in_both_languages` (game/src/worlds/amboss/mod.rs), `locale_files_have_identical_key_sets`, `locale_keys_used_in_code_exist` (game/tests/consistency.rs) | built |        |
| AC-15 | `amboss_runs_headless_with_strikes_and_escape` (game/tests/smoke.rs) | built |        |
| AC-16 |      | open   |        |
| AC-17 | `ac17_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-18 | `ac18_figures_are_64_high_stand_on_the_ground_and_face_each_other` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-19 | `ac19_striking_figure_dips_and_workpiece_follows_the_pattern` (game/src/worlds/amboss/mod.rs) | built |        |
| AC-20 | `amboss_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-21 | manual: Claude checked Schmiede, Figuren, Metronom und Texte im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahme `docs/art/fenster-1080p/amboss_sprites.png`. Echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-11-30: Ohne Rückfrage spezifiziert („mach so weit du kannst“). Die Entscheidungen stehen als
  Annahmen oben.
- 2026-11-30 (spec-build): `ac11_patterns_get_harder` war sofort grün, weil er nur die
  Muster-Konstanten prüft. Er sichert sie gegen spätere Änderungen ab.
- 2026-11-30 (spec-build): `amboss_completion_sets_flag_and_unlocks_sporenwolke` war sofort grün:
  Flag und Loom-Entsperrung leistet der bestehende Spielzustand. Die weltseitige Belohnung prüft
  `ac10_iron_bloom_only_on_first_completion` (rot vor der Implementierung).
- 2026-11-30 (spec-build): Der Smoke-Test lief erst grün, nachdem die Welt registriert war. Den roten
  Lauf habe ich nachgeholt, indem ich die Registrierung kurz entfernt habe (Assertion „echte
  Ambosswelt … statt Coming-soon-Platzhalter“ schlug fehl).
- 2026-11-30 (spec-build): Die Intro-Texte kommen aus einer Key-Konstante. Der Locale-Scanner findet
  nur Literal-Keys, darum prüft `ac14_indirect_locale_keys_exist_in_both_languages` die indirekten
  Keys.
- 2026-11-30 (spec-build): Das Metronom ist zweifach sichtbar: acht Schritt-Felder mit Zeiger und ein
  Bodenpuls auf jedem Viertel.
- 2026-11-30 (Review): Zwischen Auswertung und nächstem Ruf zeigt die Anzeige den ausgewerteten
  Versuch: im restlichen Antwort-Takt und im Ergebnis-Takt dasselbe Muster mit seinen Treffern,
  im Ergebnis-Takt grün (getroffen) und rot (verpasst). Vorher erschien 8 Ticks zu früh der nächste
  Versuch. Test: `display_keeps_evaluated_attempt_until_next_call`.
- 2026-12-01 (Revision, ADR-002 Schritt 3): Die Schmiede bekommt geladene Sprites (AC-17 bis AC-21).
  Die Rhythmus-Regeln ändern sich nicht. Die Szene bleibt in ihren Koordinaten: Der Hintergrund ist
  640×360 groß und so gezeichnet, dass Boden, Decke und Amboss an den bisherigen Stellen sitzen.
- 2026-12-01 (Revision): Grist stammt aus seinem Figurenblatt, Pose mit Hammer am Amboss, auf
  64 Pixel reduziert. Das Blatt hat keine Schlag-Pose mit erhobenem Hammer. Den Schlag zeigen
  deshalb ein kurzes Absinken der Figur und Funken. Amigo hat ebenfalls keine Schlag-Pose; sein
  Kupferarm bleibt ein gezeichnetes Rechteck.
- 2026-12-01 (Revision): Hintergrund, Schlote, Amboss und Werkstück sind von mir erzeugt, nicht aus
  einer Vorlage.
- 2026-12-01 (spec-build): `sprite_or` (Sprite oder Rückfall-Rechteck) liegt jetzt in
  `worlds/mod.rs` und wird von Meer und Amboss geteilt.
- 2026-12-01 (spec-build): Mit geladenem Amigo-Sprite ist der ruhende Arm Teil der Figur. Nur der
  Schlag selbst wird als kupferner Balken zum Amboss gezeichnet.
- 2026-12-01 (Fenster-Prüfung): Im Grist-Sprite steckt ein Rest des Ambosses aus dem Figurenblatt.
  Er liegt gespiegelt an Grists Fuß und wirkt wie ein dunkler Klotz. Das gehört beim Nacharbeiten
  in Pincel entfernt.
