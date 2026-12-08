# Threadwalker

Ein Pixel-Art-Abenteuer in 13 Welten, jede in einem anderen Genre: Hub, Plattformer, Tower
Defense, Dungeon, Stealth, Rhythmus-Schmieden, Sammeln, Rhythmus-Shmup, Survival, Taktik, Rätsel,
Story-RPG und ein Roguelike-Finale. Amigo und seine Begleiterin Bessi ziehen durch den Loom von
Welt zu Welt; Gegenstände aus einer Welt öffnen die nächste.

Gebaut auf der [Amigo Engine](https://github.com/amigo-labs/werft) (Git-Dependency). Das Spiel ist
das Crate `game/` und implementiert den `Game`-Trait der Engine.

## Stand

Alle 13 Welten sind spielbar, die Geschichte hat ihr Ende (Ende A mit Kampf, geheimes Ende B,
Epilog, Abspann). Die Grafiken sind erzeugte Platzhalter in 640×360 mit 32-Pixel-Feldern und
64-Pixel-Figuren. Offen sind der M2-Playtest und je Welt eine manuelle Spielgefühl-Abnahme. Tasten
lassen sich umbelegen, ein Gamepad wird unterstützt (am Gerät noch nicht abgenommen). Ton gibt es
als ersten, im Spiel erzeugten Satz: Effekte für Oberfläche, Kippfels, Amboss und Kabinett und die
Weberin-Melodie in Titel, Loom und Meridian (noch nicht abgehört); Musik und Effekte der übrigen
Welten fehlen. Was genau gebaut ist und was aussteht, steht in
`AGENTS.md` („Current Phase“) und im Spec-Index `docs/specs/README.md`.

## Bauen, starten, testen

Nötig sind ein aktuelles stabiles Rust (die Engine verlangt mindestens 1.95) und unter Linux die
System-Bibliotheken für Fenster, Ton und Gamepad:

```sh
sudo apt-get install -y pkg-config libudev-dev libasound2-dev libxkbcommon-x11-0
```

```sh
cargo run -p threadwalker                      # das Spiel (aus dem Wurzelverzeichnis starten)
cargo run -p threadwalker --features editor    # mit Level-Editor der Engine (F9)
cargo test --workspace                         # alle Tests
node .agents/skills/qa/scripts/gates.mjs full  # alle Gates wie in CI: rustfmt, clippy, Tests, Skills
```

Die Tests laufen ohne Fenster: Logik-Tests neben dem Code, Daten- und Konsistenzprüfungen in
`game/tests/consistency.rs`, ein Headless-Durchlauf durch Update und Draw in `game/tests/smoke.rs`.
Wie das echte Fenster ohne Grafikkarte läuft (Xvfb und lavapipe), steht in
`docs/art/fenster-1080p/README.md`.

CI (`.github/workflows/ci.yml`) führt bei jedem Push und Pull Request dieselben Gates aus.

## Steuerung

| Taste | Wirkung |
| ----- | ------- |
| Enter / Leertaste | Bestätigen, Welt betreten |
| WASD / Pfeiltasten | Bewegen, im Menü wählen |
| Tab | Im Loom zur nächsten Welt |
| Escape | Zurück, Welt verlassen |
| P | Pause |
| J / I | Journal / Inventar |
| Q (halten) | Thread-Sense: zurückspulen (Kippfels) |
| F5 / F9 | Schnellspeichern / Schnellladen (mit `--features editor` lädt F8) |
| F10 | Sprache wechseln (Deutsch / Englisch), im Titel und in der Pause |
| O | Einstellungen, im Titel und in der Pause |

Jede Welt hat eigene Tasten (Schwerkraft umkehren, Turm bauen, Schnitt, Köder …) und zeigt sie im
unteren Bildrand. Die Welten fragen Aktionen ab, keine Tasten: `assets/input.ron` ist die
Standardbelegung für Tastatur und Gamepad (Steuerkreuz oder linker Stick bewegen, Süd bestätigt,
Ost bricht ab, Start pausiert).

In den Einstellungen lassen sich Sprache, Lautstärke (gesamt, Musik, Effekte) und die Tasten
ändern. Sie liegen in `settings.ron` neben dem Ordner der Spielstände (unter Linux
`~/.local/share/threadwalker/settings.ron`), nicht im Spielstand. Die Hinweise am Bildrand nennen
weiter die Standardtasten.

## Editor

Die Level der Welten mit Karte liegen als `.amigo`-Dateien unter `assets/levels/` (ADR-003). Mit
`--features editor` öffnet F9 das Level der gerade gespielten Welt im Editor der Engine; Speichern
lädt es im laufenden Spiel neu. Wand-Ebenen tragen das Häkchen „Solid“.

## Aufbau

| Ort | Inhalt |
| --- | ------ |
| `game/src/worlds/` | je Welt ein Modul |
| `game/src/` | Zustände, Loom, Spieler, Bessi, Journal, Inventar, Rewind, Spielstand, Lokalisierung, Eingabe (`input.rs`), Einstellungen (`settings.rs`), Ton (`sound.rs`) |
| `game/tests/` | Konsistenz- und Smoke-Tests |
| `assets/data/` | Spieldaten in RON (Welten, Gegenstände, Arm-Stufen, Erfolge, Story-Flags) |
| `assets/locale/` | Texte, `de.ron` und `en.ron` |
| `assets/levels/` | Level als `.amigo`-Dateien |
| `assets/sprites/` | Sprites als `.aseprite`; die Engine lädt den ganzen Ordner |
| `assets/fonts/` | die Spielschrift |
| `docs/specs/` | Design-Specs und Feature-Specs mit Akzeptanzkriterien |
| `docs/adrs/` | Architekturentscheidungen |
| `docs/art/`, `docs/audio/` | Entwürfe, Generator-Skripte, Vorschauen; nicht Teil des Spiels |
| `docs/scripts/` | Drehbuch, Bilderbuch, Kinderbuch |

## Mitarbeiten

`AGENTS.md` ist die Anleitung für Menschen und Coding-Agents: Architektur, Fallstricke, der
Spec-Workflow (erst eine Feature-Spec mit prüfbaren Akzeptanzkriterien, dann Tests und Code, dann
eine unabhängige Abnahme) und die Quality Gates. Engine-Code wird nicht hier geändert, sondern im
Engine-Repository.

## Herkunft der Assets und Lizenz

Threadwalker steht unter der MIT-Lizenz (`LICENSE`). Sie gilt für den Code und für die Assets, die
in diesem Repository entstanden sind (erzeugte Sprites, Level, Texte, Ton-Skizzen). Was von Dritten
stammt, behält seine eigene Lizenz: die Engine und die Grundschrift (MIT oder Apache-2.0).
`CREDITS.md` nennt die Herkunft im Einzelnen, auch die Stellen, an denen sie im Repository nicht
belegt ist.
