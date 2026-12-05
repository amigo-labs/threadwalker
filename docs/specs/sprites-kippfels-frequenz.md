---
status: implemented
created: 2026-12-05
size: M
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Welt 2 und Welt 8, sprites-glaszeit-archiv.md]
worlds: [kippfels, frequenz]
---

# Bessere Sprites für Kippfels und Frequenz

## Context

Nach Glaszeit und Archiv (`sprites-glaszeit-archiv.md`) sind unter den Welten 1–8 der Kippfels
und die Frequenz am schwächsten: Der Kippfels hat flache Schieferkacheln, winzige Anker-Ringe und
einen fast leeren Hintergrund; die Frequenz zeichnet ihren Boss „Static“ als Rauschen mit Gesicht
und hat einen schlichten Rahmen-Hintergrund. Das GDD beschreibt den Kippfels als schwebende
Steininseln über einem bodenlosen Abgrund und die Frequenz als Welt aus Schallwellen, deren Boss
ein chaotisches Fraktal ist. Die Sprites werden mit den Generatoren unter `docs/art/generator/`
neu erzeugt; der Code der Welten bleibt.

## Scope

### In scope

- Kippfels: `tiles` (Fels 0–2, Dornen 3), `hintergrund`, `wegpunkt`, `kristall`, `anker`,
  `anker_nah`.
- Frequenz: `hintergrund`, `licht`, `dissonanz` (2 Bilder), `static` (3 Bilder), `schuss_stark`,
  `schuss_schwach`.

### Out of scope

- Amigo und die übrigen Welten 1–8 (eigene Specs).
- Animationen, die der Code nicht schon abspielt (Dissonanz und Static wechseln ihre Bilder
  heute schon; mehr Bilder wären Code).

## Acceptance criteria

- [x] AC-01 (always): Jede neu erzeugte Datei behält Namen, Bildgröße und Bildzahl.
- [x] AC-02 (always): Die Felskacheln des Kippfels (Bilder 0–2) haben Struktur: mindestens 8
  Farben, keine Farbe deckt mehr als 60 %.
- [x] AC-03 (always): Wegpunkt, Kristall, beide Anker, beide Dissonanz-Bilder und alle drei
  Static-Bilder haben einen dunklen Umriss (mindestens 85 % der deckenden Randpixel dunkel) und
  mindestens 6 Farben.
- [x] AC-04 (always): Beide Hintergründe haben Tiefe und bleiben dunkel: mindestens 24 Farben,
  keine Farbe deckt mehr als 35 %, mittlere Helligkeit unter 0,3.
- [x] AC-05 (always): Der Anker in Reichweite ist sichtbar heller als der ferne (mittlere
  Helligkeit der deckenden Pixel mindestens 0,1 höher).
- [x] AC-06 (always): Die drei Static-Bilder und die zwei Dissonanz-Bilder unterscheiden sich
  (je Paar höchstens 70 % gleiche Pixel), damit das Flackern zu sehen ist.
- [x] AC-07 (always): Die Generator-Skripte liegen unter `docs/art/generator/` und erzeugen bei
  erneutem Lauf dieselben Pixel.
- [x] AC-08 (state, manual: braucht ein Fenster): Im Fenster wirkt der Kippfels wie schwebende
  Inseln über einem Abgrund und die Frequenz wie eine Welt aus Schall; Dornen, Anker, Kristall,
  Lichtpunkt, Schüsse, Dissonanzen und Static sind gut zu erkennen; Vorher-/Nachher-Aufnahmen.

## Technical notes

- Wie in `sprites-glaszeit-archiv.md`: `pixel.py` für Umriss, Schattierung, Rauschen; Tests lesen
  die Dateien mit `load_aseprite`.
- Lichtpunkt und Schüsse sind Licht, nicht Gegenstand: Sie bekommen keinen dunklen Umriss.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Dornen sind nur 24 Pixel hoch sichtbar | Die Dornen sitzen im unteren Teil der Kachel |
| Hintergrund und Kacheln gleich dunkel | Der Hintergrund bleibt dunkler als der Fels, damit die Inseln vorn liegen |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Kippfels und Frequenz zuerst unter den Welten 1–8 | dort ist der Abstand am größten; Meer, Amboss, Sporenwolke und Meridian sind schon ordentlich | gering |

