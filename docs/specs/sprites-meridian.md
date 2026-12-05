---
status: implemented
created: 2026-12-05
size: S
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Meridian, sprites-kacheln-rostgarten-kabinett-meridian.md]
worlds: [meridian, inverser-meridian]
---

# Unterscheidbare Figuren, Brunnen und Portal im Meridian

## Context

Orin, die Händlerin und der Wächter im Meridian sind dieselbe ausgearbeitete Figur in drei
Farben – ein alter Mann im Mantel. Brunnen und Portal sind flache Ellipsen. Die Grundfigur ist
detaillierter, als ein Generator sie zeichnen würde; sie bleibt und bekommt je Rolle eigene
Merkmale. Brunnen und Portal werden neu erzeugt. Generator: `docs/art/generator/meridian.py`,
die Grundfiguren liegen unter `docs/art/generator/basis/`.

## Scope

### In scope

- `meridian/orin` (Schal, Buch), `meridian/haendlerin` (Kopftuch, Kiepe mit Waren, Beutel),
  `meridian/waechter` (Helm mit Busch, Abzeichen, Gürtel, Speer), je 64 × 64.
- `meridian/brunnen` (128 × 96), `meridian/portal` (96 × 96).

### Out of scope

- Neue Figuren-Sprites für die Bewohner des Inversen Meridians (sie nutzen dieselben drei, getönt).

## Acceptance criteria

- [x] AC-01 (always): Die Dateien behalten Namen, Bildgröße und Bildzahl.
- [x] AC-02 (always): Die drei Figuren sind an ihrer Form zu unterscheiden: Je zwei Figuren
  unterscheiden sich in mindestens 60 Pixeln der Deckung (deckend in der einen, durchsichtig in
  der anderen).
- [x] AC-03 (always): ~~Die ausgearbeitete Grundfigur bleibt: In jeder Figur sind mindestens 70 %
  der deckenden Pixel ihrer Grundfigur (`basis/meridian_<name>.rgba`, rohe RGBA-Bytes der Dateien vor dieser Spec) unverändert.~~
  Entfällt seit [sprites-gemini](sprites-gemini.md) (2026-12-05): Die drei Figuren sind jetzt
  Geminis drei verschiedene Menschen; `meridian.py` mit den Grundfiguren bleibt als Quelle der
  früheren Fassung.
- [x] AC-04 (always): Brunnen und Portal haben einen dunklen Umriss (mindestens 85 % der
  deckenden Randpixel dunkel) und mindestens 24 Farben.
- [x] AC-05 (always): Der Generator erzeugt bei erneutem Lauf dieselben Pixel.
- [x] AC-06 (state, manual: braucht ein Fenster): Im Fenster sind Orin, Händlerin und Wächter auf
  einen Blick zu unterscheiden; Brunnen und Portal wirken plastisch; im Inversen Meridian bleiben
  die getönten Figuren lesbar; Vorher-/Nachher-Aufnahmen.

## Technical notes

- Merkmale werden als eigene Ebenen mit Schattierung und Umriss über (Kopftuch, Helm, Schal,
  Buch) bzw. hinter (Kiepe, Speer) die Grundfigur gelegt.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Generator läuft zweimal | Grundlage sind die Bilder unter `basis/`, nicht die erzeugten Dateien; Merkmale werden nie doppelt gezeichnet |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Grundfigur behalten statt neu erzeugen | sie ist feiner als erzeugte Figuren | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `meridian_sprites_keep_their_size` (game/tests/consistency.rs) | verified | fd4dca7 |
| AC-02 | `meridian_figures_differ_in_shape` (game/tests/consistency.rs) | verified | fd4dca7 |
| AC-03 | entfällt (sprites-gemini); bis dahin `meridian_figures_keep_their_base` (game/tests/consistency.rs); Abnahme: `basis/*.rgba` pixelgleich mit den Dateien aus `fd4dca7^` (pincel-Export) | verified | fd4dca7 |
| AC-04 | `meridian_fountain_and_portal_are_shaded` (game/tests/consistency.rs) | verified | fd4dca7 |
| AC-05 | `docs/art/generator/meridian.py` (Grundlage `basis/*.rgba`); zweiter Lauf: gleiche Prüfsummen der fünf Dateien | verified | fd4dca7 |
| AC-06 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Meridian – die Händlerin mit rotem Kopftuch und Kiepe voller Waren, der Wächter mit Helm, rotem Busch und Speer, beide auf einen Blick zu unterscheiden; Brunnen mit Steinrand, Wellenringen und Strahl; Portal mit goldenen Nieten und leuchtendem Wirbel. Inverser Meridian – Dieb (Orin-Figur mit Schal und Buch), Händler und Wirtin (Kopftuch, Kiepe) bleiben getönt lesbar. Orin selbst stand nicht im Bildausschnitt; seine Merkmale zeigt `meridian_vorschau.png`, und im Inversen Meridian trägt der Dieb dieselbe Figur. Vorher: `meridian_level_spiel.png`, `meridian_sprites_platz.png`, `inverser_meridian.png`; nachher: `meridian_figuren_neu.png`, `meridian_portal_neu.png`, `inverser_meridian_figuren_neu.png` | verified | fd4dca7 |

## Summary

> Completed: 2026-12-05

- Orin (Schal, Buch), Händlerin (Kopftuch, Kiepe, Beutel) und Wächter (Helm mit Busch, Abzeichen, Gürtel, Speer) haben eigene Merkmale über bzw. hinter der unveränderten Grundfigur.
- Brunnen (128 × 96) und Portal (96 × 96) neu erzeugt: dunkler Umriss, Schattierung, mehr Farben.
- Generator `docs/art/generator/meridian.py` baut auf den Grundfiguren unter `basis/*.rgba` auf und ist reproduzierbar.
- Tests in `game/tests/consistency.rs` halten Größe, Formunterschied, Erhalt der Grundfigur und Umriss/Farbzahl fest.

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: Die Grundfiguren liegen als rohe RGBA-Bytes vor, weil weder die Engine noch das Spiel einen PNG-Decoder bereitstellen und eine neue Abhängigkeit für einen Test nicht lohnt; `.gitattributes` markiert `*.rgba` als binär.
- 2026-12-05: AC-01 und AC-03 halten schon die alten Dateien (Leitplanken); rot vor dem Erzeugen waren AC-02 (alle drei Figuren deckungsgleich: 0 Pixel Unterschied) und AC-04 (alter Brunnen: 8 Farben).
- 2026-12-05: Im Inversen Meridian tragen Dieb und Bettler die Orin-Figur (Schal und Buch), Händler
  und Wirtin die Händlerin (Kopftuch, Kiepe). Das passt zu einer Spiegelwelt derselben Leute;
  eigene Sprites für sie wären eine eigene Spec.
