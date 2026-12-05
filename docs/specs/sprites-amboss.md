---
status: todo
created: 2026-12-05
size: S
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Welt 6, sprites-kippfels-frequenz.md]
worlds: [amboss]
---

# Bessere Schmiedehalle für den Amboss

## Context

Der Amboss (Welt 6) zeichnet seinen Hintergrund als flache Flächen: dunkle Schlot-Silhouetten
vor einer braunen Wand, ein grauer Boden. Amboss und Schlote sind einfarbige Formen. Grist
(64 × 64) ist schon ausgearbeitet und bleibt. Erzeugt wird mit `docs/art/generator/amboss.py`;
der Code der Welt bleibt.

## Scope

### In scope

- `amboss/hintergrund` (640 × 360): Decke (Zeilen 0–67, dort steht das HUD), Hallenwand,
  Boden ab Zeile 247 (Entwurfs-y 200, `GROUND_Y`).
- `amboss/amboss` (56 × 46), `amboss/schlot_an`, `amboss/schlot_aus` (20 × 96).

### Out of scope

- Grist, die Werkstücke (5 Pixel hohe Balken), der Rhythmus-Balken.

## Acceptance criteria

- [ ] AC-01 (always): Die Dateien behalten Namen, Bildgröße und Bildzahl.
- [ ] AC-02 (always): Der Hintergrund hat Tiefe: mindestens 24 Farben, keine Farbe deckt mehr
  als 35 %.
- [ ] AC-03 (always): Das HUD bleibt lesbar und der Boden liegt vorn: Die Decke (Zeilen 0–67)
  hat eine mittlere Helligkeit unter 0,2, und die Hallenwand (Zeilen 68–246) ist im Mittel
  dunkler als der Boden (Zeilen 247–359).
- [ ] AC-04 (always): Amboss und beide Schlote haben einen dunklen Umriss (mindestens 85 % der
  deckenden Randpixel dunkel) und mindestens 10 Farben.
- [ ] AC-05 (always): Der brennende Schlot ist oben sichtbar heller als der kalte (mittlere
  Helligkeit der deckenden Pixel in den Zeilen 0–13 mindestens 0,1 höher).
- [ ] AC-06 (always): Der Generator erzeugt bei erneutem Lauf dieselben Pixel.
- [ ] AC-07 (state, manual: braucht ein Fenster): Im Fenster wirkt der Amboss wie eine
  Schmiedehalle mit Glut; Grist, Amigo, Amboss, Schlote und HUD sind gut zu erkennen;
  Vorher-/Nachher-Aufnahmen.

## Technical notes

- Wie die anderen Sprite-Specs: `pixel.py`, Tests lesen mit `load_aseprite`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Glutschein unter dem Amboss | bleibt auf dem Boden, die Wand darüber bleibt dunkel |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Grist bleibt | schon ausgearbeitet wie die anderen 64-Pixel-Figuren | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `amboss_sprites_keep_their_size` (game/tests/consistency.rs) | built |        |
| AC-02 | `amboss_background_has_depth_and_readable_ceiling` (game/tests/consistency.rs) | built |        |
| AC-03 | `amboss_background_has_depth_and_readable_ceiling` (game/tests/consistency.rs) | built |        |
| AC-04 | `amboss_objects_have_outlines` (game/tests/consistency.rs) | built |        |
| AC-05 | `burning_chimney_glows_on_top` (game/tests/consistency.rs) | built |        |
| AC-06 | `docs/art/generator/amboss.py` (feste Seeds); zweiter Lauf: gleiche Prüfsummen der vier Dateien | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: genietete Eisendecke, auf der HUD-Text gut lesbar ist; Hallenwand mit fernen Schloten in zwei Tiefen, Glutfenstern und Funken; Steinboden mit Glutschein unter dem Amboss. Grist, Amigo, der schattierte Amboss mit glühender Kante und die gemauerten Schlote heben sich klar ab, ebenso Rhythmus-Quadrate und Dialogkasten. Die Glutfenster waren im ersten Versuch zu groß und zu viele (wirkten wie ein Punktmuster) und sind jetzt kleiner und seltener. Brennende Schlote kamen im Fenster nicht vor (sie zünden erst im Spielverlauf); dass der brennende oben heller ist, prüft AC-05, und die Vorschau `amboss_vorschau.png` zeigt beide. Vorher: `amboss.png`, `amboss_sprites.png`; nachher: `amboss_neu.png`, `amboss_dialog_neu.png` | built |        |

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: AC-01 bis AC-03 halten schon die alten Dateien (Leitplanken); rot vor dem Erzeugen waren AC-04 (alter Schlot: 7 Farben) und AC-05 (an 0,34, aus 0,24).
