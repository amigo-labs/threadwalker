---
status: implemented
created: 2026-12-05
size: S
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md Welt 3 und Welt 4, sprites-kacheln-rostgarten-kabinett-meridian.md]
worlds: [rostgarten, kabinett]
---

# Bessere Figuren und Objekte für Rostgarten und Kabinett

## Context

Nach den Kacheln (`sprites-kacheln-rostgarten-kabinett-meridian.md`) sind die Objekte auf
diesen Kacheln am schwächsten: Im Rostgarten sind Creeps rote Kugeln, der Kern ein einfacher
Baum und die Türme flache Säulen; im Kabinett sind die Erinnerungen violette Kästen mit gelben
Punkten. Die Sprites werden mit `docs/art/generator/objekte.py` neu erzeugt; der Code der Welten
bleibt. Meridian-Figuren, Brunnen und Portal sind schon ausgearbeitet; der Arm-Schnitt des
Kabinetts ist Licht und bleibt.

## Scope

### In scope

- `rostgarten/creep` (2 Bilder, Animation `lauf`), `rostgarten/kern`, `rostgarten/turm`,
  `rostgarten/turm_verbunden`.
- `kabinett/erinnerung` (2 Bilder, Animation `zucken`).

### Out of scope

- Meridian-Figuren, Brunnen, Portal, `kabinett/schnitt`.
- Neue Bilder oder Animationen, die der Code nicht schon abspielt.

## Acceptance criteria

- [x] AC-01 (always): Jede neu erzeugte Datei behält Namen, Bildgröße und Bildzahl; Creep und
  Erinnerung behalten ihre Animation (`lauf` bzw. `zucken`).
- [x] AC-02 (always): Alle fünf Sprites haben in jedem Bild einen dunklen Umriss (mindestens 85 %
  der deckenden Randpixel dunkel) und mindestens 12 Farben.
- [x] AC-03 (always): Der verbundene Turm ist sichtbar heller als der freie (mittlere Helligkeit
  der deckenden Pixel mindestens 0,03 höher).
- [x] AC-04 (always): Die zwei Bilder von Creep und Erinnerung unterscheiden sich (je höchstens
  90 % gleiche Pixel), damit Laufen und Zucken zu sehen sind.
- [x] AC-05 (always): Der Generator erzeugt bei erneutem Lauf dieselben Pixel.
- [x] AC-06 (state, manual: braucht ein Fenster): Im Fenster heben sich Creeps, Türme, Kern und
  Erinnerungen klar vom Boden ab, freie und verbundene Türme sind zu unterscheiden;
  Vorher-/Nachher-Aufnahmen.

## Technical notes

- `pixel.py` (`Writer.save` kann jetzt Animationen setzen), Tests lesen mit `load_aseprite`.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Turm ragt 8, Kern 16 Pixel ins Feld darüber | Fuß sitzt unten im Bild, wie bisher |
| Erinnerung im Halbdunkel (Kabinett tönt nach Licht) | Augen bleiben die hellsten Pixel |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Größe S | fünf Sprites, ein Generator, vier Tests | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `world_objects_keep_size_and_animation` (game/tests/consistency.rs) | verified | a494272 |
| AC-02 | `world_objects_have_outlines_and_shading` (game/tests/consistency.rs) | verified | a494272 |
| AC-03 | `linked_tower_is_brighter` (game/tests/consistency.rs) | verified | a494272 |
| AC-04 | `creep_and_memory_frames_differ` (game/tests/consistency.rs) | verified | a494272 |
| AC-05 | `docs/art/generator/objekte.py` (feste Seeds); Abnahme 2026-12-05: erneuter Lauf, danach `git status` sauber | verified | a494272 |
| AC-06 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Rostgarten – Creeps als rostige Käfer-Automaten mit Fühlern und Beinen heben sich klar vom dunklen Pfad ab; freie Türme mit dunklem Kristall, verbundene mit hellblau leuchtendem Kristall und Funken, deutlich zu unterscheiden; der Kern ist ein Baum mit grün glühendem Herz neben Amigo. Kabinett – Erinnerungen als violette Geister mit Augen und Fransen, im Halbdunkel gut zu sehen. Vorher: `rostgarten_sprites_welle.png`, `rostgarten_sprites_kern.png`, `kabinett_sprites.png`; nachher: `rostgarten_objekte_neu.png`, `rostgarten_kern_neu.png`, `kabinett_erinnerung_neu.png`; manual: Claude (Abnahme) checked die Aufnahmen und eine eigene Fensteraufnahme mit einem freien neben zwei verbundenen Türmen (`rostgarten_turm_frei_verbunden.png`): freier Turm mit dunkelblauem Kristall, verbundene hellblau mit Funken, alle Objekte heben sich vom Boden ab, 2026-12-05 | verified | a494272 |

## Summary

> Completed: 2026-12-05

- `docs/art/generator/objekte.py` erzeugt Creep (rostiger Käfer-Automat, Animation `lauf`), Kern (Baum mit grün glühendem Herz), freien und verbundenen Turm (dunkler bzw. leuchtender Kristall) und Erinnerung (violetter Geist mit Augen, Animation `zucken`) neu.
- Namen, Bildgrößen, Bildzahlen und Animationen bleiben; der Code der Welten ist unverändert.
- Vier Tests in `game/tests/consistency.rs` sichern Größe, Umriss und Farbzahl, den helleren verbundenen Turm und die unterschiedlichen Animationsbilder.

## Decisions

- 2026-12-05: Fortsetzung von „Bessere Sprites erzeugen“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: AC-01 und AC-03 halten schon die alten Dateien (Leitplanken); rot vor dem Erzeugen waren AC-02 (alter Creep: 6 Farben) und AC-04 (Creep-Bilder 94 % gleich).
- 2026-12-05: `Mcp.tool` nimmt den Werkzeugnamen jetzt als `tool_name`, weil `tag.add` selbst ein Argument `name` hat.
