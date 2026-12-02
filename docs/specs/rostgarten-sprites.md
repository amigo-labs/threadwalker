---
status: todo
created: 2026-12-02
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 3, threadwalker-spec.md Welt 3]
worlds: [rostgarten]
---

# Rostgarten mit 32-Pixel-Feldern, Sprites und kleinerer Karte (ADR-002, Schritt 3)

## Context

Der Rostgarten (Welt 3, Tower Defense) ist seit M1 gebaut: ein Gitter von 27×12 Feldern zu 16
Pixeln, Rechtecke. Mit 32-Pixel-Feldern wäre das Gitter 864×384 Pixel groß und passte nicht mehr
ins Bild (640×360). Ein Tower Defense, bei dem man den Pfad nicht ganz sieht, spielt sich schlecht.

Beim Kippfels stand dieselbe Frage; dort fiel am 2026-12-02 die Entscheidung für den einheitlichen
Maßstab und ein neues, kleineres Level. Der Rostgarten folgt dieser Entscheidung ohne neue
Rückfrage („Mach Meridian und Rostgarten noch“): **32-Pixel-Felder, Gitter 19×9, derselbe
S-förmige Pfad mit drei Bahnen, das ganze Gitter im Bild.**

Die Regeln (Türme bauen, benachbarte Türme verbinden, drei Wellen, Kern, Sterne, Bessi-Intro,
Neustart) bleiben. Neu sind Maße, Karte und Darstellung.

## Scope

### In scope

- Feldgröße 32 Pixel, Gitter 19×9 (608×288 Pixel), mittig unter den HUD-Zeilen.
- Pfad: Bahn in Reihe 1 nach rechts, Reihe 4 nach links, Reihe 7 nach rechts zum Kern; zwischen
  den Bahnen je zwei Reihen Baufelder.
- Reichweite und Tempo in Feldern unverändert.
- Geladene Sprites für Baufeld, Pfad, Kern, Turm (verbunden anders), Creep und Amigo, mit
  Rechtecken als Rückfall.
- Eine Eingabe-Struktur ohne Tastatur (`step`) und ein Referenzspieler als Lösbarkeitstest.

### Out of scope

- Neue Türme, Gegner oder Wellen; Änderungen an Kosten, Schaden oder Belohnung.
- Handgezeichnete Grafiken: Die Sprites sind erzeugte Platzhalter.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel zeichnet den Rostgarten mit Feldern von 32×32 Pixeln. Das Gitter
  ist 19 Felder breit und 9 hoch und liegt vollständig im Bild, ohne die HUD-Zeilen oben und den
  Steuerungshinweis unten zu überdecken.
- [ ] AC-02 (always): Der Pfad ist zusammenhängend (jedes Feld grenzt an das nächste), beginnt am
  linken Rand, endet am Kern und hat drei waagerechte Bahnen. Kein Pfadfeld ist bebaubar.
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
  Amigo ist 64 Pixel hoch und steht neben dem Kern. Ein Creep wechselt alle 8 Ticks zwischen zwei
  Bildern.
- [ ] AC-08 (always): Für jeden Sprite-Namen, den der Rostgarten verwendet, liegt eine
  `.aseprite`-Datei unter `assets/sprites/`.
- [ ] AC-09 (event): Wenn das Spiel headless in den Rostgarten geht und läuft, dann tritt keine
  Panic auf (bestehender Smoke-Test bleibt grün).
- [ ] AC-10 (state, manual: braucht ein Fenster): Solange der Rostgarten in einem Fenster läuft,
  sind Gitter, Türme, Creeps und Kern als Pixel-Art zu sehen, der Bau-Cursor ist klar erkennbar,
  und Intro und Texte bleiben lesbar.
- [ ] AC-11 (state, manual: Spielgefühl): Solange jemand den Rostgarten spielt, ist er mit der
  kleineren Karte weder trivial noch unfair.

## Technical notes

- Der alte Pfad war 72 Felder lang, der neue ist 52. Das Tempo in Feldern bleibt, also bleibt die
  Zeit, die ein Creep in der Reichweite eines Turms verbringt, gleich; die Gesamtzeit auf dem Pfad
  sinkt von rund 44 auf 32 Sekunden (Welle 1).
- Vorbild für Sprites und Tests: `worlds/kabinett`, `worlds/kippfels`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Bau-Cursor am Gitterrand | bleibt im Gitter |
| Turm in der obersten Reihe | sein Kopf ragt in den HUD-Streifen, bleibt aber sichtbar |
| Niederlage | Hinweis zum Neustart steht im unteren Rand, nicht auf dem Gitter |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Gitter 19×9 statt 27×12 | Passt mit 32-Pixel-Feldern ganz ins Bild | Kürzerer Pfad, weniger Bauplatz; AC-04 und AC-11 prüfen die Balance |
| Werte in Feldern unverändert | Kleinste Änderung an der Balance | Ob die alte Balance gut war, hat nie jemand geprüft (M2-Playtest offen) |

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

## Decisions

- 2026-12-02: Ohne Rückfrage spezifiziert, in Analogie zur Kippfels-Entscheidung (siehe Context).
