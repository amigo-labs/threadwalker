---
status: todo
created: 2026-12-02
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 3, threadwalker-spec.md Meridian]
worlds: [meridian]
---

# Meridian mit 32-Pixel-Feldern und Sprites (ADR-002, Schritt 3)

## Context

Meridian (Hub, Draufsicht) ist seit M1 gebaut und zeichnet Rechtecke auf 16-Pixel-Feldern. ADR-002
legt 640×360, 32-Pixel-Felder, 64-Pixel-Figuren und geladene Sprites fest. Der Umbau folgt dem
Muster von Kabinett und Sporenwolke. Die Regeln (Laufen, Ansprechen, Dialoge mit Effekten, Portal
zum Loom) bleiben, in Feldern gemessen, unverändert.

Die Nutzerin bzw. der Nutzer hat am 2026-12-02 „Mach Meridian und Rostgarten noch“ gesagt. Offene
Punkte stehen als Annahmen unten.

## Scope

### In scope

- Feldgröße 32 Pixel, alle Längen und Geschwindigkeiten mitskaliert; Karte bleibt 30×17 Felder.
- Kamera, die das Bild füllt und an der Karte endet.
- Geladene Sprites für Pflaster, Stadtmauer, Orins Dach, Brunnen, Portal, die drei Figuren und
  Amigo, mit Rechtecken als Rückfall.

### Out of scope

- Neue Dialoge, neue Figuren, eine andere Karte.
- Eigene Figuren für Händlerin und Loom-Wächter: Beide sind vorerst umgefärbte Fassungen von Orin.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel zeichnet Meridian mit Feldern von 32×32 Pixeln. In Feldern gemessen
  bleibt alles gleich: Amigo läuft 5 Felder pro Sekunde, er spricht Figuren im Umkreis von 1,5
  Feldern an, und Gebäude, Figuren und Portal stehen auf denselben Feldern wie bisher.
- [ ] AC-02 (always): Die Kamera folgt Amigo und zeigt nie etwas außerhalb der Karte (960×544
  Pixel bei 640×360 Bildgröße).
- [ ] AC-03 (always): Sind die Sprites von Meridian geladen, zeichnet das Spiel damit Pflaster,
  Stadtmauer, das Dach von Orins Haus, den Brunnen (ein Sprite über 4×3 Felder), das Portal (ein
  Sprite über 3×3 Felder), Orin, die Händlerin, den Loom-Wächter und Amigo. Fehlt ein Sprite,
  zeichnet es an derselben Stelle farbige Rechtecke, statt nichts zu zeichnen.
- [ ] AC-04 (state): Solange Amigo läuft, spielt seine Lauf-Animation; steht er oder läuft ein
  Dialog, die Stand-Animation. Läuft er nach links, ist er gespiegelt.
- [ ] AC-05 (always): Amigo und die Figuren sind 64 Pixel hoch und stehen mit den Füßen 10 Pixel
  unter ihrem Mittelpunkt. Wer weiter unten steht, verdeckt, wer weiter oben steht. Eine Figur
  schaut zu Amigo (gespiegelt, wenn er links von ihr steht).
- [ ] AC-06 (always): Für jeden Sprite-Namen, den Meridian verwendet, liegt eine `.aseprite`-Datei
  unter `assets/sprites/`.
- [ ] AC-07 (event): Wenn das Spiel headless nach Meridian geht, läuft und zurückkehrt, dann tritt
  keine Panic auf (bestehender Smoke-Test bleibt grün).
- [ ] AC-08 (state, manual: braucht ein Fenster): Solange Meridian in einem Fenster läuft, sind
  Platz, Brunnen, Portal und Figuren als Pixel-Art zu sehen, Namen und Ansprech-Hinweis stehen
  lesbar über den Köpfen, und die Dialogbox bleibt lesbar.

## Technical notes

- Vorbild: `worlds/kabinett` (Kamera, Sortierung nach Fußlinie, Test-Helfer).
- Die Bewegung wandert aus `update` in eine tastaturfreie Funktion, damit Animation und
  Blickrichtung testbar sind.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Amigo in einer Kartenecke | Kamera bleibt in der Karte (AC-02) |
| Amigo steht oberhalb einer Figur | Die Figur verdeckt ihn (AC-05) |
| Dialog läuft | Amigo steht, die Welt bewegt sich nicht |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Alles wird mit Faktor 2 skaliert | Der Platz bleibt derselbe | Man sieht 20×11 statt 30×17 Felder; der Hub wirkt größer und leerer |
| Händlerin und Wächter sind umgefärbte Orins | Es gibt für sie noch keine Figurenblätter | Sehen als Platzhalter erkennbar gleich aus |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 |      | open   |        |
| AC-02 |      | open   |        |
| AC-03 |      | open   |        |
| AC-04 |      | open   |        |
| AC-05 |      | open   |        |
| AC-06 |      | open   |        |
| AC-07 |      | open   |        |
| AC-08 |      | open   |        |

## Decisions

- 2026-12-02: Ohne Rückfrage spezifiziert. Die Entscheidungen stehen als Annahmen oben.
