---
status: todo
created: 2026-12-03
size: M
design: [../adrs/003-spiellogik-aus-der-engine.md, feste-ebenen.md]
worlds: [kabinett, sporenwolke, meer, meridian, kippfels, rostgarten]
---

# Weitere Ebenen: Was im Editor dazukommt, erscheint im Spiel (ADR-003)

## Context

Jede Welt zeichnet die Ebenen ihres Levels, die sie beim Namen kennt (`boden`, `moebel`, `fels` …).
Eine weitere Ebene in der Level-Datei wird übergangen: Seit `feste-ebenen.md` kann sie zwar
blockieren, zu sehen ist sie nicht. Die Engine kann jetzt im Editor Ebenen anlegen und eine
Level-Ebene aus dem Kachelblatt zeichnen (Engine-Spec `editor-layers`). Diese Spec lässt die sechs
Welten mit Karte alle Ebenen zeichnen, die sie nicht selbst kennen.

## Scope

### In scope

- Jede Welt merkt sich beim Laden die Ebenen, deren Namen sie nicht kennt, und zeichnet sie mit
  `DrawContext::draw_level_layer` der Engine aus dem Kachelblatt der Welt.
- Reihenfolge: über dem Boden der Welt, unter Gegenständen und Figuren; untereinander in der
  Reihenfolge der Datei.

### Out of scope

- Licht des Kabinetts, Faden-Blick des Meeres und andere Effekte der Welt auf weiteren Ebenen: sie
  werden immer voll gezeichnet.
- Weitere Ebenen über den Figuren (Dächer, unter denen man durchläuft).
- Ein eigenes Kachelblatt je Ebene.

## Acceptance criteria

- [ ] AC-01 (always): Eine Ebene der Level-Datei, deren Namen die Welt nicht kennt, zeichnet das
  Spiel in Kabinett, Sporenwolke, Meer, Meridian, Kippfels und Rostgarten: Kachel `n` als `n`-tes
  Bild des Kachelblatts der Welt, an der Stelle ihres Feldes.
- [ ] AC-02 (always): Das Spiel zeichnet weitere Ebenen nach dem Boden der Welt und vor Figuren und
  Gegenständen.
- [ ] AC-03 (always): Mit den ausgelieferten Level-Dateien (keine weiteren Ebenen) zeichnet jede
  Welt genau dasselbe wie zuvor; alle bisherigen Tests bleiben grün.
- [ ] AC-04 (always): Eine ausgeblendete weitere Ebene (`visible: false`) zeichnet das Spiel nicht.
- [ ] AC-05 (event): Wenn im Rostgarten nach einer Niederlage neu gestartet wird, dann bleiben die
  weiteren Ebenen erhalten.
- [ ] AC-06 (state, manual: braucht ein Fenster): Solange das Spiel mit `--features editor` läuft,
  lässt sich im Editor eine Ebene anlegen, bemalen und als fest kennzeichnen; nach dem Speichern
  ist sie im weiterlaufenden Spiel zu sehen und blockiert.

## Technical notes

- Gemeinsame Helfer in `game/src/worlds/mod.rs`: `extra_layers(level, known)` und
  `draw_extra_layers(ctx, layers, tile, tileset, cam_x, cam_y)`.
- Bekannte Namen: Kabinett `boden`, `moebel`; Sporenwolke `boden`, `pilze`, `sperren`; Meer
  `wasser`, `stege`, `verborgen`, `haeuser`; Meridian `pflaster`, `mauer`, `dach`; Kippfels `fels`,
  `dornen`; Rostgarten `boden`, `pfad`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Kachel-Nummer jenseits des Kachelblatts | wird nicht gezeichnet |
| Kachelblatt nicht geladen | weitere Ebenen werden nicht gezeichnet (kein Rechteck-Rückfall) |
| Weitere Ebene ist fest | blockiert wie in `feste-ebenen.md` und ist jetzt zu sehen |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Weitere Ebenen liegen unter den Figuren | Passt für Zäune, Teppiche, Zierde; mehr gibt die Reihenfolge einer Datei nicht her | Dächer zum Darunterlaufen brauchen eine spätere Erweiterung |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `weitere_ebenen_an_unknown_layer_is_drawn_above_the_ground_below_the_figures` in allen sechs Welten (game/src/worlds/<welt>/mod.rs) | built |        |
| AC-02 | `weitere_ebenen_an_unknown_layer_is_drawn_above_the_ground_below_the_figures` in allen sechs Welten (game/src/worlds/<welt>/mod.rs): die Kachel folgt auf den Boden ihres Feldes, danach kommen weitere Einträge | built |        |
| AC-03 | volle Gates: 175 Unit-Tests, 53 Konsistenz, 12 Smoke | built |        |
| AC-04 | `weitere_ebenen_an_unknown_layer_is_drawn_above_the_ground_below_the_figures` in allen sechs Welten (game/src/worlds/<welt>/mod.rs), letzter Abschnitt | built |        |
| AC-05 | `weitere_ebenen_ac05_a_retry_keeps_the_extra_layers` (game/src/worlds/rostgarten/mod.rs) | built |        |
| AC-06 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-03: In Meridian im Editor die Ebene `zaun` angelegt, drei Mauerkacheln gemalt, „Solid“ angekreuzt, Strg+S, F9. Im weiterlaufenden Spiel ist der Zaun zu sehen, und Amigo bleibt von unten kommend davor stehen. Aufnahmen `docs/art/fenster-1080p/weitere_ebenen_editor.png`, `weitere_ebenen_spiel.png`. Die Level-Datei danach zurückgesetzt; nur in Meridian von Hand geprüft, echter Monitor nicht | built |        |

## Decisions

- 2026-12-03: Auf „Mach weiter“ der Nutzerin bzw. des Nutzers zum Vorschlag „die Engine zeichnet
  Level-Ebenen, der Editor legt Ebenen an“.
- 2026-12-03 (spec-build): Die neuen Tests waren vor dem Umbau rot (das Feld fehlte).
- 2026-12-03 (spec-build): Der Test sucht sich ein Feld des Kachelblatts, das im Bild liegt; im
  Kippfels liegt Fels nur am Bildrand, dort sucht er in der Bodenreihe.
