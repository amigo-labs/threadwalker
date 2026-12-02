# Bestandsaufnahme: Was trägt die Engine heute?

Stand 2026-12-02. Geprüft wurde amigo-engine auf `main` (`0d59e66`); das Spiel hängt an `6351f75`,
26 Commits älter. Anlass: Die Spiellogik soll aus der Engine kommen und dort weiterentwickelt
werden, statt je Welt von Hand im Spiel zu entstehen.

Grundlage sind drei Lese-Durchgänge durch den Engine-Code (Aufrufstellen, nicht Spec-Status).
Stichproben habe ich selbst nachgeprüft (`ctx.load_level`, `td_tick`, `Camera::set_bounds`, die
Feature-Liste der Fassade, F9). Nichts davon wurde ausgeführt; die Fundstellen stehen in Klammern.

## Kurzfassung

- **Level als Daten funktionieren heute schon.** Eine `.amigo`-Datei (RON) lässt sich laden, über
  die Tilemap zeichnen, im laufenden Spiel mit dem Editor (F9) bearbeiten, speichern und im Betrieb
  neu laden. Das ist der tragfähigste Teil.
- **Spiellogik aus der Engine gibt es fast nicht.** Fertig nutzbar sind Kamera, Licht und die
  Zeichenreihenfolge. Die Genre-Module (Tower Defense, Plattformer, Shmup, Dialog, KI) sind
  Bibliotheken, die außerhalb ihrer eigenen Tests niemand aufruft.
- **Die Engine lädt und spielt nichts von selbst.** Laden, Zeichnen, Kollision und das Erzeugen von
  Figuren aus Level-Einträgen muss jedes Spiel selbst verdrahten.

## Level, Editor, Agent-Schnittstelle

| Thema | Stand | Fundstelle |
| ----- | ----- | ---------- |
| Level-Format | RON, `*.amigo`, Wurzel `AmigoLevel`: Kachel-Ebenen, Entities mit Eigenschaften, Pfade, Zonen, Metadaten. Keine Kollisionsdaten: „Kachel ≠ 0 ist fest“ je Ebene | `amigo_core/src/level.rs:48`, `level_loader.rs:277` |
| Laden | `ctx.load_level(name)` liest `assets/levels/<name>.amigo`; die Engine ruft es nie selbst | `amigo_engine/src/context.rs:341` |
| Neuladen im Betrieb | funktioniert (`ctx.level_reloaded(name)`), getestet | `context.rs:354`, `tests/levels.rs` |
| Zeichnen | `TileLayer::from_level` + `draw_tilemap_sprite`, mehrere Ebenen, Feldgröße frei | `amigo_tilemap/src/lib.rs:107`, `context.rs:1289` |
| Editor | Cargo-Feature `editor`; F9 im laufenden Spiel. Kacheln malen, füllen, Entities, Pfade, Zonen, Undo, Speichern im selben Format | `engine.rs:922`, `egui_ui.rs:191` |
| Editor-Lücken | keine Ebene anlegen, keine Feldgröße, keine Kollision, keine Wellen, keine Entity-Palette aus dem Spiel; öffnet immer die erste Level-Datei | – |
| Editor ohne Fenster | Oberfläche braucht Fenster und GPU; die `editor.*`-Befehle der Agent-Schnittstelle arbeiten auch headless | `engine.rs:489` |
| Agent-Schnittstelle | JSON-RPC (Port 9999) und MCP: Steuerung (Pause, Tick, Tempo), Kamera, Snapshots, Replays, alle Editor-Befehle | `api_bridge.rs:95` |
| Agent-Lücken | keine Eingabe-Einspeisung, Entity-Liste immer leer, Screenshot nur mit Fenster | `handler.rs:128`, `engine.rs:635` |
| Rewind | `RewindBuffer`/`RewindController` vorhanden, nirgends verdrahtet | `state_rewind.rs:66` |

Zu beachten: Das Spiel belegt F9 mit Schnellladen (`game/src/states.rs:483`), der Editor ebenfalls.

## Tower Defense (Rostgarten)

Mehr als Typen: `td_tick` rechnet einen ganzen Tick (Welle, Bewegung, Feuern, Treffer, Belohnung,
Leben) und ist getestet (`td_systems.rs:231`). Aber:

