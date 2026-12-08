---
status: todo
created: 2026-12-08
size: M
design: [scope-vertical-slice-plan.md, amigo-engine-access-spec.md]
worlds: [meridian, kippfels, rostgarten, kabinett, meer, amboss, sporenwolke, frequenz, knochenhain, parlament, glaszeit, inverse_meridian, archiv]
---

# Eingabe über Aktionen, Gamepad und Einstellungen

## Context

Bisher fragt jede Welt Tasten direkt ab (`KeyCode::KeyD`), und `assets/input.ron` liegt ungelesen
daneben. Damit gibt es kein Gamepad, keine Umbelegung, und die Datei widerspricht dem Code. Die
Engine bringt alles Nötige mit: eine Belegung von Aktionen auf Tasten und Gamepad-Knöpfe
(`ctx.bindings`, `ctx.actions`), ein Gamepad (`ctx.gamepad`) und eine Oberfläche (`ctx.ui`). Die
Schwester-Projekte (metropolis, clove) haben ein Einstellungsmenü und Gamepad-Unterstützung; das
zieht hier nach.

## Scope

### In scope

- `assets/input.ron` wird die eine Quelle der Standardbelegung; das Spiel baut daraus die
  Belegung der Engine.
- Alle Welten, der Loom, die Overlays und die Menüs fragen Aktionen ab, keine Tasten.
- Gamepad: Knöpfe über die Belegung, der linke Stick als Richtung.
- Ein Einstellungsmenü (Titel und Pause): Sprache, drei Lautstärken, Tasten umbelegen, Standard
  wiederherstellen; gezeichnet mit `ctx.ui`.
- Die Einstellungen liegen in einer eigenen Datei `settings.ron` neben dem Ordner der Spielstände.

### Out of scope

- Gamepad-Knöpfe im Menü umbelegen — weil die Engine nur zwölf Knöpfe kennt und kein Gerät zum
  Prüfen da ist; die Knöpfe stehen in `input.ron`.
- Hinweistexte der Welten, die die gewählte Taste nennen („[F] Greifen“) — weil das jeden
  Hinweistext aller Welten und beider Sprachen anfasst; die Texte nennen weiter die Standardtaste.
- Mehrere Tasten je Aktion im Menü — weil eine Taste je Aktion für das Umbelegen reicht; die
  Standardbelegung behält ihre Zweittasten, bis eine Aktion umbelegt wird.
- Maus — weil keine Welt sie nutzt.
- Änderungen am Spielstand — weil das Spielstandformat ein Stopp-Punkt ist; die Einstellungen
  gehören ohnehin zum Gerät, nicht zum Spielstand.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel liest seine Standardbelegung aus `assets/input.ron`: Jede Aktion,
  die der Code abfragt, steht dort mit mindestens einer Taste, und jeder Tasten- und Knopfname
  dort ist der Engine bekannt.
- [ ] AC-02 (always): Das Spiel fragt außerhalb von `game/src/input.rs` und
  `game/src/settings.rs` in keinem Laufzeitpfad eine Taste direkt ab (kein `KeyCode::` im
  Nicht-Test-Code von `game/src/`).
- [ ] AC-03 (event): Wenn eine Aktion ohne Tastendruck ausgelöst wird (wie von einem
  Gamepad-Knopf), dann reagiert das Spiel wie auf die Taste: `confirm` führt vom Titel in den
  Loom, `pause` pausiert.
- [ ] AC-04 (event): Wenn im Titel oder in der Pause die Aktion `settings` ausgelöst wird, dann
  zeigt das Spiel das Einstellungsmenü; `cancel` schließt es und führt in den Zustand davor
  zurück, ohne das Spiel zu beenden.
- [ ] AC-05 (event): Wenn im Einstellungsmenü in der Zeile Sprache `left`, `right` oder `confirm`
  ausgelöst wird, dann wechselt das Spiel die Sprache, und das Menü zeigt seine Texte sofort in
  der neuen Sprache.
- [ ] AC-06 (event): Wenn in einer Lautstärke-Zeile `left` oder `right` ausgelöst wird, dann
  ändert das Spiel die Lautstärke (gesamt, Musik oder Effekte) um 10 Prozentpunkte, begrenzt auf
  0 bis 100, und stellt sie am Ton der Engine ein.
- [ ] AC-07 (event): Wenn in der Zeile einer Aktion `confirm` ausgelöst und danach eine Taste
  gedrückt wird, dann hängt die Aktion an genau dieser Taste: Die alte Taste löst sie nicht mehr
  aus, die neue schon; ihre Gamepad-Knöpfe bleiben. Escape bricht das Umbelegen ab und ändert
  nichts.
- [ ] AC-08 (event): Wenn „Standard wiederherstellen“ bestätigt wird, dann gilt wieder die
  Belegung aus `assets/input.ron`.
- [ ] AC-09 (event): Wenn eine Einstellung geändert wird, dann schreibt das Spiel sie sofort nach
  `settings.ron`; ein neu gestartetes Spiel mit derselben Datei hat dieselbe Sprache, dieselben
  Lautstärken und dieselbe Belegung. Der Spielstand (`ThreadwalkerSave`, `SAVE_VERSION`) bleibt
  unverändert.
