---
status: todo
created: 2026-12-05
size: L
design: [threadwalker-spec.md Welt 10, drehbuch-umsetzung.md §2.3, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [parlament]
---

# Welt 10: Das Parlament der Krähen (Taktik auf dem Raster)

## Context

Der Knochenhain (Welt 9) gibt das Knochenmark, das das Parlament auf dem Loom entsperrt. Das
Parlament gibt das Stimmsiegel, das die Glaszeit entsperrt (`worlds.ron`).

Laut GDD regieren Krähen in einem Parlament aus Nestern. Drei Fraktionen streiten: Rabenschwarze
(Militaristen), Dohlen (Diplomaten), Elstern (Händler). Amigo führt eine Krähen-Einheit im
taktischen Raster-Kampf; wen er unterstützt, bestimmt, welche Einheiten er bekommt. Nach dem
Drehbuch (§2.3) kehrt hier Sevra zurück. Nach Scope-Plan §2 bekommt die Welt eine Mechanik: eine
Runden-Schlacht auf einem Raster, vorher eine Fraktionswahl.

Begriffe:

- **Einheit**: eine Figur auf einem Feld mit Lebenspunkten (LP), Angriff, Reichweite und
  Bewegung. Eigene Einheiten: Späher, Sturmvogel, Bomber, Heilerin, Sevra. Gegner: Velas Schatten.
- **Zug**: Erst handelt jede eigene Einheit einmal (ziehen, dann angreifen, heilen oder warten),
  dann jeder Schatten.

## Scope

### In scope

- Fraktionswahl vor der Schlacht; sie bestimmt drei der vier eigenen Einheiten.
- Eine Schlacht auf einem 12×8-Raster aus `assets/levels/parlament.amigo` (Ebenen `boden`, `aeste`
  fest; Entities `kraehe` ×3, `sevra`, `schatten`).
- Steuerung mit Cursor; Gegner ziehen von selbst.
- Sieg gibt das Stimmsiegel; überlebt Sevra, wird sie Verbündete.

### Out of scope

- Zufall im Kampf, Gelände-Boni, Erfahrung und Stufen; mehrere Schlachten; die politische
  Geschichte zwischen den Fraktionen über eine Zeile hinaus.

## Acceptance criteria

- [ ] AC-01 (event): Wenn das Spiel das Parlament betritt, dann zeigt es die Fraktionswahl mit
  Rabenschwarzen, Dohlen und Elstern; W/S wählt, Aktion bestätigt erst nach einem Loslassen.
- [ ] AC-02 (event): Wenn eine Fraktion bestätigt wird, dann beginnt die Schlacht mit vier eigenen
  Einheiten auf den drei `kraehe`-Feldern und dem `sevra`-Feld: Rabenschwarze Sturmvogel,
  Sturmvogel, Späher; Dohlen Sturmvogel, Heilerin, Späher; Elstern Bomber, Bomber, Späher; dazu
  Sevra. Auf jedem `schatten`-Feld steht ein Schatten. Das Flag der Fraktion wird gesetzt
  (`parlament_raben` / `parlament_dohlen` / `parlament_elstern`).
- [ ] AC-03 (always): Werte (LP, Angriff, Bewegung, Reichweite): Späher 6/2/5/1, Sturmvogel
  10/5/3/1, Bomber 7/4/3/genau 2, Heilerin 7/1/4/1 und heilt 4, Sevra 9/4/4/1, Schatten 8/3/3/1.
  Schaden ist immer der Angriffswert; Heilung geht nicht über die vollen LP.
- [ ] AC-04 (always): Eine Einheit erreicht jedes Feld, zu dem ein Weg aus höchstens so vielen
  waagerechten und senkrechten Schritten führt, wie ihre Bewegung erlaubt, ohne feste Felder und
  ohne Felder mit Gegnern; sie endet nie auf einem besetzten Feld.
- [ ] AC-05 (event): Wenn im eigenen Zug Aktion auf einer eigenen Einheit, die noch nicht gehandelt
  hat, gedrückt wird, dann zeigt das Spiel ihre erreichbaren Felder; Aktion auf einem davon zieht
  sie dorthin, danach zeigt es die Ziele in Reichweite. Aktion auf einem Ziel greift an (bzw.
  heilt), Aktion auf der Einheit selbst wartet; beides beendet ihre Handlung. Zurück (X) nimmt den
  Zug zurück, solange sie nicht gehandelt hat.
- [ ] AC-06 (event): Wenn alle eigenen Einheiten gehandelt haben oder Enter gedrückt wird, dann
  ziehen die Schatten nacheinander: Jeder greift die schwächste eigene Einheit in Reichweite an;
  ist keine in Reichweite, zieht er auf dem kürzesten Weg zur nächsten und greift danach an, wenn
  er kann. Danach beginnt der nächste eigene Zug.
- [ ] AC-07 (event): Wenn eine Einheit auf 0 LP fällt, dann verschwindet sie.
- [ ] AC-08 (event): Wenn kein Schatten mehr steht, dann ist die Schlacht gewonnen; nach einer
  kurzen Meldung ist die Welt abgeschlossen. Sterne nach verlorenen Schlachten: 0 → 3, 1–2 → 2,
  mehr → 1.
- [ ] AC-09 (event): Wenn keine eigene Einheit mehr steht, dann beginnt dieselbe Schlacht mit
  derselben Fraktion von vorn, und der Zähler der verlorenen Schlachten steigt um 1.
- [ ] AC-10 (event): Wenn das Parlament zum ersten Mal abgeschlossen wird, dann kommt einmal das
  Stimmsiegel (`voting_seal`) ins Inventar und `parlament_complete` wird gesetzt, was die Glaszeit
  entsperrt. Steht Sevra beim Sieg noch, wird `sevra_allied` gesetzt.
- [ ] AC-11 (always): Für jede Fraktion gewinnt ein Referenzspieler, der nur Tasten drückt, die
  Schlacht ohne Niederlage. Wer nur Enter drückt, verliert.
- [ ] AC-12 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [ ] AC-13 (always): Die Level-Datei ist gültig (Editor und Spiel), die Welt meldet dem Editor ihr
  Level und ihre Entity-Typen; ein Level ohne drei `kraehe`, ohne `sevra`, ohne `schatten`, mit
  falscher Feldgröße oder ohne feste Ebene wird mit Grund abgelehnt.
- [ ] AC-14 (always): Das Spiel zeichnet das Raster aus `parlament/tiles`, die Einheiten als
  Sprites (Rechtecke, wenn sie fehlen) mit LP-Balken, erreichbare Felder blau, Ziele rot, den
  Cursor als Rahmen; Einheiten, die gehandelt haben, gedämpft; HUD in den Rand.
- [ ] AC-15 (always): Mindestens 3000 Ticks Update und Draw mit Tasten laufen headless ohne Panic;
  Bessi wird gezeichnet.
- [ ] AC-16 (state, manual: braucht ein Fenster): Wer am Zug ist, was eine Einheit kann und wohin
  sie darf, ist auf einen Blick zu sehen.

## Technical notes

- Raster ohne Kamera: 12×8 Felder zu 32 Pixeln, links oben bei (48, 7) im Entwurfsbereich.
- Tasten: Pfeile/WASD Cursor, Space/E Aktion, X oder Backspace zurück, Enter Zug beenden.
- Schatten handeln im Abstand von 20 Ticks, damit man zusehen kann.
- Kachel-Nummern: 1–2 Boden (Ast-Plattform), 3 Nest/Ast (fest).

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Aktion auf einer Einheit, die schon gehandelt hat | geschieht nichts |
| Bomber mit Gegner direkt daneben | kann ihn nicht angreifen (Reichweite genau 2) |
| Heilerin ohne verwundete Verbündete in Reichweite | kann nur warten oder angreifen |
| Schatten ohne Weg zu einer Einheit | bleibt stehen |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Kein Zufall im Kampf | Ein Referenzspieler soll beweisen, dass jede Fraktion gewinnen kann | Weniger Spannung |
| Sevra ist in jeder Fraktion dabei | Drehbuch §2.3: Sevra kehrt im Parlament zurück; ihr Überleben entscheidet die Allianz | — |
| Eine Niederlage startet die Schlacht neu | Scope-Plan §6 | — |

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

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