- Niemand außerhalb der eigenen Tests ruft es auf; kein Beispiel, keine Datendatei, kein Lader.
- Die Module hängen am Feature `td`, das die Fassade `amigo_engine` nicht durchreicht.
- Gezeichnet wird nichts; das bleibt beim Spiel.
- Fehler: Die Pfadbewegung ignoriert `dt` (Tempo hängt von der Länge des Pfadstücks ab,
  `pathfinding.rs:204`); „Turm platzieren“ zieht nur Gold ab (`game_state.rs:169`); die Turm-Art
  „Aura“ tut nichts.
- Türme verbinden gibt es nicht.
- Fast alles rechnet in f32, entgegen der Determinismus-Regel der Engine.

## Übrige Welten

| Bedarf | Engine heute | Größte Lücke |
| ------ | ------------ | ------------ |
| Folgende Kamera mit Kartenrand | fertig (`Camera::set_bounds`, `camera.rs:171`) | läuft pro Bild, nicht pro Tick |
| Lichtradius (Kabinett) | fertig (`ctx.lighting.add_light`) | – |
| Sortierung nach Fußlinie | mit Klebearbeit (`DrawContext::set_z`) | Sortierwert setzt das Spiel |
| Kachel-Kollision einer bewegten Box | fehlt | nur Abfragen je Feld (`is_solid`) |
| Plattformer-Steuerung (Kippfels) | mit Klebearbeit (`PlatformerController`) | ohne Kollision, +y-unten fest, keine Umkehr |
| Dialoge (Meridian) | nur Typen (`dialog.rs`) | keine Anzeige, kein Gold, keine Kosten, kein Lader; `HasItem` immer wahr |
| Wachen, Sichtkegel (Meer) | mit Klebearbeit (`vision_ray`, `PathFollower`) | Routen ohne Schleife; Sichtlinie nicht an die Tilemap angebunden |
| Wesen-Zustände (Sporenwolke) | mit Klebearbeit (`ai::StateMachine`) | generisch, nirgends benutzt |
| Takt und Zeitfenster (Amboss, Frequenz) | fehlt | Taktgeber steckt intern in der Musik |
| Geschosse, Boss (Frequenz) | mit Klebearbeit (`bullet_pattern`) | Festkomma, kein Wellen- oder Boss-Plan |
| Wegpunkte, Greifanker | nur Typen bzw. fehlt | – |

Querschnitt: Kollision, Physik und Geschosse rechnen in Festkomma (`Fix`), das Spiel in f32.

## Empfehlung

Die Reihenfolge folgt dem, was heute trägt: erst Daten, dann Logik.

1. **Engine-Stand anheben** (`6351f75` → aktuell) und die Features `editor` und `api` im Spiel
   einschalten. Voraussetzung für alles Weitere.
2. **Level in Daten auslagern, Welt für Welt.** Karte, Start, Figuren, Pfade und Zonen wandern aus
   dem Rust-Code in `assets/levels/<welt>.amigo`; das Spiel lädt sie und baut seine Welt daraus.
   Die Logik bleibt zunächst im Spiel, die bestehenden Tests sichern das Verhalten. Ab hier sind
   Level im Editor bearbeitbar. Pilot: **Kabinett** oder **Sporenwolke** (Draufsicht, eine Karte,
   keine Sonderfälle).
3. **Engine-Lücken schließen, die das Auslagern sofort trifft**, im Engine-Repo mit Spec und PR:
   `TileMap` aus einem Level bauen, Kollisionsdaten im Format, Ebenen und Entity-Palette im Editor,
   ein Beispiel, das ein `.amigo`-Level lädt.
4. **Gemeinsame Logik in die Engine ziehen**, wo mehrere Welten dasselbe von Hand tun: zuerst die
   Kachel-Kollision für eine bewegte Box (Kippfels, Kabinett, Meer, Sporenwolke, Meridian), dann
   Kamera und Sortierung auf die Engine-Mittel umstellen.
5. **Genre-Module einzeln**, wenn der Unterbau steht: Rostgarten auf `td_tick` (verlangt Feature
   durchreichen, Pfadbewegung reparieren, Lader, Turm-Verbindung), danach Dialoge, zuletzt Takt.

Offene Entscheidungen für die Nutzerin bzw. den Nutzer:

- Die Regel „die Engine ist tabu“ im Spiel-Repo passt nicht mehr zu diesem Weg und müsste fallen
  oder genauer werden (Engine-Arbeit im Engine-Repo, das Spiel zieht nur Versionen).
- f32 oder Festkomma im Spiel: Wer Kollision und Physik der Engine nutzt, muss umrechnen oder
  umstellen. Für ein Einzelspieler-Spiel ohne Replays ist f32 vertretbar; dann gehört die neue
  Kachel-Kollision in der Engine so gebaut, dass beides geht.
