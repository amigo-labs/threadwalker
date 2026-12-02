---
status: todo
created: 2026-12-02
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [meer]
---

# Meer: Level aus einer `.amigo`-Datei (ADR-003)

## Context

Dritte Welt nach Kabinett und Sporenwolke. Die Kanalstadt des Meeres (32×18 Felder: Wasser, Stege,
verborgene Stege, Häuser, zwei Laternen, Start, Koralle) und die drei Wachen-Routen stehen bisher
als `MAP` und `GUARD_ROUTES` im Rust-Code. Sie wandern in `assets/levels/meer.amigo`. Neu gegenüber
den ersten beiden Welten: Die Routen der Wachen sind **Pfade** des Level-Formats, im Editor mit dem
Pfad-Werkzeug zu ziehen. Die Regeln (`meer.md`) bleiben unverändert.

## Scope

### In scope

- `assets/levels/meer.amigo` mit den Ebenen `wasser`, `stege`, `verborgen`, `haeuser`, den Entities
  `player_spawn`, `laterne`, `koralle` und je Wache einem Pfad `wache_<n>`.
- Ein Kachelblatt `meer/tiles` (zehn Felder) für Spiel und Editor; die Einzel-Sprites für Wasser,
  Stege, Geistersteg und Dach entfallen. Laternen, Koralle, Wache und Steg-Schatten bleiben eigene
  Sprites.
- Die Welt entsteht aus einem geladenen Level; `MAP` und `GUARD_ROUTES` entfallen. Laden von der
  Platte, Neuladen im Betrieb und Meldung an den Editor wie in der Sporenwolke.

### Out of scope

- Änderungen am Level oder an den Regeln; Logik in die Engine ziehen.

## Acceptance criteria

- [ ] AC-01 (always): `assets/levels/meer.amigo` ist ein gültiges Level der Engine: 32×18 Felder zu
  32 Pixeln, Ebenen `wasser`, `stege`, `verborgen`, `haeuser`, genau ein `player_spawn`, genau eine
  `koralle`, zwei `laterne`, drei geschlossene Pfade `wache_1` bis `wache_3`, Metadatum `tileset` =
  `meer/tiles`.
- [ ] AC-02 (always): Die Welt aus der Datei gleicht der bisherigen: jedes Feld hat dieselbe Art
  wie in der früheren Karte (Start auf (2, 15), Koralle auf (2, 2), Laternen auf (24, 3) und
  (5, 15)), und die drei Wachen laufen dieselben Routen wie zuvor ((6,7)↔(27,7), (27,10)↔(6,10),
  (18,6)↔(18,11)).
- [ ] AC-03 (always): Das Spiel zeichnet Wasser, Stege, aufgedeckte verborgene Stege und Dächer aus
  dem Kachelblatt `meer/tiles`; welches Wasser- und Stegbild wo liegt, bestimmen die Ebenen
  `wasser` und `stege`. Fehlt das Kachelblatt, zeichnet es Rechtecke wie bisher.
- [ ] AC-04 (event): Wenn ein Level ohne `player_spawn`, ohne `koralle`, mit falscher Feldgröße,
  ohne die Ebene `stege` oder mit einem Wachen-Pfad aus weniger als zwei Punkten geladen wird, dann
  lehnt das Spiel es mit einer Meldung ab, die den Grund nennt, und behält die bisherige Welt.
- [ ] AC-05 (event): Wenn das Spiel das Meer betritt und die Datei auf der Platte liegt, dann baut
  es die Welt aus dieser Datei; sonst aus der eingebetteten Fassung. Wenn sich die Datei im Betrieb
  ändert, dann baut das Spiel die Welt neu.
- [ ] AC-06 (always): Alle bisherigen Tests des Meeres bleiben grün (`meer.md`, Smoke-Test),
  insbesondere „das Level verlangt und erlaubt den Faden-Blick“ und der ungesehene Durchlauf.
- [ ] AC-07 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` im Meer
  läuft, öffnet F9 `meer.amigo` und zeigt Karte, Kachelblatt und die Pfade der Wachen.

## Technical notes

- Vorbild: `SporenwolkeWorld::from_level`.
- Kachel-Nummern: 1–4 Wasser (Ebene `wasser`), 5–8 Steg (Ebene `stege`), 9 Geistersteg (Ebene
  `verborgen`), 10 Dach (Ebene `haeuser`).
- Art eines Feldes, in dieser Reihenfolge: äußerer Ring → Wand (als offenes Wasser gezeichnet);
  `haeuser` ≠ 0 → Wand; Feld einer `laterne` bzw. der `koralle` → Laterne/Koralle; `verborgen` ≠ 0
  → verborgener Steg; `stege` ≠ 0 → Steg; sonst Wasser.
- Pfadpunkte sind Pixel; eine Wache läuft die Punkte der Reihe nach ab und vom letzten zurück zum
  ersten. Wachen sind alle Pfade, deren Name mit `wache` beginnt, nach Namen sortiert.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Level ohne Wachen-Pfad | gültig, das Meer hat dann keine Wachen |
| Laterne oder Koralle ohne Steg darunter | Feld ist trotzdem begehbar, gezeichnet mit dem ersten Stegbild |
| Kachel-Nummer außerhalb des Bereichs einer Ebene | erstes Bild der Ebene |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Der äußere Ring bleibt per Regel Wand | So war die Karte; ein Level ohne Rand soll Amigo nicht aus der Karte laufen lassen | Der Rand lässt sich im Editor nicht begehbar machen |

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

## Decisions

- 2026-12-02: Auf „Editor Lücken schließen, dann weiter“ der Nutzerin bzw. des Nutzers; Reihenfolge
  Meer, Meridian, Kippfels, Rostgarten.
- 2026-12-02: Die Level-Datei wurde einmalig aus `MAP` und `GUARD_ROUTES` erzeugt (Wegwerf-Test).
