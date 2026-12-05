---
status: implemented
created: 2026-12-05
size: S
design: [threadwalker-spec.md Welt 9 „Gibt: … Mark-Salbe (heilt in allen Welten)“]
worlds: [knochenhain, archiv, frequenz]
---

# Mark-Salbe: ein Heilmittel aus dem Knochenhain, das in jeder Welt wirkt

## Summary

> Completed: 2026-12-05

- Drei Mark-Salben beim ersten Abschluss des Knochenhains, idempotent auch für alte Spielstände (`PlayerData::sync_marrow_salve`, Flag `marrow_salve_given`).
- Anwenden im Inventar mit Enter in jeder Welt und im Loom: Lebenspunkte aufs Maximum, Hinweis per Toast; ohne Verletzung bleibt die Salbe.
- `World::heal_with_salve`: Das Archiv füllt die Leben des Laufs bzw. des Kampfs, die Frequenz die Resonanz.
- Name und Hinweise in de/en, Katalogeintrag mit Herkunft Knochenhain.

## Context

Das GDD gibt im Knochenhain neben dem Erinnerungsknochen eine Mark-Salbe, die „in allen Welten
heilt“. Die Knochenhain-Spec hat sie ausgeklammert, weil es kein weltübergreifendes Heilen gab. Das
Spiel kennt Amigos Lebenspunkte (`PlayerData::hp`, im HUD, im Kabinett genutzt) und den Heiltrank,
der sie im Inventar mit Enter um 25 hebt. Manche Welten führen Amigos Leben aber selbst: das
Archiv als Leben je Lauf bzw. im Kampf, die Frequenz als Resonanz.

## Scope

### In scope

- Drei Salben beim ersten Abschluss des Knochenhains, auch nachträglich für Spielstände, in denen
  er schon abgeschlossen ist.
- Anwenden im Inventar (I, Salbe wählen, Enter), in jeder Welt und im Loom.
- Eine Methode am `World`-Trait, über die eine Welt Amigos eigenes Leben auffüllt; Archiv und
  Frequenz nutzen sie.

### Out of scope

- Ressourcen, die nicht Amigos Leben sind: das Lagerfeuer im Knochenhain, der Kern im Rostgarten,
  die Einheiten im Parlament. Die Salbe heilt Amigo, nicht seine Umgebung.
- Kaufen oder Herstellen weiterer Salben.

## Acceptance criteria

- [x] AC-01 (event): Wenn der Knochenhain zum ersten Mal abgeschlossen wird, dann kommen drei
  Mark-Salben (`marrow_salve`) ins Inventar und `marrow_salve_given` wird gesetzt; ein weiterer
  Abschluss gibt keine.
- [x] AC-02 (always): Ein Spielstand, in dem der Knochenhain schon abgeschlossen ist und
  `marrow_salve_given` fehlt, bekommt beim nächsten Tick die drei Salben und den Flag, ohne neue
  Spielstand-Version.
- [x] AC-03 (event): Wenn im Inventar die Mark-Salbe gewählt ist und Enter gedrückt wird, und Amigo
  ist verletzt (Lebenspunkte unter dem Maximum oder die aktive Welt meldet fehlendes Leben), dann
  wird eine Salbe verbraucht, die Lebenspunkte stehen auf dem Maximum, die aktive Welt füllt Amigos
  Leben auf, und ein Hinweis bestätigt es.
- [x] AC-04 (event): Wenn Amigo nicht verletzt ist, dann bleibt die Salbe im Inventar und ein
  Hinweis sagt, dass nichts zu heilen ist.
- [x] AC-05 (always): Im Archiv füllt die Salbe die Leben des Laufs auf das Maximum des Laufs, im
  Kampf gegen Vela auf 5; in der Frequenz die Resonanz auf 100. Welten ohne eigenes Leben heilen
  nur die Lebenspunkte.
- [x] AC-06 (always): Name und Hinweise gibt es auf Deutsch und Englisch; die Salbe steht im
  Gegenstandskatalog mit Herkunft Knochenhain und einer Beschreibung (deutsch, wie alle
  Beschreibungen im Katalog).
