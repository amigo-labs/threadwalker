---
status: todo
created: 2026-12-02
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 3, threadwalker-spec.md Welt 3]
worlds: [rostgarten]
---

# Rostgarten mit 32-Pixel-Feldern, Sprites und großer, scrollender Karte (ADR-002, Schritt 3)

## Context

Der Rostgarten (Welt 3, Tower Defense) ist seit M1 gebaut: ein Gitter von 27×12 Feldern zu 16
Pixeln, Rechtecke. Mit 32-Pixel-Feldern passt dieses Gitter nicht mehr ins Bild (640×360).

Eine erste Fassung dieser Spec verkleinerte die Karte auf 19×9 Felder, damit alles auf einen Schirm
passt (in Analogie zur Kippfels-Entscheidung, ohne Rückfrage). Die Nutzerin bzw. der Nutzer hat
das am 2026-12-02 korrigiert: **Im Rostgarten ist die Karte viel größer als das Bild und scrollt.**
Die Karte ist jetzt 32×18 Felder (1024×576 Pixel, wie Meer und Sporenwolke), der Pfad windet sich
in vier Bahnen, und die Kamera folgt dem Bau-Cursor.

Die Regeln (Türme bauen, benachbarte Türme verbinden, drei Wellen, Kern, Sterne, Bessi-Intro,
Neustart) bleiben. Neu sind Maße, Karte, Kamera und Darstellung.

## Scope

### In scope

- Feldgröße 32 Pixel, Gitter 32×18 (1024×576 Pixel), größer als das Bild.
- Kamera folgt dem Bau-Cursor und endet am Gitterrand.
- Pfad: vier Bahnen in den Reihen 2, 6, 10 und 14, abwechselnd nach rechts und links, verbunden
  über die Spalten 28 und 3; zwischen den Bahnen je drei Reihen Baufelder. Der Kern liegt am
  linken Ende der letzten Bahn.
- Reichweite und Tempo in Feldern unverändert.
- Geladene Sprites für Baufeld, Pfad, Kern, Turm (verbunden anders), Creep und Amigo, mit
  Rechtecken als Rückfall.
- Eine Eingabe-Struktur ohne Tastatur (`step`) und ein Referenzspieler als Lösbarkeitstest.

### Out of scope

- Neue Türme, Gegner oder Wellen; Änderungen an Kosten, Schaden oder Belohnung.
- Handgezeichnete Grafiken: Die Sprites sind erzeugte Platzhalter.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel zeichnet den Rostgarten mit Feldern von 32×32 Pixeln. Das Gitter
  ist 32 Felder breit und 18 hoch, also in beiden Richtungen mehr als anderthalbmal so groß wie das
  Bild. Die Kamera folgt dem Bau-Cursor: Das Cursor-Feld liegt immer ganz im Bild, in der
  Kartenmitte steht es in der Bildmitte, und der Bildrand verlässt das Gitter nie.
- [ ] AC-02 (always): Der Pfad ist zusammenhängend (jedes Feld grenzt an das nächste), beginnt am
  linken Rand, endet am Kern und hat vier waagerechte Bahnen. Kein Pfadfeld ist bebaubar.
- [ ] AC-03 (always): In Feldern gemessen bleiben die Werte gleich: Ein Turm reicht 3,125 Felder,
  die Creeps der drei Wellen laufen 1,625 / 1,875 / 2,125 Felder pro Sekunde.
- [ ] AC-04 (event): Wenn ein Referenzspieler nach einem festen Plan Türme baut und verbindet,
  sobald er sie bezahlen kann, dann übersteht er alle drei Wellen, und das Spiel schließt die Welt
  mit mindestens 2 Sternen ab.
- [ ] AC-05 (event): Wenn niemand einen Turm baut, dann fällt der Kern auf 0 und das Spiel zeigt
  die Niederlage; die Welt wird nicht abgeschlossen.
- [ ] AC-06 (always): Sind die Sprites des Rostgartens geladen, zeichnet das Spiel damit Baufelder,
  Pfad, Kern, Türme (verbundene mit dem Kupfer-Sprite), Creeps und Amigo am Kern. Fehlt ein Sprite,
  zeichnet es an derselben Stelle farbige Rechtecke, statt nichts zu zeichnen.
- [ ] AC-07 (always): Ein Turm steht mit dem Fuß auf seinem Feld und ragt 8 Pixel ins Feld darüber;
  Amigo ist 64 Pixel hoch und steht neben dem Kern, auf der Seite, von der der Pfad nicht kommt. Ein Creep wechselt alle 8 Ticks zwischen zwei
  Bildern.
