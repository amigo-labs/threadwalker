---
status: todo
created: 2026-12-08
size: S
design: [scope-vertical-slice-plan.md]
worlds: [meridian, kippfels, rostgarten, kabinett, meer, amboss, sporenwolke, frequenz, knochenhain, parlament, glaszeit, inverse_meridian, archiv]
---

# Tick-Budget je Welt

## Context

Das Spiel rechnet 60 Ticks pro Sekunde; ein Tick hat 16,7 ms. Bisher misst nichts, wie viel davon
die Simulation einer Welt braucht. Ein versehentlich quadratischer Schritt (jede Wurzel gegen jede
Barrikade, eine Wegsuche pro Tick) fiele erst im Fenster auf. Das Profil nennt die Messung schon als
Beispiel („Ein Update-Tick der Welt Rostgarten dauert im Headless-Smoke-Test unter 2 ms“);
Vorbild ist der Budget-Test des Schwester-Projekts clove.

## Scope

### In scope

- Eine Messung des Update-Ticks jeder der 13 Welten im Headless-Smoke-Test, mit einer Grenze.

### Out of scope

- Zeichnen und Bildrate — weil ohne Fenster keine Grafikkarte arbeitet und die Zeit für das
  Sammeln der Zeichenliste nichts über das Bild sagt.
- Eine Messung im Release-Build als Gate — weil die Gates im Test-Profil laufen; das ist
  langsamer als Release, die Grenze gilt dort also erst recht.
- Speicher und Ladezeiten — weil dafür kein Budget festgelegt ist.

## Acceptance criteria

- [ ] AC-01 (always): Ein Update-Tick des Spiels dauert in jeder der 13 Welten im
  Headless-Smoke-Test im Median unter 2 ms, gemessen über 600 Ticks mit Bewegungs- und
  Aktionstasten (`cargo test -p threadwalker --test smoke tick_budget`).
- [ ] AC-02 (always): Das Spiel besteht die Messung auch dann, wenn ein einzelner Durchlauf durch
  Last auf der Maschine gestört ist: Gewertet wird der beste Median aus höchstens drei
  Durchläufen je Welt.
- [ ] AC-03 (error): Wenn eine Welt die Grenze in allen drei Durchläufen überschreitet, dann nennt
  die Fehlermeldung die Welt, den gemessenen Median und die Grenze.

## Technical notes

Gemessen wird `Game::update` allein, mit der Uhr des Tests; die Simulation selbst sieht keine Uhr.
Der Median statt des Mittels, weil einzelne Ausreißer (Scheduler, andere Tests im selben Prozess)
das Mittel verschieben, den Median nicht.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Welt wechselt in ein Gespräch oder eine Einführung, bevor 600 Ticks um sind | die Ticks zählen weiter; gemessen wird, was das Spiel in diesem Zustand rechnet |
| Welt endet während der Messung (zurück im Loom) | der Test schlägt fehl: gemessen werden soll die Welt |
| Tests laufen parallel und die Maschine ist ausgelastet | bis zu drei Durchläufe, der beste zählt |
| Sehr langsame Maschine (alles dauert länger) | die Grenze lässt gegenüber dem Messwert mehr als das Zwanzigfache Luft (siehe Decisions) |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `tick_budget_ac01_every_world_updates_within_two_milliseconds` (game/tests/smoke.rs) | built |        |
| AC-02 | `tick_budget_ac02_one_disturbed_run_does_not_fail_the_measurement` (game/tests/smoke.rs) | built |        |
| AC-03 | `tick_budget_ac03_the_failure_names_world_median_and_budget` (game/tests/smoke.rs) | built |        |

## Decisions

- 2026-12-08: Auf „mach alles“ der Nutzerin bzw. des Nutzers zum Vergleich der vier Spiel-Repos.
- 2026-12-08 (Messung, Test-Profil, Cloud-Sitzung): Median je Welt 0,6 bis 0,8 µs, Kippfels 10,6 µs
  (dort schreibt jeder Tick einen Rewind-Zustand). Die Grenze von 2 ms liegt damit weit über dem
  Messwert; sie fängt Größenordnungen ab, keine Prozente.
- 2026-12-08 (roter Lauf): Mit einer Grenze von 300 ns schlägt AC-01 für alle 13 Welten fehl und
  nennt je Welt Median und Grenze („meridian: Update-Tick im Median 702ns, Grenze 300ns; …“). Das
  Verhalten „unter 2 ms“ bestand schon; neu ist, dass es geprüft wird.
