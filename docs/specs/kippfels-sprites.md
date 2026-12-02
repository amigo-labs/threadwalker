---
status: todo
created: 2026-12-02
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 3, threadwalker-spec.md Welt 2]
worlds: [kippfels]
---

# Kippfels mit 32-Pixel-Feldern, Sprites und flacherem Level (ADR-002, Schritt 3)

## Context

Der Kippfels (Welt 2, Schwerkraft-Platformer) ist seit M1 gebaut: 12-Pixel-Felder, ein Level von
60×22 Feldern, Rechtecke. Die Mechanik lebt davon, dass man Boden- und Deckendornen gleichzeitig
sieht, bevor man die Schwerkraft umkehrt. ADR-002 legt 32-Pixel-Felder und 64-Pixel-Figuren fest;
damit wäre das alte Level 704 Pixel hoch bei 360 Pixeln Bildhöhe.

Die Nutzerin bzw. der Nutzer hat am 2026-12-02 anhand von drei Vorschaubildern
(16-Pixel-Felder mit 32-Pixel-Figur / flacheres neues Level / senkrecht scrollende Kamera)
entschieden: **32-Pixel-Felder, Amigo 64 Pixel hoch, Level neu und nur 11 Felder hoch.** Boden und
Decke bleiben so im Bild, der Maßstab passt zu den anderen Welten.

Für den Kippfels gibt es keine frühere Feature-Spec. Die Regeln (Umkehren, Dornen, Wegpunkt,
Faden-Anker mit Mementos, Kristall, Sterne nach Toden, Rewind) bleiben; neu sind Maße, Level und
Darstellung.

## Scope

### In scope

- Feldgröße 32 Pixel, Karte 60×11 Felder, Kollisionsbox passend zur 64-Pixel-Figur.
- Dieselbe Hindernisfolge wie bisher (zwei Bodendornenfelder, zwei Deckendornenfelder, zwei
  schwebende Plattformen, Wegpunkt, drei Anker, Kristall), in die neue Höhe übertragen.
- Geladene Sprites für Hintergrund, Fels, Dornen, Wegpunkt, Kristall, Anker und Amigo, mit
  Rechtecken als Rückfall.
- Eine Eingabe-Struktur ohne Tastatur (`step`) und ein Referenzspieler als Lösbarkeitstest.

### Out of scope

- Neue Mechaniken, weitere Levelabschnitte.
- Handgezeichnete Grafiken: Die Sprites sind erzeugte Platzhalter.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel zeichnet den Kippfels mit Feldern von 32×32 Pixeln. Die Karte ist 60
  Felder breit und 11 hoch (1920×352 Pixel) und steht senkrecht mittig im Bild, sodass Boden und
  Decke gleichzeitig zu sehen sind.
- [ ] AC-02 (always): Die Kamera folgt Amigo waagerecht und zeigt nie etwas links oder rechts
  außerhalb der Karte.
- [ ] AC-03 (always): Amigos Kollisionsbox ist 18 Pixel breit und 60 hoch. Er passt durch jeden
  Durchgang von zwei Feldern Höhe und kann nie in ein festes Feld geraten, auch nicht am Faden.
- [ ] AC-04 (event): Wenn Amigos Box den sichtbaren Teil eines Dornenfelds berührt, dann stirbt er
  und beginnt am letzten Wegpunkt. Bodendornen füllen die unteren 24 Pixel ihres Felds,
  Deckendornen die oberen 24.
- [ ] AC-05 (event): Wenn ein Referenzspieler nach rechts läuft und an vier festen Stellen die
  Schwerkraft umkehrt, dann erreicht er ohne Tod den Kristall, und das Spiel schließt die Welt mit
  3 Sternen ab.
- [ ] AC-06 (event): Wenn der Spieler in Reichweite (5 Felder) eines Faden-Ankers die Faden-Taste
  drückt, dann zieht ihn der Faden zum Anker. Jeder der drei Anker ist vom Boden oder von der Decke
  aus erreichbar, und sein Memento zählt genau einmal.
- [ ] AC-07 (always): Sind die Sprites des Kippfels geladen, zeichnet das Spiel damit Hintergrund,
  Fels, Dornen (an der Decke gespiegelt), Wegpunkt, Kristall, Anker (in Reichweite heller) und
  Amigo. Fehlt ein Sprite, zeichnet es an derselben Stelle farbige Rechtecke, statt nichts zu
  zeichnen.
- [ ] AC-08 (state): Solange Amigo am Boden oder an der Decke läuft, spielt seine Lauf-Animation;
  steht er, die Stand-Animation; in der Luft die Sprung-Pose. Läuft er nach links, ist er
  gespiegelt. Zeigt die Schwerkraft nach oben, steht er kopfüber: Das Sprite ist senkrecht
  gespiegelt und liegt mit den Füßen an der Oberkante der Box.
- [ ] AC-09 (always): Für jeden Sprite-Namen, den der Kippfels verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`.
- [ ] AC-10 (event): Wenn das Spiel headless in den Kippfels geht und läuft, umkehrt und
  zurückspult, dann tritt keine Panic auf (bestehender Smoke-Test bleibt grün).
- [ ] AC-11 (state, manual: braucht ein Fenster): Solange der Kippfels in einem Fenster läuft, sind
  Fels, Dornen, Anker und Amigo als Pixel-Art zu sehen, Boden und Decke gleichzeitig im Bild, und
  die Texte bleiben lesbar.
- [ ] AC-12 (state, manual: Spielgefühl): Solange jemand den Kippfels spielt, fühlen sich Laufen
  und Umkehren mit den neuen Maßen gut an (Lauftempo 5 Felder pro Sekunde, Fallzeit zwischen Boden
  und Decke knapp eine Sekunde).

## Technical notes

- Fallstrecke zwischen Boden und Decke: 9 Felder minus Körperhöhe = 228 Pixel, praktisch gleich der
  alten (229). Schwerkraft (900) und Höchstfall (320) bleiben deshalb in Pixeln unverändert.
- Lauftempo 160 px/s (5 Felder/s; vorher 110 px/s bei 12-Pixel-Feldern). Faden: Reichweite 160,
  Zug 400 px/s.
- Vorbild für Sprites und Tests: `worlds/kabinett`, `worlds/sporenwolke`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Umkehren unter einer Plattform | Amigo stößt an die Unterseite und läuft dort weiter, er bleibt nicht stecken |
| Faden würde durch Fels ziehen | Der Faden löst sich an Ort und Stelle (AC-03) |
| Rewind über einen Tod hinweg | Position, Schwerkraft und Sammelstand kommen aus dem Snapshot wie bisher |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Hindernisse bleiben in denselben Spalten | Das Level soll dieselbe Welt bleiben, nur flacher | Bei 32 Pixeln sind die Abstände in Pixeln größer, das Tempo gleicht es aus (AC-12) |
| Box 18×60 statt der vollen 64 | Zwei Felder hohe Gänge bleiben passierbar | Das Haar ragt 4 Pixel über die Box |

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
| AC-09 |      | open   |        |
| AC-10 |      | open   |        |
| AC-11 |      | open   |        |
| AC-12 |      | open   |        |

## Decisions

- 2026-12-02: Variante B aus drei Vorschaubildern gewählt (siehe Context). Die Vorschaubilder
  liegen in `docs/art/kippfels-varianten/`.