- [ ] AC-08 (always): Für jeden Sprite-Namen, den der Rostgarten verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`.
- [ ] AC-09 (event): Wenn das Spiel headless in den Rostgarten geht und läuft, dann tritt keine
  Panic auf (bestehender Smoke-Test bleibt grün).
- [ ] AC-10 (state, manual: braucht ein Fenster): Solange der Rostgarten in einem Fenster läuft,
  sind Gitter, Türme, Creeps und Kern als Pixel-Art zu sehen, der Bau-Cursor ist klar erkennbar,
  und Intro und Texte bleiben lesbar.
- [ ] AC-11 (state, manual: Spielgefühl): Solange jemand den Rostgarten spielt, ist er weder
  trivial noch unfair, und man behält trotz Scrollen den Überblick über Creeps und Kern.

## Technical notes

- Der alte Pfad war 72 Felder lang, der neue ist 115. Das Tempo in Feldern bleibt, also bleibt die
  Zeit, die ein Creep in der Reichweite eines Turms verbringt, gleich; die Gesamtzeit auf dem Pfad
  steigt von rund 44 auf 71 Sekunden (Welle 1).
- Gitter und Creeps rechnen in Weltpixeln ab der Gitter-Ecke; `draw` zieht die Kamera ab.
- Vorbild für Sprites und Tests: `worlds/kabinett`, `worlds/kippfels`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Bau-Cursor am Gitterrand | bleibt im Gitter, die Kamera endet am Rand |
| Creeps oder Kern außerhalb des Bildes | laufen weiter; man sieht sie erst, wenn der Cursor dorthin wandert (AC-11) |
| Niederlage | Hinweis zum Neustart steht im unteren Rand, nicht auf dem Gitter |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Gitter 32×18 | „viel größer“ ohne genaue Zahl; gleiche Kartengröße wie Meer und Sporenwolke | Längerer Pfad macht die ohnehin leichte Welt eher noch leichter |
| Kamera folgt dem Cursor | Der Cursor ist das Einzige, was der Spieler bewegt | Was abseits passiert, sieht man nicht; es gibt keine Übersichtskarte |
| Werte in Feldern unverändert | Kleinste Änderung an der Balance | Ob die alte Balance gut war, hat nie jemand geprüft (M2-Playtest offen) |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_grid_is_larger_than_the_view_and_the_camera_follows_the_cursor` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-02 | `ac02_path_is_connected_from_the_left_edge_to_the_core` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-03 | `ac03_range_and_speeds_keep_their_field_values` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-04 | `ac04_reference_player_survives_all_three_waves` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-05 | `ac05_without_towers_the_core_falls` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-06 | `ac06_ac07_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-07 | `ac06_ac07_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/rostgarten/mod.rs); der Bildwechsel des Creeps ist nur über Zähler und Konstante geprüft, nicht am gezeichneten Bild | built |        |
| AC-08 | `rostgarten_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-09 | `locked_world_cannot_be_entered_headless` (Abschnitt mit Item: Rostgarten läuft samt Bessi-Intro), `every_screen_fills_the_whole_view` (game/tests/smoke.rs) | built |        |
| AC-10 | manual: Claude checked die große Karte beim Scrollen (oberer Teil mit erster Welle und verbundenen Türmen; Kern mit Amigo unten links), Cursor und HUD im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-02; Aufnahmen `docs/art/fenster-1080p/rostgarten_sprites_*.png`. Scrollen nur an Standbildern, Sieg und Niederlage nicht gesehen, echter Monitor nicht geprüft | built |        |
| AC-11 |      | open   |        |

## Decisions

- 2026-12-02: Ohne Rückfrage spezifiziert, in Analogie zur Kippfels-Entscheidung (siehe Context).
- 2026-12-02 (spec-build): Tests und Umbau entstanden in einem Schritt, ohne eigenen roten Lauf.
  `update` liest nur noch die Tasten und ruft `step` auf; die Regeln sind unverändert übernommen.
- 2026-12-02 (spec-build, Befund zur Balance): Der Referenzspieler gewinnt mit allen 10
  Kernpunkten, und zwar auch dann, wenn er nur die ersten **zwei** verbundenen Türme baut (Probe
  mit gekürztem Plan: 8, 4 und 2 Türme, jedes Mal Kern 10). Die Welt ist damit sehr leicht. Die
  Werte je Turm und Creep sind unverändert, vermutlich war das auf der alten Karte genauso;
  geprüft hat es dort niemand. Die Balance bleibt hier unangetastet (Out of scope) und gehört in
  AC-11 bzw. in den M2-Playtest.
- 2026-12-02 (Fenster-Prüfung): Die Wellen-Anzeige lag auf dem Gitter und steht jetzt in der
  ersten HUD-Zeile; der Neustart-Hinweis nach einer Niederlage steht im unteren Rand.
- 2026-12-02 (spec-build): Fäden und Strahlen gehen von der Linse des Turms aus, nicht mehr von
  der Feldmitte, und werden über den Türmen gezeichnet.
- 2026-12-02 (Revision): Karte von 19×9 auf 32×18 vergrößert, mit scrollender Kamera (siehe
  Context). Die Analogie zum Kippfels war falsch: Dort braucht man Boden und Decke gleichzeitig im
  Bild, ein Tower Defense darf scrollen. Der Befund oben zur Balance stammt von der kleinen Karte;
  auf der großen gewinnt der Referenzspieler ebenfalls (Test zu AC-04), die Probe mit weniger
  Türmen wurde dort nicht wiederholt. Test zu AC-01 und die Zahlen in AC-02, AC-06 und AC-07 sind
  angepasst.
