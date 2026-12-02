---
status: todo
created: 2026-12-01
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 3, threadwalker-spec.md Welt 4]
worlds: [kabinett]
---

# Kabinett mit 32-Pixel-Feldern und Sprites (ADR-002, Schritt 3)

## Context

Das Kabinett (Welt 4, Dungeon Crawler) ist seit M1 gebaut und zeichnet Rechtecke auf 16-Pixel-Feldern
im mittigen Entwurfsbereich. ADR-002 legt 640×360, 32-Pixel-Felder, 64-Pixel-Figuren und geladene
Sprites fest. Meer, Amboss, Sporenwolke und Frequenz sind schon umgebaut; das Kabinett folgt demselben
Muster wie Meer und Sporenwolke (Draufsicht, scrollende Kamera).

Für das Kabinett selbst gibt es keine Feature-Spec, es stammt aus der Zeit vor dem Spec-Workflow.
Diese Spec beschreibt nur den Umbau der Darstellung. Die Spielregeln (Schnitt, Erinnerungen,
Licht, Ausgang, Sterne) bleiben, in Feldern gemessen, unverändert.

Die Nutzerin bzw. der Nutzer hat am 2026-12-01 „Weiter“ gesagt, ohne Rückfragen zu wollen. Offene
Punkte stehen als begründete Annahmen unten.

## Scope

### In scope

- Feldgröße 32 Pixel, alle Längen und Geschwindigkeiten mitskaliert.
- Kamera, die das Bild füllt und an der Karte endet.
- Geladene Sprites für Boden, Möbel, Ausgang, Erinnerungen, Schnitt und Amigo, mit Rechtecken als
  Rückfall.
- Das Licht des Lebend-Samens dunkelt Sprites wie bisher die Rechtecke ab.
- Eine Eingabe-Struktur ohne Tastatur (`step`), damit die Darstellung testbar ist.

### Out of scope

- Neue Spielregeln, neue Gegner, ein anderes Level.
- Bessi als Sprite (weltübergreifend, eigene Spec).
- Handgezeichnete Grafiken: Die Sprites sind erzeugte Platzhalter.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel zeichnet das Kabinett mit Feldern von 32×32 Pixeln. In Feldern
  gemessen bleibt alles gleich: Amigo läuft 4,375 Felder pro Sekunde, eine Erinnerung 2,375, das
  Licht reicht 5,75 Felder, der Schnitt sitzt 1 Feld vor Amigo und trifft im Umkreis von 0,8125
  Feldern.
- [ ] AC-02 (always): Die Kamera folgt Amigo und zeigt nie etwas außerhalb der Karte: Der Bildrand
  liegt immer innerhalb der Karte (1280×896 Pixel bei 640×360 Bildgröße).
- [ ] AC-03 (always): Sind die Sprites des Kabinetts geladen, zeichnet das Spiel damit Boden, Möbel,
  Ausgang, Erinnerungen, den Schnitt und Amigo. Fehlt ein Sprite, zeichnet es an derselben Stelle
  farbige Rechtecke wie bisher, statt nichts zu zeichnen.
- [ ] AC-04 (always): Das Licht wirkt auf Sprites wie auf Rechtecke: Ein Feld oder eine Erinnerung
  wird mit der Helligkeit ihres Ortes eingefärbt (heller nahe bei Amigo), und was außerhalb des
  Lichts liegt, wird nicht gezeichnet.
- [ ] AC-05 (state): Solange noch eine Erinnerung lebt, zeigt der Ausgang das geschlossene Bild;
  sind alle geschnitten, das offene.
- [ ] AC-06 (state): Solange Amigo läuft, spielt seine Lauf-Animation; steht er, die
  Stand-Animation. Läuft er nach links, ist er gespiegelt. Amigo ist 64 Pixel hoch, der untere Rand
  seines Sprites liegt am unteren Rand der Kollisionsbox. Eine Erinnerung, die weiter unten steht
  als Amigo, verdeckt ihn; eine weiter oben wird von ihm verdeckt.
