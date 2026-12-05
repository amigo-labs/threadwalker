---
status: implemented
created: 2026-12-05
size: S
design: [drehbuch-umsetzung.md §1.2, ../scripts/threadwalker-drehbuch.md Orin-Tagebuch #1–#7]
worlds: [kippfels, kabinett, amboss, frequenz, knochenhain, parlament, glaszeit]
---

# Orins Tagebuch: sieben Einträge über das Spiel verteilt

## Summary

> Completed: 2026-12-05

- Der Erstabschluss von Kippfels, Kabinett, Amboss, Frequenz, Knochenhain, Parlament und Glaszeit setzt `orin_journal_1` bis `orin_journal_7`, alte Spielstände bekommen die Flags beim nächsten Tick ohne neue Save-Version.
- Sieben Journal-Einträge „Orins Tagebuch #1–#7“ mit gekürzten Drehbuch-Texten.
- Journal-Overlay mit Auswahl per ↑/↓, rollender Liste und umbrochenem Text im Panel.

## Context

Die Drehbuch-Umsetzung §1.2 verteilt sieben Einträge aus Orins Tagebuch über die Welten 2, 4, 6,
8, 9, 10 und 11; das Drehbuch hat ihre Texte. Die Story-Flags `orin_journal_1` … `orin_journal_7`
sind registriert, aber nichts setzt sie, und das Journal kennt nur fünf Einträge aus dem Vertical
Slice. Das Journal-Overlay zeigt jeden Eintrag in einer Zeile ohne Umbruch und hat Platz für etwa
sechs Einträge.

## Scope

### In scope

- Die Flags beim Erstabschluss der Welten, auch nachträglich für Spielstände, in denen die Welt
  schon abgeschlossen ist.
- Sieben Journal-Einträge mit gekürzten Drehbuch-Texten.
- Journal-Overlay mit Auswahl (↑/↓) und umbrochenem Text des gewählten Eintrags.

### Out of scope

- Eintrag #4 als Audiobotschaft (bleibt Text, die offene Frage aus §1.2 bleibt offen).
- Einträge als Fundstücke in den Welten statt beim Abschluss; Übersetzung der Journal-Texte (sie
  sind wie die bisherigen Einträge deutsch im Code).

## Acceptance criteria

- [x] AC-01 (event): Wenn Kippfels, Kabinett, Amboss, Frequenz, Knochenhain, Parlament oder Glaszeit
  zum ersten Mal abgeschlossen wird, dann wird `orin_journal_1` … `orin_journal_7` (in dieser
  Reihenfolge) gesetzt.
- [x] AC-02 (always): Ein Spielstand, in dem eine dieser Welten schon abgeschlossen ist, bekommt
  den Flag beim nächsten Tick, ohne neue Spielstand-Version.
- [x] AC-03 (always): Das Journal hat sieben Einträge „Orins Tagebuch #1“ … „#7“, freigeschaltet
  durch die Flags, mit Texten nach dem Drehbuch.
- [x] AC-04 (always): Das Journal-Overlay listet die entdeckten Titel; ↑/↓ wählt einen, sein Text
  steht umbrochen darunter, nichts ragt aus dem Panel. Sind mehr Titel da als Platz, rollt die
  Liste mit der Auswahl.

## Technical notes

- Zuordnung als Tabelle in `game/src/player/amigo.rs`; `PlayerData::sync_orin_journal` ist
  idempotent und läuft in `record_world_completion` und in jedem Tick vor dem Journal-Abgleich.
- Die Auswahl (`journal_selected`) ist UI-Zustand, nicht im Spielstand.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Journal leer | Hinweis „Noch keine Einträge“ wie bisher, ↑/↓ tun nichts |
| Welt zum zweiten Mal abgeschlossen | Flag bleibt, kein doppelter Eintrag |

## Assumptions

| Annahme | Grund | Risiko |
| ------- | ----- | ------ |
| Einträge kommen beim Abschluss statt als Fundstück | Ein Fundstück je Welt bräuchte sieben Level-Änderungen; der Abschluss liegt im Drehbuch-Takt | gering |

## Open questions

- keine

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `orin_journal_entries_follow_world_completion` (game/tests/consistency.rs) | verified | 02a9aee |
| AC-02 | `orin_journal_flags_reach_old_saves` (game/tests/consistency.rs); im Fenster mit einem alten Spielstand (sieben Welten abgeschlossen, keine Flags) erschienen #1–#5 sofort | verified | 02a9aee |
| AC-03 | `orin_journal_entries_follow_world_completion`, `default_font_has_a_glyph_for_every_character_in_texts_and_data` (game/tests/consistency.rs) | verified | 02a9aee |
| AC-04 | `the_list_scrolls_with_the_selection`, `every_entry_fits_the_panel`, `the_overlay_lists_titles_and_shows_the_selected_text_inside_the_panel` (game/src/ui/journal_ui.rs), `the_journal_selection_follows_the_arrow_keys` (game/tests/smoke.rs); Fenster-Aufnahme `docs/art/fenster-1080p/journal_orin.png` | verified | 02a9aee |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
- 2026-12-05: Im Fenster schienen Texte von Loom und Welt durch das Overlay (die Engine zeichnet
  Schrift auf Ebene 100). Behoben im Spiel: Journal, Inventar und Hinweise zeichnen auf derselben
  Ebene (`overlays_cover_the_text_beneath_them`).
- 2026-12-05 (Abnahme): Die Zeilen des Overlays kommen aus `journal_lines`, damit Liste, Auswahl
  und Text ohne Schrift (headless) prüfbar sind.
