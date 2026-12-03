---
status: todo
created: 2026-12-03
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, kabinett-level-daten.md]
worlds: [kabinett, sporenwolke, meer, meridian, kippfels]
---

# Feste Ebenen: Das Level sagt, was blockiert (ADR-003)

## Context

Seit den Level-Umzügen (`<welt>-level-daten.md`) liegen die Karten in `.amigo`-Dateien, aber welche
Ebene eine Wand ist, steht weiter als Ebenen-Name im Rust-Code (`moebel`, `pilze`, `mauer`, `dach`,
`fels`, `haeuser`). Die Engine kennt jetzt einen Schalter je Ebene, „fest“ (Engine-ADR-0015, Spec
`solid-layers` dort): Er steht in der Level-Datei, der Editor zeigt ihn als Häkchen, und
`LoadedLevel::is_solid` beantwortet die Frage für ein Feld. Diese Spec stellt die fünf Welten mit
Wänden darauf um.

## Scope

### In scope

- Die Level-Dateien kennzeichnen ihre Wand-Ebenen als fest: Kabinett `moebel`, Sporenwolke `pilze`,
  Meridian `mauer` und `dach`, Kippfels `fels`, Meer `haeuser`.
- Die fünf Welten lesen „fest“ aus dem Level (`is_solid`) statt aus einem Ebenen-Namen.
- Die Regeln der Welten bleiben unverändert; mit den ausgelieferten Dateien ist jedes Feld so fest
  wie zuvor.

### Out of scope

- Besondere Felder der Welten (Dornen, Wasser, dunkle Felder, Geröll, Ausgang, Grundriss von
  Brunnen und Portal): bleiben Sache der Welt.
- Ebenen, die eine Welt nicht kennt, zu zeichnen. Der Editor kann noch keine Ebene anlegen; eine von
  Hand ergänzte feste Ebene blockiert, wird aber nicht gezeichnet. Folgt mit dem Zeichnen der Level
  aus der Engine.
- Rostgarten (hat keine Wände), Amboss und Frequenz (haben keine Karte).

## Acceptance criteria

- [ ] AC-01 (always): In den Level-Dateien sind genau diese Ebenen als fest gekennzeichnet:
  Kabinett `moebel`; Sporenwolke `pilze`; Meridian `mauer`, `dach`; Kippfels `fels`; Meer `haeuser`;
  Rostgarten keine.
- [ ] AC-02 (always): Mit den ausgelieferten Level-Dateien ist in jeder der fünf Welten jedes Feld
  genauso fest wie vor der Umstellung (die Vergleiche mit den früheren Karten aus den
  `<welt>-level-daten`-Specs bleiben grün).
- [ ] AC-03 (always): In Kabinett, Sporenwolke, Meridian und Kippfels ist ein Feld Wand bzw. Fels,
  wenn irgendeine feste Ebene dort eine Kachel hat, gleich wie die Ebene heißt. Im Meer ist ein
  solches Feld ein Haus (Wand); der äußere Ring bleibt Wand.
- [ ] AC-04 (always): Eine Ebene, die nicht als fest gekennzeichnet ist, blockiert nicht, auch wenn
  sie `moebel`, `pilze`, `mauer`, `dach`, `fels` oder `haeuser` heißt.
- [ ] AC-05 (event): Wenn in Kabinett, Sporenwolke, Meridian oder Kippfels ein Level ohne feste
  Ebene geladen wird, dann lehnt das Spiel es mit einer Meldung ab, die das nennt, und behält die
  bisherige Welt. Das Meer nimmt ein solches Level an (es hat dann keine Häuser).