## Open questions

- keine

## Summary

> Completed: 2026-12-05

- Kippfels neu erzeugt: Felskacheln mit Schichten und Gravitit-Funken, Kristalldornen, Abgrund-Hintergrund mit schwebenden Inseln, Wegpunkt, Kristall, ferner und naher Anker.
- Frequenz neu erzeugt: Hintergrund mit Wellenbändern und Schallringen, Lichtpunkt, Dissonanz (2 Bilder), Static als flackerndes Fraktal (3 Bilder), starker und schwacher Schuss.
- Generatoren `docs/art/generator/kippfels.py` und `frequenz.py` mit festen Seeds; Bildtests in `game/tests/consistency.rs`.
- Abnahme 2026-12-05 (spec-check): Gate `full` grün, AC-01–AC-07 per Testlauf, AC-08 anhand der Fensteraufnahmen unter `docs/art/fenster-1080p/` geprüft.

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `kippfels_and_frequenz_sprites_keep_their_size` (game/tests/consistency.rs) | verified | e416882 |
| AC-02 | `kippfels_rock_tiles_have_texture` (game/tests/consistency.rs) | verified | e416882 |
| AC-03 | `kippfels_and_frequenz_figures_have_outlines` (game/tests/consistency.rs) | verified | e416882 |
| AC-04 | `kippfels_and_frequenz_backgrounds_have_depth` (game/tests/consistency.rs) | verified | e416882 |
| AC-05 | `the_near_anchor_is_brighter` (game/tests/consistency.rs) | verified | e416882 |
| AC-06 | `static_and_dissonance_frames_differ` (game/tests/consistency.rs) | verified | e416882 |
| AC-07 | `docs/art/generator/kippfels.py`, `frequenz.py` (feste Seeds); zweiter Lauf ändert keine Datei | verified | e416882 |
| AC-08 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Kippfels – schattierte Inseln mit zerklüfteter Unterseite schweben im dunklen Abgrund (zuerst zu hell, sie drängten sich vor die Plattformen; jetzt abgedunkelt), Felskacheln mit Schichten und Gravitit-Funken, rote Kristalldornen an Boden und Decke, Anker golden in Reichweite, Wegpunkt als Steinmännchen mit Wimpel. Frequenz – Wellenbänder im Feld, Schallringe im Rand, Dissonanzen als rote Zackensterne, Lichtpunkt und Schüsse leuchten. Nachtrag 2026-12-05 (nach spec-check): Für die fehlenden Stellen habe ich das echte Spiel im Fenster mit einer lokalen, nicht eingecheckten Startänderung gestartet (Frequenz direkt in Phase 3, Kippfels mit anderem Start-x); gezeichnet wird unverändert. Static ist über dem Feld klar zu sehen – grauer Zackenstern mit Auge und Störstreifen, zwischen zwei Aufnahmen sichtbar ein anderes Bild (`frequenz_static_neu.png`, `frequenz_schuesse_neu.png`); starke Schüsse als türkise, schwache als kleine violette Lichtspindeln gut zu unterscheiden (`frequenz_schuesse_neu.png`). Kippfels: blauer Kristall am Boden und der nahe Anker golden in Reichweite (`kippfels_kristall_anker_neu.png`), Wegpunkt als graues Steinmännchen mit türkisem Wimpel, der ferne Anker matt (`kippfels_wegpunkt_neu.png`). Die Montage `frequenz_static_montage.png` bleibt als Zusatz. Vorher: `kippfels.png`, `kippfels_sprites_flug.png`, `frequenz.png`, `frequenz_sprites.png`; nachher: `kippfels_neu.png`, `kippfels_start_neu.png`, `kippfels_kristall_anker_neu.png`, `kippfels_wegpunkt_neu.png`, `frequenz_neu.png`, `frequenz_static_neu.png`, `frequenz_schuesse_neu.png` | verified | e416882 |

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