- [ ] AC-07 (always): Für jeden Sprite-Namen, den das Kabinett verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`.
- [ ] AC-08 (event): Wenn das Spiel headless ins Kabinett geht und Update und Draw läuft, mit
  Bewegung und Schnitt, dann tritt keine Panic auf. Escape führt zurück zum Loom.
- [ ] AC-09 (state, manual: braucht ein Fenster): Solange das Kabinett in einem Fenster läuft, sind
  Dielen, Möbel, Erinnerungen und Amigo als Pixel-Art zu sehen (keine Rechtecke), das Licht fällt
  sichtbar ab, und die Texte bleiben lesbar.

## Technical notes

- Vorbild: `worlds/sporenwolke` (Kamera, `sprite_or`, Sortierung nach Fußlinie, Test-Helfer).
- Helligkeit über `SpriteInstance::tint` (Grauwert der Lichtstärke).
- Die Karte bleibt 40×28 Felder; sichtbar sind 20×11 statt 30×17 Felder.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Amigo in einer Kartenecke | Kamera bleibt in der Karte, Amigo im Bild (AC-02) |
| Erinnerung außerhalb des Lichts | wird nicht gezeichnet (AC-04) |
| Unverwundbarkeit nach einem Treffer | Amigo blinkt rötlich, auch als Sprite |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Alles wird mit Faktor 2 skaliert | Spielgefühl in Feldern bleibt gleich | Man sieht weniger Felder; das Licht begrenzt die Sicht ohnehin auf 5,75 Felder |
| Möbel sind flache 32×32-Felder | Einfach, Kollision bleibt feldgenau | Wirkt weniger räumlich als hohe Möbel |
| Kamera endet an der Karte | Wie Meer und Sporenwolke | Vorher sah man am Rand Schwarz; keine Regel hängt daran |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `ac01_fields_are_32_pixels_and_values_keep_their_field_measure` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-02 | `ac02_camera_never_shows_anything_outside_the_map` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-03 | `ac03_sprites_when_loaded_rectangles_otherwise` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-04 | `ac04_light_tints_sprites_and_hides_what_is_out_of_reach` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-05 | `ac05_exit_shows_closed_until_all_memories_are_cut` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-06 | `ac06_amigo_animates_stands_on_his_box_and_is_sorted_with_the_memories` (game/src/worlds/kabinett/mod.rs) | built |        |
| AC-07 | `kabinett_sprites_exist_as_aseprite_files` (game/tests/consistency.rs) | built |        |
| AC-08 | `kabinett_runs_headless_with_movement_cut_and_escape` (game/tests/smoke.rs) | built |        |
| AC-09 | manual: Claude checked Dielen, Möbel, Erinnerungen, Schnitt, Lichtabfall und Texte im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahme `docs/art/fenster-1080p/kabinett_sprites.png`. Ausgang nicht erreicht, Bewegung nur im Standbild, echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-01: Ohne Rückfrage spezifiziert („Weiter“). Die Entscheidungen stehen als Annahmen oben.
- 2026-12-01 (spec-build): Tests und Umbau entstanden in einem Schritt; einen eigenen roten Lauf
  der neuen Tests gab es nicht. Der bestehende Test und die Smoke-Tests blieben grün.
- 2026-12-01 (spec-build): `update` liest nur noch die Tasten und ruft `step` mit einer
  Eingabe-Struktur auf. Die Regeln in `step` sind unverändert übernommen.
- 2026-12-01 (Fenster-Prüfung): Der Grund hinter den Feldern ist jetzt reines Schwarz. Das
  bisherige Fast-Schwarz erschien im Fenster grau und damit heller als die dunkelsten Felder am
  Rand des Lichts.
- 2026-12-01 (spec-build): Erinnerungen wechseln alle 14 Ticks zwischen zwei Bildern und schauen
  zu Amigo. Das ist nur Darstellung.
