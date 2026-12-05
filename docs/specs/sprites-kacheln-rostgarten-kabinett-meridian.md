---
status: todo
created: 2026-12-05
size: M
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Meridian, Welt 3 und Welt 4, sprites-glaszeit-archiv.md]
worlds: [meridian, rostgarten, kabinett, inverser-meridian]
---

# Bessere Kacheln für Rostgarten, Kabinett und Meridian

## Context

Nach Glaszeit, Archiv, Kippfels und Frequenz (`sprites-glaszeit-archiv.md`,
`sprites-kippfels-frequenz.md`) sind die Kachelblätter der drei Welten mit Karte, die am
häufigsten im Bild sind, noch flach: Der Rostgarten hat einfarbige Erde, das Kabinett glatte
Bretter, der Meridian gleichförmiges Pflaster. Der Inverse Meridian zeichnet dasselbe Blatt
getönt. Die Kachelblätter werden mit einem Generator unter `docs/art/generator/` neu erzeugt;
Figuren, Level und Code der Welten bleiben.

## Scope

### In scope

- `rostgarten/tiles`: Boden 0–3 (verrostete Erde, zwei mit Gras), Pfad 4–5.
- `kabinett/tiles`: Dielen 0–3, Schrankwand 4, Ausgang zu 5, Ausgang offen 6.
- `meridian/tiles`: Pflaster 0–2, Stadtmauer 3–4 (zwei Varianten, der Rand wechselt sie), Dach 5.

### Out of scope

- Figuren und Objekte dieser Welten (Türme, Creeps, Erinnerungen, Händlerin, …): eigene Spec.
- Neue Kachel-Arten; jede Kachel behält ihre Bedeutung und Nummer.

## Acceptance criteria

- [ ] AC-01 (always): Jedes der drei Kachelblätter behält Namen, Bildgröße (32 × 32) und
  Bildzahl (Rostgarten 6, Kabinett 7, Meridian 6).
- [ ] AC-02 (always): Alle Boden-, Pfad-, Dielen- und Pflasterkacheln (Rostgarten 0–5,
  Kabinett 0–3, Meridian 0–2) haben Struktur: mindestens 8 Farben, keine Farbe deckt mehr als
  60 %.
- [ ] AC-03 (always): Der Pfad des Rostgartens hebt sich vom Boden ab: Seine mittlere
  Helligkeit liegt mindestens 0,05 unter der des Bodens.
- [ ] AC-04 (always): Der offene Ausgang des Kabinetts ist deutlich heller als der geschlossene
  (mittlere Helligkeit mindestens 0,1 höher).
- [ ] AC-05 (always): Mauern und Dach des Meridians sind von seinem Pflaster zu unterscheiden:
  Die mittlere Farbe von Mauer (3, 4) und Dach (5) weicht je mindestens 0,1 (Helligkeit oder
  Farbabstand, RGB 0–1) vom mittleren Pflaster ab.
- [ ] AC-06 (always): Der Generator `docs/art/generator/kacheln.py` erzeugt bei erneutem Lauf
  dieselben Pixel.
- [ ] AC-07 (state, manual: braucht ein Fenster): Im Fenster wirken Rostgarten, Kabinett,
  Meridian und Inverser Meridian mit den neuen Kacheln stimmig; Wege, Wände und Ausgänge sind
  klar zu erkennen, Figuren heben sich vom Boden ab; Vorher-/Nachher-Aufnahmen.

## Technical notes

- Wie in `sprites-glaszeit-archiv.md`: `pixel.py` für Rauschen und Schattierung; Tests lesen
  die Dateien mit `load_aseprite`.
- Bodenkacheln liegen nahtlos nebeneinander; Rauschen ohne harte Kanten am Rand.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Inverser Meridian tönt das Blatt | Mauer und Dach bleiben auch getönt vom Pflaster unterscheidbar (Sichtprüfung) |
| Viele gleiche Kacheln nebeneinander | Die Varianten wechseln die Welten schon heute; kein auffälliges Muster |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Diese drei Blätter vor den Figuren | sie füllen den größten Teil des Bildes | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `world_tile_sheets_keep_their_size` (game/tests/consistency.rs) | built |        |
| AC-02 | `world_floor_tiles_have_texture` (game/tests/consistency.rs) | built |        |
| AC-03 | `rostgarten_path_stands_out` (game/tests/consistency.rs) | built |        |
| AC-04 | `kabinett_open_exit_is_brighter` (game/tests/consistency.rs) | built |        |
| AC-05 | `meridian_walls_and_roof_differ_from_cobbles` (game/tests/consistency.rs) | built |        |
| AC-06 | `docs/art/generator/kacheln.py` (feste Seeds); zweiter Lauf: gleiche Prüfsummen der drei Dateien | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Meridian – ruhiges warmgraues Pflaster, Händlerin und Amigo heben sich ab, Brunnen klar; erster Versuch hatte eine helle Randmauer, auf der die HUD-Schrift kaum lesbar war, jetzt dunkle Quadermauer wie vorher. Rostgarten – rostbraune Erde mit Gras und Schrauben, der dunkle Schotterpfad ist klar als Creep-Weg zu sehen, Cursor gut sichtbar. Kabinett – Dielen mit Fugen und Nägeln, Schrankwand mit Messinggriffen, Nebel unverändert. Inverser Meridian – getöntes Pflaster und Mauer bleiben unterscheidbar, Figuren gut lesbar. Vorher: `meridian_level_spiel.png`, `rostgarten_level_spiel.png`, `kabinett_level_spiel.png`, `inverser_meridian.png`; nachher: `meridian_kacheln_neu.png`, `rostgarten_kacheln_neu.png`, `kabinett_kacheln_neu.png`, `inverser_meridian_kacheln_neu.png` | built |        |

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: AC-03 bis AC-05 halten schon die alten Kacheln; sie sind Leitplanken, damit die neuen Wege, Ausgänge und Mauern nicht im Boden verschwinden. Rot vor dem Erzeugen war AC-02 (alte Rostgarten-Erde: 8 Farben, eine deckt 79 %).
- 2026-12-05: Mauer 3 und 4 sind beide Stadtmauer, weil der Meridian am Rand zwischen ihnen wechselt; ein Fachwerk auf 4 hätte den Rand gescheckt.
