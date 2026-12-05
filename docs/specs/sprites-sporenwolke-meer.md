---
status: implemented
created: 2026-12-05
size: M
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Welt 5 und Welt 7, sprites-kacheln-rostgarten-kabinett-meridian.md]
worlds: [sporenwolke, meer]
---

# Bessere Kacheln und Pilze für die Sporenwolke, besseres Wasser für das Meer

## Context

Unter den Welten 1–8 sind nach den bisherigen Sprite-Specs die Sporenwolke und das Wasser des
Meers am flachsten: Der Moosboden der Sporenwolke ist fast einfarbig, und ihre Dickicht-Wände
bestehen aus drei Pilzen mit derselben Form, die wie gestempelt wirken. Das Wasser des Meers ist
eine blaue Fläche mit Strichen. Planken, Geisterplanken und Dach des Meers sind schon gut und
bleiben. Erzeugt wird mit `docs/art/generator/sporen_meer.py`; der Code der Welten bleibt.

## Scope

### In scope

- `sporenwolke/tiles`: Moosboden 0–3, Dickicht 4, Dunkel 5, Dunkel beleuchtet 6, Geröll 7.
- `sporenwolke/pilz_0..2`: drei verschiedene Pilzformen (Kuppel, Spitzhut, Büschel).
- `meer/tiles`: Wasser 0–3; Bilder 4–9 bleiben Pixel für Pixel gleich.

### Out of scope

- Symbionten, Nester, Köder der Sporenwolke; Wachen, Laternen, Koralle des Meers.

## Acceptance criteria

- [x] AC-01 (always): Die Dateien behalten Namen, Bildgröße und Bildzahl (Sporenwolke-Kacheln 8,
  Meer-Kacheln 10, je 32 × 32; Pilze 32 × 48).
- [x] AC-02 (always): Moosboden (Sporenwolke 0–3) und Wasser (Meer 0–3) haben Struktur: mindestens
  8 Farben, keine Farbe deckt mehr als 60 %.
- [x] AC-03 (always): Die dunkle Kachel bleibt dunkel (mittlere Helligkeit unter 0,05), die
  beleuchtete ist mindestens 0,05 heller als der mittlere Moosboden.
- [x] AC-04 (always): Die drei Pilze haben einen dunklen Umriss (mindestens 85 % der deckenden
  Randpixel dunkel), mindestens 10 Farben, und ihre Umrisse unterscheiden sich: Je zwei Pilze
  decken höchstens 75 % derselben Pixel (gemessen an der Vereinigung der deckenden Pixel).
- [x] AC-05 (always): ~~Die Meer-Bilder 4–9 (Planken, Geisterplanken, Dach) sind unverändert
  (gleiche Prüfsumme wie vor dieser Spec).~~ Ersetzt durch [sprites-gemini](sprites-gemini.md)
  AC-06 (2026-12-05): Die Planken kommen jetzt von Gemini.
- [x] AC-06 (always): Der Generator erzeugt bei erneutem Lauf dieselben Pixel.
- [x] AC-07 (state, manual: braucht ein Fenster): Im Fenster wirkt die Sporenwolke wie ein
  Pilzwald, die Dickicht-Wände sind abwechslungsreich, Figuren und Köder heben sich vom Boden ab;
  das Meer zeigt bewegt wirkendes Wasser, Stege bleiben klar; Vorher-/Nachher-Aufnahmen.

## Technical notes

- `pixel.read_frames` übernimmt unveränderte Bilder aus einer vorhandenen Datei.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Dunkle Kachel ohne Glutkappe | bleibt fast schwarz, die Welt lebt vom Licht der Kappen |
| Pilz-Büschel mit dünnen Stielen | Umriss bleibt geschlossen |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Planken des Meers bleiben | sie sind schon gut; weniger Änderung, weniger Risiko | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `sporenwolke_and_meer_sprites_keep_their_size` (game/tests/consistency.rs) | verified | f8dd6d5 |
| AC-02 | `moss_and_water_have_texture` (game/tests/consistency.rs); Gegenprobe: mit der alten Meer-Datei rot (4 Farben, 93 %) | verified | f8dd6d5 |
| AC-03 | `sporenwolke_dark_and_lit_tiles` (game/tests/consistency.rs) | verified | f8dd6d5 |
| AC-04 | `sporenwolke_mushrooms_differ_and_have_outlines` (game/tests/consistency.rs); nachgerechnet 93 / 94 / 98 % dunkle Randpixel | verified | f8dd6d5 |
| AC-05 | ersetzt durch sprites-gemini AC-06; bis dahin `meer_planks_and_roof_are_unchanged` (game/tests/consistency.rs); Gegenprobe: mit `f8dd6d5~1:assets/sprites/meer/tiles.aseprite` ebenfalls grün, also dieselbe Prüfsumme der Bilder 4–9 | verified | f8dd6d5 |
| AC-06 | `docs/art/generator/sporen_meer.py` (feste Seeds); erneuter Lauf bei der Abnahme: alle fünf Dateien geschrieben, `git status` sauber | verified | f8dd6d5 |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Sporenwolke – Moosboden mit Wurzeln, Laub und leuchtenden Sporen; die Dickicht-Wände wechseln Kuppel, Spitzhut und Büschel und wirken nicht mehr gestempelt; Amigo und der Köder-Hinweis heben sich ab. Meer – dunkelblaues Wasser mit hellen Wellenkämmen und Glitzern, Stege, Wache und Laterne klar. Vorher: `sporenwolke_sprites_koeder.png`, `meer_level_spiel.png`; nachher: `sporenwolke_kacheln_neu.png`, `meer_wasser_neu.png`; manual: Claude (Abnahme) checked die Vorher-/Nachher-Aufnahmen und `sporen_meer_vorschau.png`: Pilzwald mit abwechselnden Kuppel-, Spitzhut- und Büschel-Wänden, Amigo hebt sich ab, Meer mit Wellenkämmen, Stege klar; da die Nachher-Aufnahme keinen gelegten Köder zeigt, zusätzlich alle drei Köder auf die neuen Moos-Kacheln gelegt: rot, blau und gelb heben sich klar ab, 2026-12-05 | verified | f8dd6d5 |

## Summary

> Completed: 2026-12-05

- `docs/art/generator/sporen_meer.py` erzeugt den Moosboden der Sporenwolke (Wurzeln, Laub, leuchtende Sporen), Dunkel, beleuchtete Kachel und Geröll neu, dazu drei Pilzformen (Kuppel, Spitzhut, Büschel) für die Dickicht-Wände.
- Das Wasser des Meers (Bilder 0–3) hat Rauschen, Wellenkämme und Glitzern; Planken, Geisterplanken und Dach (Bilder 4–9) übernimmt der Generator über `pixel.read_frames` Pixel für Pixel.
- Fünf Tests in `game/tests/consistency.rs` sichern Größe, Struktur, Helligkeit, Pilz-Umrisse und -Formen sowie die Prüfsumme der unveränderten Meer-Bilder; der Code der Welten ist unverändert.

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: AC-01 und AC-03 halten schon die alten Dateien (Leitplanken); rot vor dem Erzeugen waren AC-02 (altes Wasser: 4 Farben, 93 %) und AC-04 (alter Pilz: 9 Farben, gleiche Form). AC-05 wurde mit der Prüfsumme der alten Datei grün gesetzt und blieb nach dem Erzeugen grün.
