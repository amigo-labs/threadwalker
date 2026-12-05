---
status: todo
created: 2026-12-05
size: M
design: [threadwalker-spec.md Welt 12, drehbuch-umsetzung.md §2.1, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [inverse_meridian]
---

# Welt 12: Der Inverse Meridian (Lügen durchschauen, Orin vergeben)

## Context

Die Glaszeit (Welt 11) gibt die Glaserinnerung, die den Inversen Meridian entsperrt. Er gibt den
Inversen Faden, der das Archiv öffnet (`worlds.ron`).

Laut GDD ist der Inverse Meridian die Schattenkopie der Hub-Stadt: dieselben Straßen, aber die
Bewohner lügen. Das Erinnerungsknochen-Item aus dem Knochenhain lässt Lügen durchschauen. Nach dem
Drehbuch (§2.1) erfährt Amigo hier Orins volle Wahrheit und entscheidet durch eine Handlung, ob er
ihm vergibt: sich neben ihn setzen oder zur Tür gehen. Nach Scope-Plan §4 nutzt die Welt die Karte
von Meridian wieder (Kern „Iso-Tilemap + Dialog“).

## Scope

### In scope

- Die Stadt aus `assets/levels/inverse_meridian.amigo` (Ebenen wie Meridian, Kachelblatt
  `meridian/tiles` dunkel getönt); Entities `player_spawn`, fünf Bewohner (`haendler`, `wirtin`,
  `waechter`, `dieb`, `bettler`, je mit Eigenschaft `zeigt` = a/b/c), drei `truhe` (Eigenschaft
  `name` = a/b/c, genau eine mit `echt` = ja), `orin`, `bank`, `tuer`.
- Ansprechen, Truhe öffnen, Orins Wahrheit, die Entscheidung.

### Out of scope

- Echos aus Meridian (verschonter Dieb wird Verbündeter); Velas Thron; längere Dialogbäume.

## Acceptance criteria

- [ ] AC-01 (event): Wenn das Spiel den Inversen Meridian betritt, dann steht Amigo auf
  `player_spawn`; die Stadt ist dunkel getönt.
- [ ] AC-02 (always): Amigo läuft mit 5 Feldern pro Sekunde; feste Ebenen halten ihn auf.
- [ ] AC-03 (event): Wenn Aktion in höchstens 1,5 Feldern Abstand zu einem Bewohner gedrückt wird,
  dann zeigt das Spiel seine Aussage: in welcher Truhe (a westlich, b nördlich, c östlich) der
  Schlüssel liege. Wer nicht die echte Truhe nennt, lügt.
- [ ] AC-04 (state): Solange Amigo das Knochenmark (`bone_marrow`) trägt, steht bei der Aussage
  eines Lügners, dass die Knochen summen.
- [ ] AC-05 (event): Wenn Aktion in höchstens 1,5 Feldern Abstand zu einer Truhe gedrückt wird,
  dann: echte Truhe → Amigo hat den Schlüssel; falsche → eine Falle schickt ihn zurück auf
  `player_spawn`, der Fehlerzähler steigt um 1, eine Meldung sagt es.
- [ ] AC-06 (event): Wenn Amigo mit dem Schlüssel Orin anspricht, dann erzählt Orin seine volle
  Wahrheit, `orin_full_truth` wird gesetzt, und die Entscheidung ist offen. Ohne Schlüssel bittet
  Orin, erst wiederzukommen.
- [ ] AC-07 (event): Wenn bei offener Entscheidung Aktion auf dem Feld der Bank gedrückt wird, dann
  wird `orin_forgiven` gesetzt; betritt Amigo stattdessen das Feld der Tür, wird
  `orin_not_forgiven` gesetzt. Nach 3 Sekunden mit einer Zeile dazu ist die Welt abgeschlossen.
  Nur die erste Entscheidung zählt.
- [ ] AC-08 (always): Sterne nach Fehlern: 0 → 3, 1 → 2, mehr → 1.
- [ ] AC-09 (event): Wenn der Inverse Meridian zum ersten Mal abgeschlossen wird, dann kommt einmal
  der Inverse Faden (`inverse_thread`) ins Inventar und `inverse_meridian_complete` wird gesetzt,
  was das Archiv entsperrt.
- [ ] AC-10 (always): In der ausgelieferten Stadt nennen drei Bewohner die echte Truhe und zwei
  verschiedene falsche; die Mehrheit führt also zur richtigen.
- [ ] AC-11 (always): Ein Referenzspieler, der nur Tasten drückt (alle befragen, der Mehrheit
  folgen, Orin anhören, sich setzen), schließt fehlerfrei mit 3 Sternen ab.
- [ ] AC-12 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [ ] AC-13 (always): Die Level-Datei ist gültig, die Welt meldet dem Editor Level und
  Entity-Typen; ein Level ohne einen der Bewohner, ohne drei Truhen, ohne genau eine echte Truhe,
  ohne `orin`, `bank`, `tuer` oder feste Ebene wird mit Grund abgelehnt.
- [ ] AC-14 (always): Das Spiel zeichnet die Stadt aus `meridian/tiles`, Bewohner und Orin mit den
  Figuren aus Meridian (getönt), Truhen und Bank als Sprites (Rechtecke, wenn sie fehlen); HUD:
  Schlüssel, Fehler; Aussagen und Orins Worte in einem Kasten.
- [ ] AC-15 (always): Mindestens 2000 Ticks Update und Draw laufen headless ohne Panic; Bessi wird
  gezeichnet.
- [ ] AC-16 (state, manual: braucht ein Fenster): Die Stadt wirkt wie Meridian, nur falsch; wer
  gerade spricht, ist klar.

## Technical notes

- Kamera wie Meridian; Figuren-Sprites `meridian/haendlerin`, `meridian/waechter`, `meridian/orin`,
  mit Tönung unterschieden.
- Tasten: WASD laufen, Space/E sprechen/öffnen/setzen.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Zweimal dieselbe falsche Truhe | jedes Mal ein Fehler |
| Echte Truhe ein zweites Mal | geschieht nichts |
| Tür vor Orins Wahrheit | geschieht nichts |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Das Knochenmark ist der „Erinnerungsknochen“ des GDD | Es ist das Item, das der Knochenhain im Spiel gibt | — |
| Ohne Knochenmark hilft die Mehrheit | Die Kette verlangt das Knochenmark nicht zum Betreten | Der Hinweis wird beiläufig |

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