- [ ] AC-06 (always): Alle übrigen Tests der fünf Welten bleiben grün.
- [ ] AC-07 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` läuft,
  zeigt der Editor bei der gewählten Ebene das Häkchen „Solid“ passend zur Datei; nimmt man es in
  Meridian bei `dach` weg und speichert, läuft Amigo im weiterlaufenden Spiel über Orins Haus,
  während die Stadtmauer fest bleibt.

## Technical notes

- Engine: `LoadedLevel::is_solid`, `solid_grid`, `has_solid_layers`; im Level `solid: true` an der
  Ebene.
- Die Ebenen-Namen bleiben im Code, wo eine Welt aus ihnen **Bilder** wählt (Bodenbild, Felsbild,
  Mauerbild); fehlt eine solche Ebene, gilt das erste Bild der Gruppe.
- Damit ändern sich die Ablehnungsgründe der älteren Specs: „ohne die Ebene `moebel` / `pilze` /
  `mauer` / `fels`“ wird zu „ohne feste Ebene“.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Bodenebene als fest gekennzeichnet | jedes Feld mit Bodenkachel ist Wand; das Level ist dann kaum spielbar, aber gültig |
| Feste Kachel unter Start, Ausgang, Nest, Kristall | wie bisher Sache der jeweiligen Welt (Erreichbarkeit prüfen deren Tests nur für die ausgelieferte Datei) |
| Meridian: feste Kachel auf einer Ebene, die die Welt nicht zeichnet | blockiert, gezeichnet wird Pflaster |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Vier Welten verlangen mindestens eine feste Ebene | Ein Kippfels ohne Fels oder ein Kabinett ohne Wände ist kein Level, sondern eine vergessene Kennzeichnung (etwa eine Datei von vor dieser Umstellung) | Ein bewusst wandloses Testlevel wird abgelehnt |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `level_files_flag_exactly_their_wall_layers_as_solid` (game/tests/consistency.rs) | built |        |
| AC-02 | die Vergleiche mit den früheren Karten: `level_ac02_…` in Sporenwolke, Meer, Meridian, Kippfels, `level_ac03_world_from_the_file_matches_the_former_map` im Kabinett (game/src/worlds/<welt>/mod.rs) | built |        |
| AC-03 | `feste_ebenen_ac03_ac04_the_flag_decides_not_the_layer_name` in allen fünf Welten (game/src/worlds/<welt>/mod.rs) | built |        |
| AC-04 | `feste_ebenen_ac03_ac04_the_flag_decides_not_the_layer_name` in allen fünf Welten (game/src/worlds/<welt>/mod.rs) | built |        |
| AC-05 | `feste_ebenen_ac05_a_level_without_a_solid_layer_is_rejected` (Kabinett, Sporenwolke, Meridian, Kippfels), `feste_ebenen_ac05_the_sea_accepts_a_level_without_houses` (Meer), dazu die `level_ac0x_unusable_levels_…`-Tests (game/src/worlds/<welt>/mod.rs) | built |        |
| AC-06 | volle Gates: 168 Unit-Tests, 53 Konsistenz, 12 Smoke | built |        |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-03: In Meridian zeigt der Editor `mauer [solid]` und `dach [solid]`; Häkchen bei `dach` weggenommen, Strg+S, F9: Amigo läuft im weiterlaufenden Spiel über Orins Haus, die Stadtmauer hält. Im Kabinett das Häkchen bei `moebel` weggenommen: Das Spiel meldet „Level nicht übernommen (keine feste Ebene …)“ und behält die Welt. Aufnahmen `docs/art/fenster-1080p/feste_ebenen_editor.png`, `feste_ebenen_spiel.png`. Beide Dateien danach zurückgesetzt; echter Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-03: Auf „Ja, mach weiter“ der Nutzerin bzw. des Nutzers zum Vorschlag „Kollisionsdaten ins
  Level-Format, damit ‚fest‘ im Editor einstellbar wird“.
- 2026-12-03: Eine weltübergreifende Spec statt fünf Revisionen, weil die Änderung in allen Welten
  dieselbe ist; sie ersetzt in den `<welt>-level-daten`-Specs den Ablehnungsgrund „Ebene fehlt“.
- 2026-12-03 (spec-build): Die zehn neuen Tests waren vor dem Umbau rot.
- 2026-12-03 (Fenster-Prüfung): AC-07 nannte zuerst das Kabinett („ohne Häkchen bei `moebel` läuft
  Amigo durch die Möbel“). Das widersprach AC-05: Ohne feste Ebene lehnt das Kabinett das Level ab.
  AC-07 nennt jetzt Meridian, wo `mauer` fest bleibt, wenn `dach` es nicht mehr ist.
- 2026-12-03 (spec-build): Die älteren Tests „umbenannte Wand-Ebene wird abgelehnt“ prüfen jetzt
  „Kennzeichen entfernt wird abgelehnt“; eine umbenannte feste Ebene bleibt eine Wand.
