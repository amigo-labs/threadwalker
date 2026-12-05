---
status: implemented
created: 2026-12-05
size: L
design: [threadwalker-spec.md Welt 10, drehbuch-umsetzung.md §2.3, scope-vertical-slice-plan.md §2 §4, ../adrs/003-spiellogik-aus-der-engine.md]
worlds: [parlament]
---

# Welt 10: Das Parlament der Krähen (Taktik auf dem Raster)

## Summary

> Completed: 2026-12-05

- Welt 10 als Runden-Taktik auf einem 12×8-Raster: Fraktionswahl (Rabenschwarze, Dohlen, Elstern) bestimmt drei Krähen-Einheiten, Sevra ist immer dabei.
- Cursor-Steuerung mit Ziehen, Angreifen, Heilen, Warten und Zurücknehmen; Velas Schatten ziehen von selbst gegen die schwächste Einheit.
- Niederlage startet die Schlacht neu; Sieg gibt Sterne nach Niederlagen, das Stimmsiegel und bei überlebender Sevra `sevra_allied`.
- Referenzspieler gewinnt mit jeder Fraktion ohne Niederlage; Level aus `assets/levels/parlament.amigo`.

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

- [x] AC-01 (event): Wenn das Spiel das Parlament betritt, dann zeigt es die Fraktionswahl mit
  Rabenschwarzen, Dohlen und Elstern; W/S wählt, Aktion bestätigt erst nach einem Loslassen.
- [x] AC-02 (event): Wenn eine Fraktion bestätigt wird, dann beginnt die Schlacht mit vier eigenen
  Einheiten auf den drei `kraehe`-Feldern und dem `sevra`-Feld: Rabenschwarze Sturmvogel,
  Sturmvogel, Späher; Dohlen Sturmvogel, Heilerin, Späher; Elstern Bomber, Bomber, Späher; dazu
  Sevra. Auf jedem `schatten`-Feld steht ein Schatten. Das Flag der Fraktion wird gesetzt
  (`parlament_raben` / `parlament_dohlen` / `parlament_elstern`).
- [x] AC-03 (always): Werte (LP, Angriff, Bewegung, Reichweite): Späher 6/2/5/1, Sturmvogel
  10/5/3/1, Bomber 7/4/3/genau 2, Heilerin 7/1/4/1 und heilt 4, Sevra 9/4/4/1, Schatten 8/3/3/1.
  Schaden ist immer der Angriffswert; Heilung geht nicht über die vollen LP.
- [x] AC-04 (always): Eine Einheit erreicht jedes Feld, zu dem ein Weg aus höchstens so vielen
  waagerechten und senkrechten Schritten führt, wie ihre Bewegung erlaubt, ohne feste Felder und
  ohne Felder mit Gegnern; sie endet nie auf einem besetzten Feld.
- [x] AC-05 (event): Wenn im eigenen Zug Aktion auf einer eigenen Einheit, die noch nicht gehandelt
  hat, gedrückt wird, dann zeigt das Spiel ihre erreichbaren Felder; Aktion auf einem davon zieht
  sie dorthin, danach zeigt es die Ziele in Reichweite. Aktion auf einem Ziel greift an (bzw.
  heilt), Aktion auf der Einheit selbst wartet; beides beendet ihre Handlung. Zurück (X) nimmt den
  Zug zurück, solange sie nicht gehandelt hat.
- [x] AC-06 (event): Wenn alle eigenen Einheiten gehandelt haben oder Enter gedrückt wird, dann
  ziehen die Schatten nacheinander: Jeder greift die schwächste eigene Einheit in Reichweite an;
  ist keine in Reichweite, zieht er auf dem kürzesten Weg zur nächsten und greift danach an, wenn
  er kann. Danach beginnt der nächste eigene Zug.
- [x] AC-07 (event): Wenn eine Einheit auf 0 LP fällt, dann verschwindet sie.
- [x] AC-08 (event): Wenn kein Schatten mehr steht, dann ist die Schlacht gewonnen; nach einer
  kurzen Meldung ist die Welt abgeschlossen. Sterne nach verlorenen Schlachten: 0 → 3, 1–2 → 2,
  mehr → 1.
- [x] AC-09 (event): Wenn keine eigene Einheit mehr steht, dann beginnt dieselbe Schlacht mit
  derselben Fraktion von vorn, und der Zähler der verlorenen Schlachten steigt um 1.
- [x] AC-10 (event): Wenn das Parlament zum ersten Mal abgeschlossen wird, dann kommt einmal das
  Stimmsiegel (`voting_seal`) ins Inventar und `parlament_complete` wird gesetzt, was die Glaszeit
  entsperrt. Steht Sevra beim Sieg noch, wird `sevra_allied` gesetzt.
