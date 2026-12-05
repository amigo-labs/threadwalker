---
status: implemented
created: 2026-12-05
size: M
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Welt 11 und Welt 13]
worlds: [glaszeit, archiv]
---

# Bessere Sprites für Glaszeit und Archiv

## Summary

> Completed: 2026-12-05

- Die 13 Sprites der Glaszeit und des Archivs sind neu erzeugt, mit Schattierung, Struktur und dunklen Umrissen; Namen, Bildgrößen und Bildzahlen sind gleich geblieben.
- Die drei Zeiten der Glaszeit (Sandstein mit Gras, blaugraue Platten, dunkles, gesprungenes Glas) und die drei Archiv-Räume (Schubladen, Datenraster, Steinboden) sind klar unterscheidbar; Vela ist jetzt eine verhüllte Weberin mit Kern und Fäden.
- Generator-Skripte mit festen Zufallszahlen und README liegen unter `docs/art/generator/`; ein erneuter Lauf ergibt dieselben Dateien.
- Vier Tests in `game/tests/consistency.rs` prüfen Größe und Bildzahl, die Struktur der Bodenkacheln, Umriss und Schattierung der Figuren und die Unterscheidbarkeit der Hindernisse.

## Context

Die Sprites der Welten 9–13 sind erzeugte Platzhalter. Knochenhain und Parlament tragen ihre
Stimmung schon (Knochenbäume, Feuer, Krähen). Die Glaszeit zeichnet ihre Zeiten aber mit flachen,
einfarbigen Kacheln, und das Archiv mit Flickenkacheln, schlichten Schatten und einer Vela aus
einem Fünfeck mit Gesichtern – für die Endgegnerin zu schwach. Auf „Bessere Sprites erzeugen“ der
Nutzerin bzw. des Nutzers werden die Sprites dieser zwei Welten neu erzeugt, weiter mit Skript,
aber mit Schattierung, Struktur und Umrissen. Der Code der Welten bleibt, wie er ist.

## Scope

### In scope

- Neu erzeugt: `glaszeit/tiles`, `glaszeit/samen`, `glaszeit/kristall_kind`,
  `glaszeit/kristall_klang`; `archiv/tiles`, `archiv/schatten`, `archiv/schatten_gold`,
  `archiv/kern`, `archiv/splitter`, `archiv/datenkugel`, `archiv/knoten`, `archiv/ausgang`,
  `archiv/vela`.
- Die Generator-Skripte im Repo, reproduzierbar.

### Out of scope

- Animationen (die Welten spielen heute keine für diese Sprites ab; das wäre Code).
- Amigo, die Figuren aus Meridian, Knochenhain, Parlament, Inverser Meridian und die Welten 1–8
  (eigene Specs, falls gewünscht).
- Grafik von Menschenhand; das bleibt erzeugte Pixel-Grafik.

## Acceptance criteria

- [x] AC-01 (always): Jede neu erzeugte Datei behält Namen, Bildgröße und Bildzahl, damit die
  Welten sie unverändert zeichnen.
- [x] AC-02 (always): Jede Bodenkachel (Glaszeit: Vergangenheit, Gegenwart, Zukunft; Archiv:
  Boden, Flucht, Wacht, Kern) hat Struktur: mindestens 8 verschiedene Farben, und keine Farbe deckt
  mehr als 60 % der Kachel.
- [x] AC-03 (always): Jede Figur und jedes Objekt (Schatten, Kern, Splitter, Datenkugel, Knoten,
  Ausgang, Vela, Samen, beide Kristalle) hat einen dunklen Umriss – mindestens 85 % der deckenden
  Randpixel sind dunkel (relative Helligkeit unter 0,3) – und mindestens 6 Farben (Schattierung).
- [x] AC-04 (always): Hindernis-Kacheln der Glaszeit (Bilder 3–10) unterscheiden sich sichtbar:
  keine zwei sind sich in mehr als 70 % der Pixel gleich.
- [x] AC-05 (always): Die Generator-Skripte liegen unter `docs/art/generator/`, nutzen feste
  Zufallszahlen und erzeugen bei erneutem Lauf dieselben Pixel; eine README sagt, wie man sie
  aufruft.
- [x] AC-06 (state, manual: braucht ein Fenster): Im Fenster wirken die drei Zeiten der Glaszeit
  und die drei Räume des Archivs stimmig und klar unterscheidbar, Hindernisse sind erkennbar, und
  Vela wirkt als Endgegnerin; Vorher-/Nachher-Aufnahmen.

## Technical notes

- Die Skripte schreiben `.aseprite` über den MCP-Server von amigo-pincel (`pincel-mcp`), wie die
  bisherigen; gemeinsame Helfer (Umriss, Schattierung, Rauschen) in einer Datei.
- Tests lesen die Dateien mit `amigo_engine::amigo_assets::load_aseprite`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Kachel mit durchsichtigen Pixeln | Bodenkacheln sind voll deckend, Hindernisse dürfen Ränder haben |
| Halbtransparente Pixel am Rand (Leuchten) | zählen nicht als Randpixel für den Umriss |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Glaszeit und Archiv zuerst | dort ist der Abstand zum Rest am größten | gering |
| Skript statt Handarbeit | es gibt hier keine Zeichnerin; Skripte bleiben nachvollziehbar | mittel: Stil bleibt technisch |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `renewed_sprites_keep_their_size_and_frame_count` (game/tests/consistency.rs) | verified | 2df4579 |
| AC-02 | `floor_tiles_have_texture` (game/tests/consistency.rs) | verified | 2df4579 |
| AC-03 | `figures_have_a_dark_outline_and_shading` (game/tests/consistency.rs) | verified | 2df4579 |
| AC-04 | `glaszeit_obstacles_look_different` (game/tests/consistency.rs) | verified | 2df4579 |
| AC-05 | `docs/art/generator/` mit README; feste Seeds (`pixel.rng`); zweiter Lauf beider Skripte ändert keine Datei (`git status` sauber) | verified | 2df4579 |
| AC-06 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Glaszeit – Vergangenheit (Sandstein, Gras), Gegenwart (blaugraue Platten), Zukunft (dunkles, gesprungenes Glas) klar verschieden; Mauer, Fluss, Hecke, Tür, Geröll, Kluft, Brücke und Beet erkennbar. Der Zukunftsboden wiederholte zuerst einen leuchtenden Riss je Kachel als Muster, jetzt laufen feine Risse über den Rand. Archiv – Sprung (Schubladen in Weltfarben), Flucht (Datenraster), Wacht (Steinboden) klar verschieden; Schatten mit Kapuze und Augen gut sichtbar; Vela als verhüllte Weberin mit Kern und Fäden trägt das Gespräch. Wacht- und Kernboden wiederholten zuerst ihr Muster sichtbar und sind jetzt ruhiger. Vorher: `glaszeit_vergangenheit.png`, `glaszeit_zukunft.png`, `archiv_sprung.png`, `archiv_flucht.png`, `archiv_wacht.png`, `archiv_talk.png`; nachher: `*_neu.png` in `docs/art/fenster-1080p/` | verified | 2df4579 |

## Decisions

- 2026-12-05: Auf „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