- [ ] AC-10 (error): Wenn `settings.ron` fehlt, unlesbar ist oder unbekannte Aktionen oder
  Tastennamen enthält, dann startet das Spiel mit den Standardwerten für das Unlesbare und stürzt
  nicht ab.
- [ ] AC-11 (always): Jeder Text des Einstellungsmenüs, auch die Namen der umbelegbaren Aktionen,
  steht in beiden Sprachen.
- [ ] AC-12 (manual: braucht ein echtes Gamepad am Fenster): Mit einem Gamepad lässt sich das
  Spiel vom Titel bis in eine Welt steuern (Steuerkreuz und linker Stick bewegen, Süd bestätigt,
  Ost bricht ab, Start pausiert).

## Technical notes

- `game/src/input.rs`: Aktionsnamen (`act::…`), `default_bindings()` aus der eingebetteten
  `input.ron`, `pressed` / `held` über `ctx.actions`. `Threadwalker::init` setzt `ctx.bindings`;
  `main.rs` gibt dieselbe Belegung zusätzlich an `EngineBuilder::input_bindings`.
- Der linke Stick steht nicht in der Belegung der Engine (`InputBinding` kennt keine Achsen).
  `input::held` fragt ihn für die vier Richtungen selbst ab; der Kommentar dort nennt die Lücke.
- `game/src/settings.rs`: `Settings` (Sprache, Lautstärken in Prozent, umbelegte Tasten je Aktion),
  laden, speichern, anwenden; `SettingsMenu` baut das Menü jeden Tick mit `ctx.ui` neu
  (Immediate Mode). Die Engine zeichnet `ctx.ui` im Bildschirmraum über allem.
- Ort der Datei: Elternordner von `SaveManager::save_dir()` plus `settings.ron`. `Threadwalker::new()`
  kennt keine Datei (Tests berühren nie das Heimverzeichnis); `main.rs` setzt den Pfad.
- Tests, die Tasten in `ctx.input` einspielen, rufen danach `ctx.update_actions()` wie die Engine
  vor jedem Tick.

## Edge cases

| Fall | Erwartung |
| ---- | --------- |
| Umbelegen auf eine Taste, die schon eine andere Aktion trägt | erlaubt; schon die Standardbelegung teilt Tasten (Leertaste), beide Aktionen lösen aus |
| Umbelegen von `confirm` auf eine ungünstige Taste | `cancel` (Escape) ist nicht umbelegbar und schließt immer; „Standard wiederherstellen“ bleibt erreichbar |
| Taste ohne Namen in der Engine während des Umbelegens | wird überhört, das Menü wartet weiter |
| `settings.ron` nennt Lautstärke über 100 | wird auf 100 begrenzt |
| Der Ordner für `settings.ron` lässt sich nicht anlegen | die Einstellung gilt für die Sitzung, das Spiel meldet den Fehler auf stderr und läuft weiter |
| Der Druck, der das Menü öffnet oder schließt | wirkt im selben Tick auf nichts anderes (Titel beendet das Spiel nicht) |

## Assumptions

- Die Engine füllt `ctx.actions` vor jedem Tick aus `ctx.bindings` (so in `tick.rs` und
  `replay::before_update`); eine im Tick geänderte Belegung gilt ab dem nächsten Tick.
- Ohne Fenster meldet `ctx.gamepad` kein Gerät; der Stick-Pfad ist dann wirkungslos.

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 |      | todo   |        |
| AC-02 |      | todo   |        |
| AC-03 |      | todo   |        |
| AC-04 |      | todo   |        |
| AC-05 |      | todo   |        |
| AC-06 |      | todo   |        |
| AC-07 |      | todo   |        |
| AC-08 |      | todo   |        |
| AC-09 |      | todo   |        |
| AC-10 |      | todo   |        |
| AC-11 |      | todo   |        |
| AC-12 | manuell | todo |        |

## Decisions

- 2026-12-08: Auf „mach alles“ der Nutzerin bzw. des Nutzers zum Vergleich der vier Spiel-Repos.
- 2026-12-08: Richtungen sind überall dieselben vier Aktionen. Damit nehmen Loom, Journal,
  Inventar und der Cursor im Rostgarten jetzt WASD und die Pfeiltasten; vorher je nach Ort nur
  eines davon. Das erweitert, nimmt aber keine Taste weg.
- 2026-12-08: `build` liegt auf B, nicht auf der Leertaste — im Knochenhain ist die Leertaste
  schon `action`; im Rostgarten baut weiter `action`/`confirm` wie bisher.
- 2026-12-08: Das Inventar hat keinen Gamepad-Knopf, weil die zwölf Knöpfe der Engine vergeben
  sind; die Wahl 1–3 liegt am Gamepad auf `next` (Sporenwolke) bzw. links/rechts (Archiv).
- 2026-12-08: Der Stick steht nicht in den Aufzeichnungen der Engine (`ctx.actions`), weil die
  Belegung keine Achsen kennt. Das ist eine Lücke der Engine, kein Klebecode kann sie schließen.