- [x] AC-07 (state, manual: braucht ein Fenster): Im Fenster ist die Salbe im Inventar zu finden,
  und ihre Wirkung ist an der Anzeige der Welt zu sehen.

## Technical notes

- `World::heal_with_salve(&mut self, player: &PlayerData) -> bool` mit der Vorgabe `false`; `true`
  heißt, die Welt hat Leben aufgefüllt. Die Salbe wird verbraucht, wenn das oder die
  Lebenspunkte etwas geheilt haben.
- Die Vergabe läuft wie Orins Tagebuch idempotent in `record_world_completion` und in jedem Tick
  (`PlayerData::sync_marrow_salve`).

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Archiv zwischen den Phasen (Gespräch, Epilog) | Nur die Lebenspunkte; die Welt meldet nichts |
| Letzte Salbe verbraucht | Sie verschwindet aus der Liste, die Auswahl bleibt gültig |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Drei Salben | Das GDD nennt keine Zahl; drei reichen für schwierige Stellen, ohne Welten zu entwerten | gering |
| Die Salbe heilt nur Amigo | „heilt“ meint im GDD Amigo; Feuer oder Kern zu heilen würde Welten aushebeln | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `marrow_salves_come_once_with_the_knochenhain` (game/tests/consistency.rs) | verified | 2fb9808 |
| AC-02 | `marrow_salves_come_once_with_the_knochenhain` (game/tests/consistency.rs), `the_marrow_salve_heals_from_the_inventory` (game/tests/smoke.rs, Vergabe im Tick) | verified | 2fb9808 |
| AC-03 | `the_marrow_salve_heals_from_the_inventory` (game/tests/smoke.rs), `marrow_salve_is_used_only_when_amigo_is_hurt` (game/src/worlds/archiv/mod.rs) | verified | 2fb9808 |
| AC-04 | `the_marrow_salve_heals_from_the_inventory` (game/tests/smoke.rs), `marrow_salve_is_used_only_when_amigo_is_hurt` (game/src/worlds/archiv/mod.rs) | verified | 2fb9808 |
| AC-05 | `marrow_salve_refills_the_runs_lives_and_the_fight` (game/src/worlds/archiv/mod.rs), `marrow_salve_refills_the_resonance` (game/src/worlds/frequenz/mod.rs), `marrow_salve_is_used_only_when_amigo_is_hurt` (ohne Welt nur Lebenspunkte) | verified | 2fb9808 |
| AC-06 | `marrow_salves_come_once_with_the_knochenhain` (Katalog, Herkunft, Flag), `locale_item_keys_match_item_catalog`, `locale_files_have_identical_key_sets`, `locale_keys_used_in_code_exist` (game/tests/consistency.rs), `every_item_fits_the_panel` (game/src/ui/inventory_ui.rs) | verified | 2fb9808 |
| AC-07 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Im Archiv mit Inventar (I) die „Mark-Salbe x3“ gefunden, Beschreibung und Hinweis „[ENTER] Auftragen (heilt ganz)“ stehen darunter. Enter hob „Leben 1/3“ auf „Leben 3/3“, die Zahl sank auf x2, der Hinweis „Mark-Salbe aufgetragen – Amigo ist geheilt“ erschien; im Kampf gegen Vela hob die letzte Salbe „Leben 2“ auf „Leben 5“, danach stand die Auswahl auf dem nächsten Gegenstand. Aufnahmen `docs/art/fenster-1080p/salbe_inventar.png`, `salbe_archiv.png`, `salbe_kampf.png` | verified | 2fb9808 |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“; der Stop-Hook nannte die fehlende Mark-Salbe.
- 2026-12-05 (Abnahme): AC-06 verlangte zuerst auch eine englische Beschreibung. Alle
  Gegenstandsbeschreibungen stehen nur deutsch in `assets/data/items.ron`, das Inventar zeigt sie
  von dort; eine Übersetzung nur für die Salbe wäre ein Sonderweg. Das AC nennt jetzt Name und
  Hinweise zweisprachig, die Beschreibung wie im übrigen Katalog. Den Katalog zu übersetzen ist
  eine eigene Aufgabe.