- [x] AC-11 (always): Für jede Fraktion gewinnt ein Referenzspieler, der nur Tasten drückt, die
  Schlacht ohne Niederlage. Wer nur Enter drückt, verliert.
- [x] AC-12 (event): Wenn Escape gedrückt wird, dann geht es ohne Abschluss zum Loom.
- [x] AC-13 (always): Die Level-Datei ist gültig (Editor und Spiel), die Welt meldet dem Editor ihr
  Level und ihre Entity-Typen; ein Level ohne drei `kraehe`, ohne `sevra`, ohne `schatten`, mit
  falscher Feldgröße oder ohne feste Ebene wird mit Grund abgelehnt.
- [x] AC-14 (always): Das Spiel zeichnet das Raster aus `parlament/tiles`, die Einheiten als
  Sprites (Rechtecke, wenn sie fehlen) mit LP-Balken, erreichbare Felder blau, Ziele rot, den
  Cursor als Rahmen; Einheiten, die gehandelt haben, gedämpft; HUD in den Rand.
- [x] AC-15 (always): Mindestens 3000 Ticks Update und Draw mit Tasten laufen headless ohne Panic;
  Bessi wird gezeichnet.
- [x] AC-16 (state, manual: braucht ein Fenster): Wer am Zug ist, was eine Einheit kann und wohin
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
| AC-01 | `ac01_the_faction_choice_comes_first_and_wraps` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-02 | `ac02_each_faction_brings_its_crows_and_sevra_and_sets_its_flag` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-03 | `ac03_stats_damage_and_capped_healing` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-04 | `ac04_reach_respects_moves_walls_foes_and_occupied_fields` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-05 | `ac05_select_move_target_wait_and_take_back`, `ac05_the_healer_heals_a_wounded_ally_by_keys` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-06 | `ac06_shadows_hit_the_weakest_in_reach_or_close_in`, `ac06_the_enemy_turn_starts_by_itself_and_a_shadow_strikes_after_closing_in` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-07 | `ac07_ac08_a_won_battle_completes_with_stars_by_losses` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-08 | `ac07_ac08_a_won_battle_completes_with_stars_by_losses` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-09 | `ac09_a_lost_battle_starts_over_with_the_same_faction` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-10 | `ac10_the_seal_comes_once_and_sevra_allies_when_she_stands` (game/src/worlds/parlament/mod.rs), `parlament_completion_sets_flag_and_unlocks_glaszeit` (game/tests/consistency.rs) | verified | d6fbc50 |
| AC-11 | `ac11_every_faction_can_win_without_a_loss`, `ac11_only_ending_turns_loses` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-12 | `parlament_runs_headless_with_choice_moves_and_escape` (game/tests/smoke.rs) | verified | d6fbc50 |
| AC-13 | `ac13_the_level_file_is_valid_and_bad_ones_are_rejected` (game/src/worlds/parlament/mod.rs) | verified | d6fbc50 |
| AC-14 | `ac14_grid_units_marks_and_cursor_are_drawn` (game/src/worlds/parlament/mod.rs; auch rote Ziele, LP-Balken, Cursor-Rahmen) | verified | d6fbc50 |
| AC-15 | `parlament_runs_headless_with_choice_moves_and_escape` (game/tests/smoke.rs, 3000 Ticks), Bessi in `ac14_grid_units_marks_and_cursor_are_drawn` | verified | d6fbc50 |
| AC-16 | manual: Claude checked im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-05: Wahl und Schlacht lesbar; nach dem Ziehen fehlte ein Hinweis aufs Warten, das eigene Feld ist jetzt gelb markiert. Aufnahmen `docs/art/fenster-1080p/parlament_wahl.png`, `parlament_schlacht.png`. Nachtrag Claude, 2026-12-05, Schlacht mit den Dohlen: Wer am Zug ist, steht oben im Rand („Dein Zug“ bzw. „Velas Schatten ziehen“, ohne Cursor im Zug der Schatten). Was eine Einheit kann, zeigt die zweite Zeile für die Einheit unter dem Cursor (Name, LP, Angriff), dazu die LP-Balken; Ziele in Reichweite sind rot, das eigene Feld (warten) gelb. Wohin sie darf, zeigen die blauen Felder nach der Wahl. Aufnahmen `parlament_reichweite.png`, `parlament_ziel.png`, `parlament_schatten_zug.png`. Die Bewegungsweite steht nicht als Zahl im HUD, die blauen Felder zeigen sie. Spielgefühl offen | verified | d6fbc50 |

## Decisions

- 2026-12-05: Auf „mach das Spiel fertig“ der Nutzerin bzw. des Nutzers.
- 2026-12-05 (spec-build): Mit fünf Schatten verlor der Referenzspieler mit den Dohlen; die Karte
  hat jetzt vier. Die Rabenschwarzen gewannen auch mit fünf.
