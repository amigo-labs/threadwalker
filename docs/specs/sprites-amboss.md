---
status: implemented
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

- [x] AC-01 (always): Die Dateien behalten Namen, Bildgröße und Bildzahl.
- [x] AC-02 (always): Der Hintergrund hat Tiefe: mindestens 24 Farben, keine Farbe deckt mehr
  als 35 %.
- [x] AC-03 (always): Das HUD bleibt lesbar und der Boden liegt vorn: Die Decke (Zeilen 0–67)
  hat eine mittlere Helligkeit unter 0,2, und die Hallenwand (Zeilen 68–246) ist im Mittel
  dunkler als der Boden (Zeilen 247–359).
- [x] AC-04 (always): Amboss und beide Schlote haben einen dunklen Umriss (mindestens 85 % der
  deckenden Randpixel dunkel) und mindestens 10 Farben.
- [x] AC-05 (always): Der brennende Schlot ist oben sichtbar heller als der kalte (mittlere
  Helligkeit der deckenden Pixel in den Zeilen 0–13 mindestens 0,1 höher).
- [x] AC-06 (always): Der Generator erzeugt bei erneutem Lauf dieselben Pixel.
- [x] AC-07 (state, manual: braucht ein Fenster): Im Fenster wirkt der Amboss wie eine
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
| AC-01 | `amboss_sprites_keep_their_size` (game/tests/consistency.rs) | verified | f4c82cd |
| AC-02 | `amboss_background_has_depth_and_readable_ceiling` (game/tests/consistency.rs) | verified | f4c82cd |
| AC-03 | `amboss_background_has_depth_and_readable_ceiling` (game/tests/consistency.rs) | verified | f4c82cd |
| AC-04 | `amboss_objects_have_outlines` (game/tests/consistency.rs) | verified | f4c82cd |
| AC-05 | `burning_chimney_glows_on_top` (game/tests/consistency.rs) | verified | f4c82cd |
| AC-06 | `docs/art/generator/amboss.py` (feste Seeds); Abnahme: erneuter Lauf, danach `git status` sauber (alle vier Sprites und beide Vorschauen unverändert), 2026-12-05 | verified | f4c82cd |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: genietete Eisendecke, auf der HUD-Text gut lesbar ist; Hallenwand mit fernen Schloten in zwei Tiefen, Glutfenstern und Funken; Steinboden mit Glutschein unter dem Amboss. Grist, Amigo, der schattierte Amboss mit glühender Kante und die gemauerten Schlote heben sich klar ab, ebenso Rhythmus-Quadrate und Dialogkasten. Die Glutfenster waren im ersten Versuch zu groß und zu viele (wirkten wie ein Punktmuster) und sind jetzt kleiner und seltener. Brennende Schlote kamen im Fenster nicht vor (sie zünden erst im Spielverlauf); dass der brennende oben heller ist, prüft AC-05, und die Vorschau `amboss_vorschau.png` zeigt beide. Vorher: `amboss.png`, `amboss_sprites.png`; nachher: `amboss_neu.png`, `amboss_dialog_neu.png`; manual: Claude (Abnahme) checked die Vorher-Aufnahmen `amboss.png`/`amboss_sprites.png`, die Nachher-Aufnahme `amboss_neu.png` sowie `amboss_vorschau.png` und `amboss_hintergrund_vorschau.png`: Eisendecke mit gut lesbarem HUD, dunkle Hallenwand mit Schloten und Funken, Steinboden mit Glutschein unter dem Amboss; Grist, Amigo, Amboss, Schlote und Rhythmus-Quadrate klar erkennbar; brennender Schlot in der Vorschau oben hell. `amboss_neu.png` stimmt Pixel für Pixel mit dem jetzigen Hintergrund überein; `amboss_dialog_neu.png` zeigt dagegen noch den ersten Entwurf mit den großen Glutfenstern, 2026-12-05 | verified | f4c82cd |

## Summary

> Completed: 2026-12-05

- `docs/art/generator/amboss.py` erzeugt den Hintergrund des Amboss neu: genietete Eisendecke (Zeilen 0–67, dunkel für das HUD), Hallenwand mit fernen Schloten in zwei Tiefen, Glutfenstern und Funken, Steinboden mit Glutschein unter dem Amboss.
- Amboss (schattiert, glühende Kante, Holzklotz) und die gemauerten Schlote (brennend mit Glut oben, kalt mit Asche) haben dunkle Umrisse; Größen und Bildzahl bleiben, der Code der Welt ist unverändert.
- Vier Tests in `game/tests/consistency.rs` sichern Größe, Farbtiefe, Helligkeit von Decke, Wand und Boden, Umrisse und die Glut des brennenden Schlots.

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: `amboss_dialog_neu.png` nach der Abnahme mit dem endgültigen Hintergrund neu aufgenommen (vorher zeigte sie den ersten Entwurf mit großen Glutfenstern).
- 2026-12-05: AC-01 bis AC-03 halten schon die alten Dateien (Leitplanken); rot vor dem Erzeugen waren AC-04 (alter Schlot: 7 Farben) und AC-05 (an 0,34, aus 0,24).
