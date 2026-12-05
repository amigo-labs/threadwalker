---
status: todo
created: 2026-12-05
size: M
design: [threadwalker-spec.md Welt 11, drehbuch-umsetzung.md §2.2, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [glaszeit]
---

# Welt 11: Glaszeit (Rätsel mit drei Zeitebenen)

## Context

Das Parlament (Welt 10) gibt das Stimmsiegel, das die Glaszeit entsperrt. Die Glaszeit gibt die
Glaserinnerung, die den Inversen Meridian entsperrt (`worlds.ron`).

Laut GDD ist die Zeit hier kristallisiert; Amigo wechselt zwischen Vergangenheit, Gegenwart und
Zukunft, Räume und Hindernisse ändern sich, und was in der Vergangenheit gepflanzt wird, wächst in
der Gegenwart. Am Ende steht die Wahl aus dem Drehbuch (§2.2): Der Zeitkristall rettet entweder das
Kind aus dem Fischerdorf oder Lyras Klangwesen. Nach Scope-Plan §2 bekommt die Welt eine
Mechanik: Zeitebenen wechseln, um einen Raum zu durchqueren.

## Scope

### In scope

- Ein Raum aus `assets/levels/glaszeit.amigo` (15×8 Felder): Ebenen `boden`, `mauern` (fest in
  allen Zeiten), `vergangenheit`, `gegenwart`, `zukunft` (Hindernisse nur in dieser Zeit);
  Entities `player_spawn`, `samen`, `beet`, `kristall_kind`, `kristall_klang`, `bruecke`.
- Zeitwechsel, Samen aufheben und pflanzen, die Wahl am Zeitkristall.

### Out of scope

- Gespräche mit Bewohnern in jeder Zeit; „Sekunden“ als tragbare Gegenstände; das Tiefenwasser aus
  dem Meer als Schlüssel.

## Acceptance criteria

- [ ] AC-01 (event): Wenn das Spiel die Glaszeit betritt, dann steht Amigo auf `player_spawn` in der
  Gegenwart.
- [ ] AC-02 (always): Ein Feld hält Amigo auf, wenn es fest ist oder in der Ebene der aktuellen Zeit
  eine Kachel hat (Kollision der Engine); er läuft 4 Felder pro Sekunde.
- [ ] AC-03 (event): Wenn 1, 2 oder 3 gedrückt wird (Tab: der Reihe nach), dann wechselt die Zeit
  zu Vergangenheit, Gegenwart oder Zukunft, sofern Amigos Kasten in der neuen Zeit auf keinem
  Hindernis steht; sonst bleibt die Zeit, und eine Meldung sagt warum. Jeder gelungene Wechsel
  zählt.
- [ ] AC-04 (event): Wenn Amigo in der Vergangenheit das Feld des Samens betritt, dann trägt er
  ihn; in anderen Zeiten ist dort nichts.
- [ ] AC-05 (event): Wenn Amigo mit dem Samen in der Vergangenheit neben dem Beet Aktion drückt,
  dann ist er gepflanzt: In Gegenwart und Zukunft steht auf dem Feld von `bruecke` eine Baumbrücke,
  und das Feld ist dort frei.
- [ ] AC-06 (event): Wenn Amigo auf dem Feld eines Kristallsockels Aktion drückt, dann ist die Wahl
  getroffen: `glaszeit_saved_child` bzw. `glaszeit_saved_klangwesen`, dazu
  `vela_experiment_witnessed` und `vela_question_4`; eine Zeile sagt, was der Kristall rettet und
  was verloren geht. Nach 3 Sekunden ist die Welt abgeschlossen.
- [ ] AC-07 (always): Sterne nach Zeitwechseln bis zur Wahl: höchstens 8 → 3, höchstens 14 → 2,
  mehr → 1.
- [ ] AC-08 (event): Wenn die Glaszeit zum ersten Mal abgeschlossen wird, dann kommt einmal die
  Glaserinnerung (`glass_memory`) ins Inventar und `glaszeit_complete` wird gesetzt, was den Inversen
  Meridian entsperrt.
- [ ] AC-09 (always): Ein Referenzspieler, der nur Tasten drückt, löst den Raum mit höchstens 8
  Wechseln; ohne Zeitwechsel erreicht niemand die Sockel.
- [ ] AC-10 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [ ] AC-11 (always): Die Level-Datei ist gültig, die Welt meldet dem Editor Level und
  Entity-Typen; ein Level ohne eine der Entities, mit falscher Feldgröße oder ohne feste Ebene wird
  mit Grund abgelehnt.
- [ ] AC-12 (always): Das Spiel zeichnet Boden und Hindernisse der aktuellen Zeit aus
  `glaszeit/tiles` (Boden je Zeit anders), Samen, Beet, Brücke, Sockel und Amigo als Sprites
  (Rechtecke, wenn sie fehlen); HUD: Zeit, Wechsel, getragener Samen.
- [ ] AC-13 (always): Mindestens 2000 Ticks Update und Draw mit Tasten laufen headless ohne Panic;
  Bessi wird gezeichnet.
- [ ] AC-14 (state, manual: braucht ein Fenster): Die drei Zeiten sind auf einen Blick zu
  unterscheiden; was in welcher Zeit im Weg ist, ist zu sehen.

## Technical notes

- Raum ohne Kamera: links oben bei (0, 7) im Entwurfsbereich.
- Kachel-Nummern: 1 Boden (die Welt wählt das Bild je Zeit: Bilder 0–2), 4 Mauer, 5 Wasser,
  6 Hecke, 7 verschlossene Tür, 8 Geröll, 9 Kluft; Bild 9 Baumbrücke, Bild 10 Beet.
- Tasten: WASD laufen, 1/2/3 oder Tab Zeit, Space/E Aktion.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Wechsel, während Amigo halb auf einem Hindernis der Zielzeit stünde | wird verweigert |
| Aktion am Beet ohne Samen oder nicht in der Vergangenheit | geschieht nichts |
| Beide Sockel nacheinander | nur die erste Wahl zählt |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Der Spieler wählt am Kristall selbst | Drehbuch §2.2, offene Frage; eine Handlung statt eines Menüs wie bei Orin | — |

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

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
