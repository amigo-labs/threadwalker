# Spec-Index

Feature-Specs mit Akzeptanzkriterien. Die Design-Specs (`threadwalker-spec.md`,
`scope-vertical-slice-plan.md`, `drehbuch-umsetzung.md`, `amigo-engine-access-spec.md`) stehen
nicht in dieser Tabelle.

| Reihenfolge | Spec | Status | Abhängig von |
| ----------- | ---- | ------ | ------------ |
| 1 | [meer](meer.md) – Welt 5, Stealth + Rätsel | todo | Kabinett (Schattenschlüssel) |
| 2 | [amboss](amboss.md) – Welt 6, Rhythmus-Schmieden | todo | Meer (Tiefenkoralle) |
| 3 | [sporenwolke](sporenwolke.md) – Welt 7, Sammeln mit Ködern | todo | Amboss (Eisenblüte) |
| 4 | [frequenz](frequenz.md) – Welt 8, Rhythmus-Shmup | todo | Sporenwolke (Sporenecho) |
| 5 | [aufloesung-640x360](aufloesung-640x360.md) – ADR-002 Schritt 1 | todo | – |
| 6 | [kabinett-sprites](kabinett-sprites.md) – ADR-002 Schritt 3 für Welt 4 | todo | aufloesung-640x360 |
| 7 | [kippfels-sprites](kippfels-sprites.md) – ADR-002 Schritt 3 für Welt 2, flacheres Level | todo | aufloesung-640x360 |
| 8 | [meridian-sprites](meridian-sprites.md) – ADR-002 Schritt 3 für den Hub | todo | aufloesung-640x360 |
| 9 | [rostgarten-sprites](rostgarten-sprites.md) – ADR-002 Schritt 3 für Welt 3, große scrollende Karte | todo | aufloesung-640x360 |
| 10 | [kabinett-level-daten](kabinett-level-daten.md) – ADR-003, Pilot: Level aus `.amigo`-Datei | todo | kabinett-sprites |
| 11 | [sporenwolke-level-daten](sporenwolke-level-daten.md) – ADR-003: Level aus `.amigo`-Datei | todo | kabinett-level-daten |
| 12 | [meer-level-daten](meer-level-daten.md) – ADR-003: Level und Wachen-Routen aus `.amigo`-Datei | todo | sporenwolke-level-daten |
| 13 | [meridian-level-daten](meridian-level-daten.md) – ADR-003: Stadt und Figuren aus `.amigo`-Datei | todo | meer-level-daten |
| 14 | [kippfels-level-daten](kippfels-level-daten.md) – ADR-003: Level aus `.amigo`-Datei | todo | meridian-level-daten |
| 15 | [rostgarten-level-daten](rostgarten-level-daten.md) – ADR-003: Gitter und Creep-Weg aus `.amigo`-Datei | todo | kippfels-level-daten |
| 16 | [feste-ebenen](feste-ebenen.md) – ADR-003: Das Level kennzeichnet feste Ebenen, die Welten fragen die Engine | todo | rostgarten-level-daten |
| 17 | [weitere-ebenen](weitere-ebenen.md) – ADR-003: Ebenen, die eine Welt nicht kennt, zeichnet die Engine | todo | feste-ebenen |
| 18 | [knochenhain](knochenhain.md) – Welt 9: Survival mit Tag und Nacht | implemented | frequenz |
| 19 | [parlament](parlament.md) – Welt 10: Taktik auf dem Raster | implemented | knochenhain |
| 20 | [glaszeit](glaszeit.md) – Welt 11: Rätsel mit drei Zeitebenen | implemented | parlament |
| 21 | [inverser-meridian](inverser-meridian.md) – Welt 12: Lügen durchschauen, Orin vergeben | implemented | glaszeit |
| 22 | [archiv](archiv.md) – Welt 13: Roguelike-Finale, Vela und die Enden | implemented | inverser-meridian |
| 23 | [orins-tagebuch](orins-tagebuch.md) – Orins sieben Tagebucheinträge im Journal | implemented | glaszeit |
| 24 | [mark-salbe](mark-salbe.md) – Heilmittel aus dem Knochenhain, wirkt in jeder Welt | implemented | knochenhain |
| 25 | [sprites-glaszeit-archiv](sprites-glaszeit-archiv.md) – Bessere Sprites für Welt 11 und 13 | implemented | glaszeit, archiv |
| 26 | [sprites-kippfels-frequenz](sprites-kippfels-frequenz.md) – Bessere Sprites für Welt 2 und 8 | implemented | sprites-glaszeit-archiv |
| 27 | [sprites-kacheln-rostgarten-kabinett-meridian](sprites-kacheln-rostgarten-kabinett-meridian.md) – Bessere Kacheln für Rostgarten, Kabinett, Meridian | implemented | sprites-kippfels-frequenz |
| 28 | [sprites-objekte-rostgarten-kabinett](sprites-objekte-rostgarten-kabinett.md) – Bessere Figuren und Objekte für Rostgarten und Kabinett | implemented | sprites-kacheln-rostgarten-kabinett-meridian |
| 29 | [sprites-sporenwolke-meer](sprites-sporenwolke-meer.md) – Bessere Kacheln und Pilze für die Sporenwolke, Wasser für das Meer | implemented | sprites-kacheln-rostgarten-kabinett-meridian |
| 30 | [sprites-amboss](sprites-amboss.md) – Bessere Schmiedehalle für den Amboss | implemented | sprites-kippfels-frequenz |
| 31 | [sprites-meridian](sprites-meridian.md) – Unterscheidbare Figuren, Brunnen und Portal im Meridian | implemented | sprites-kacheln-rostgarten-kabinett-meridian |
| 32 | [sprites-gemini](sprites-gemini.md) – Gemini-Entwürfe als Sprites übernehmen | todo | sprites-meridian, sprites-amboss, sprites-sporenwolke-meer |
| 33 | [replays](replays.md) – Eingaben der Referenzspieler aufzeichnen, Zustands-Hash, Golden-Tests, Rewind-Prüfung | todo | – |
| 34 | [tick-budget](tick-budget.md) – Update-Tick jeder Welt unter 2 ms im Headless-Smoke-Test | todo | – |
| 35 | [eingabe-einstellungen](eingabe-einstellungen.md) – Aktionen aus `input.ron`, Gamepad, Einstellungsmenü (Sprache, Lautstärke, Tasten) | todo | – |
| 36 | [ton](ton.md) – Erzeugte Effekte (Oberfläche, Kippfels, Amboss, Kabinett) und die Weberin-Melodie | todo | eingabe-einstellungen |

## Backlog

Lücken, für die es noch keine Spec gibt (M3-Reihenfolge nach Scope-Plan §4):

- Grists Rezept-Crafting über alle Welten (`cross_world/crafting.rs`, Rezeptdaten)
- Symbionten-Fähigkeiten über Welten hinweg (Spielstandformat)
- Verdrahtung der `TODO(M3)`-Systeme (Licht, Spatial Audio, Post-Processing je Welt)
