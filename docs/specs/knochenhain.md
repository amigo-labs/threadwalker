---
status: todo
created: 2026-12-05
size: L
design: [threadwalker-spec.md Welt 9, scope-vertical-slice-plan.md §2 §4 §6, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [knochenhain]
---

# Welt 9: Knochenhain (Survival mit Tag und Nacht)

## Context

Die Frequenz (Welt 8) gibt den Rhythmus-Splitter, der den Knochenhain auf dem Loom entsperrt. Der
Knochenhain ist noch der „Coming soon“-Platzhalter. Er gibt das Knochenmark, das das Parlament
entsperrt (`worlds.ron`).

Laut GDD ist der Knochenhain ein Wald aus Knochenbäumen, die an gelöschte Welten erinnern. Tagsüber
sammelt Amigo Knochenholz und baut sein Lager aus, nachts greifen die „wilden“ Bäume mit ihren
Wurzeln an. Ziel ist der Ur-Baum. Nach Scope-Plan §2 (breadth-first) bekommt die Welt genau diese
eine Mechanik: tagsüber vorbereiten, nachts das Lagerfeuer halten. Die Karte liegt von Anfang an in
einer Level-Datei (ADR-003), die Wurzelwege sind Pfade des Level-Formats.

Die Nutzerin bzw. der Nutzer hat am 2026-12-05 „mach das Spiel fertig“ gesagt. Offene Punkte
stehen als begründete Annahmen unten.

Begriffe:

- **Tag** / **Nacht**: die zwei Phasen. Es gibt drei Nächte; nach der dritten öffnet sich der Weg
  zum Ur-Baum.
- **Lagerfeuer**: ein festes Feld in der Mitte des Lagers mit 10 Glut. Erlischt es, beginnt die
  Nacht von vorn.
- **Wurzel**: ein Gegner, der nachts am Anfang eines Wurzelwegs erscheint und ihm bis zum Feuer
  folgt.
- **Barrikade**: ein Knochenzaun auf einem Feld eines Wurzelwegs, den Wurzeln erst durchnagen
  müssen.

## Scope

### In scope

- Eine Karte in `assets/levels/knochenhain.amigo` (30×17 Felder zu 32 Pixeln): Ebenen `boden`,
  `pfad` (Zierde), `knochen` (fest), `sperre` (Dornen vor dem Ur-Baum); Entities `player_spawn`,
  `lager`, `urbaum`; Pfade `wurzel_*`.
- Tag: Holz hacken, Barrikaden bauen, die Nacht rufen. Nacht: Wurzeln erschlagen, Feuer halten.
- Drei Nächte, danach öffnet sich die Sperre; der Ur-Baum schließt die Welt ab.
- Sprites als `.aseprite`, Texte in Deutsch und Englisch, Bessi ist dabei.

### Out of scope

- Hunger, Durst, Kälte; ein Inventar über Holz hinaus; Gegner außer Wurzeln.
- Die Mark-Salbe, die in allen Welten heilt (GDD) — braucht ein weltübergreifendes Heilsystem.

## Acceptance criteria

- [ ] AC-01 (event): Wenn das Spiel den Knochenhain betritt, dann beginnt Tag 1 mit Amigo auf dem
  Feld von `player_spawn`, 0 Holz und einem Feuer mit 10 Glut.
- [ ] AC-02 (always): Amigo läuft mit 4 Feldern pro Sekunde; Knochenbäume, das Feuer und die Sperre
  halten ihn auf (Kachel-Kollision der Engine).
- [ ] AC-03 (event): Wenn am Tag Aktion gedrückt wird und ein Knochenbaum auf einem der acht Felder
  um Amigo steht, dann gibt es 1 Holz (2 mit der Eisenblüte aus dem Amboss); danach ruht Hacken
  0,3 Sekunden.
- [ ] AC-04 (event): Wenn Bauen gedrückt wird und ein freies Feld eines Wurzelwegs (nicht Anfang,
  nicht Ende) höchstens 1,5 Felder entfernt liegt und Amigo 3 Holz hat, dann steht dort eine
  Barrikade mit 8 Haltbarkeit, und das Holz sinkt um 3. Sonst geschieht nichts.
- [ ] AC-05 (event): Wenn der Tag 45 Sekunden alt ist oder am Tag „Nacht rufen“ gedrückt wird, dann
  beginnt die Nacht mit 10 Glut.
- [ ] AC-06 (state): Solange die ersten 30 Sekunden einer Nacht laufen, erscheint am Anfang jedes
  Wurzelwegs eine Wurzel, sobald die vorige dort 6 (Nacht 1), 4,5 (Nacht 2) oder 3 Sekunden
  (Nacht 3) her ist; die erste sofort.
- [ ] AC-07 (state): Eine Wurzel folgt ihrem Weg mit 1,25 Feldern pro Sekunde. Liegt das nächste
  Feld ihres Wegs unter einer Barrikade, bleibt sie stehen, und die Barrikade verliert 1 Haltbarkeit
  pro Sekunde, gleich wie viele Wurzeln davor warten; bei 0 verschwindet sie.
- [ ] AC-08 (state): Solange eine Wurzel am Ende ihres Wegs steht, verliert das Feuer 1 Glut pro
  Sekunde.
- [ ] AC-09 (event): Wenn nachts Aktion gedrückt wird, dann verschwindet die nächste Wurzel, deren
  Mitte höchstens 36 Pixel von Amigos Mitte entfernt ist; danach ruht der Schlag 0,4 Sekunden.
  Nachts hackt Aktion kein Holz.
- [ ] AC-10 (event): Wenn das Feuer auf 0 fällt, dann beginnt dieselbe Nacht von vorn: alle Wurzeln
  verschwinden, das Feuer hat 10 Glut, Barrikaden und Holz bleiben, der Zähler der erloschenen Feuer
  steigt um 1, und eine Meldung sagt es.
- [ ] AC-11 (event): Wenn eine Nacht 40 Sekunden alt ist, dann verdorren alle Wurzeln und der
  nächste Tag beginnt; nach der dritten Nacht öffnet sich stattdessen die Sperre und bleibt offen.
- [ ] AC-12 (event): Wenn Amigo bei offener Sperre das Feld des Ur-Baums erreicht, dann ist die
  Welt abgeschlossen; Sterne nach erloschenen Feuern: 0 → 3, 1–2 → 2, mehr → 1.
- [ ] AC-13 (event): Wenn der Knochenhain zum ersten Mal abgeschlossen wird, dann kommt einmal
  Knochenmark (`bone_marrow`) ins Inventar und `knochenhain_complete` wird gesetzt, was das Parlament
  entsperrt; zusätzlich wird `vela_question_3` gesetzt. Bei Wiederholung gibt es kein zweites
  Knochenmark.
- [ ] AC-14 (always): Ein Referenzspieler, der nur Tasten drückt (tags hacken und je zwei
  Barrikaden auf zwei Wegen bauen, nachts Wurzeln am Feuer erschlagen), übersteht alle drei Nächte,
  ohne dass das Feuer erlischt, und schließt mit 3 Sternen ab. Ein Spieler, der nichts tut, verliert
  das Feuer in Nacht 1.
- [ ] AC-15 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [ ] AC-16 (always): Die Level-Datei ist gültig (Editor und Spiel), die Welt meldet dem Editor ihr
  Level und ihre Entity-Typen, eine geänderte Datei baut die Welt neu; ein Level ohne `lager`,
  `urbaum`, `player_spawn`, feste Ebene oder Wurzelweg wird mit Grund abgelehnt.
- [ ] AC-17 (always): Das Spiel zeichnet Boden, Knochenbäume und Sperre aus `knochenhain/tiles`,
  Feuer, Barrikaden, Wurzeln, Ur-Baum und Amigo als Sprites (Rechtecke, wenn sie fehlen), nachts
  mit dunkler Tönung; HUD in den Rand: Tag/Nacht mit Restzeit, Holz, Glut.
- [ ] AC-18 (always): Mindestens 3000 Ticks Update und Draw mit Bewegung und Tasten laufen headless
  ohne Panic; Bessi wird neben Amigo gezeichnet.
- [ ] AC-19 (state, manual: braucht ein Fenster): Tag und Nacht sind auf einen Blick zu
  unterscheiden, Wurzeln und Barrikaden sind gut zu sehen, das Feuer wirkt bedroht.

## Technical notes

- Vorbild: `MeerWorld` (Kamera, Pfade, `from_level`), Kachel-Kollision mit `move_box`.
- Tasten: WASD bewegen, Space/E Aktion, B bauen, N Nacht rufen, Escape Loom. Space betritt die Welt
  aus dem Loom: Aktion wirkt erst nach einem Loslassen (Gotcha `look_armed`).
- Kachel-Nummern im Kachelblatt: 1–3 Boden, 4 Knochenbaum, 5 Dornensperre, 6 Wurzelpfad.
- Die Wege enden auf einem Nachbarfeld des Feuers.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Zwei Wurzelwege kreuzen sich | eine Barrikade auf dem Kreuzungsfeld hält beide auf |
| Bauen auf einem Feld mit Barrikade | geschieht nichts |
| Nacht rufen während der Nacht | geschieht nichts |
| Amigo steht bei Abschluss noch auf einer Wurzel | Abschluss gewinnt |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Erlischt das Feuer, beginnt die Nacht neu statt Game Over | Scope-Plan §6: Frust-Spitzen abfedern, wie die Laterne im Meer | Weniger Spannung |
| Barrikaden halten nur Wurzeln, nicht Amigo | Amigo soll nie hinter eigenen Zäunen festsitzen | — |
| Die Eisenblüte verdoppelt das Holz | Das GDD verlangt Ambosstahl für Werkzeug; die Eisenblüte ist das Amboss-Item des Spiels | Kein Item-Zwang, nur ein Vorteil |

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
| AC-13 |      | open   |        |
| AC-14 |      | open   |        |
| AC-15 |      | open   |        |
| AC-16 |      | open   |        |
| AC-17 |      | open   |        |
| AC-18 |      | open   |        |
| AC-19 |      | open   |        |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers; Reihenfolge der Item-Kette
  aus `worlds.ron`.
