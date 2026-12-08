# CREDITS

Herkunft der Assets von Threadwalker. Aufgeführt ist nur, was sich im Repository belegen lässt; wo
die Quelle dort nicht steht, ist das vermerkt.

## Im Projekt entstanden

| Asset | Wo | Wie entstanden |
| ----- | -- | -------------- |
| Sprites und Kachelblätter der Welten | `assets/sprites/<welt>/` | Erzeugt, nicht von Hand gezeichnet: Python-Skripte in `docs/art/generator/` (ein Skript je Welt oder Gruppe, feste Zufallszahlen, dieselben Pixel bei jedem Lauf) schreiben die `.aseprite`-Dateien über `pincel-mcp` aus [amigo-labs/pincel](https://github.com/amigo-labs/pincel). Die Tabelle in `docs/art/generator/README.md` ordnet jedes Skript seinen Dateien zu |
| Sprites nach Gemini-Entwürfen | `assets/sprites/` (Liste in `docs/specs/sprites-gemini.md`) | Entwürfe eines Bildmodells (Google Gemini) zu den Kontaktbögen und dem Prompt in `docs/art/gemini/`; die Antworten liegen in `docs/art/gemini/antwort/`. `docs/art/generator/gemini.py` verkleinert sie auf Originalgröße und überschreibt die Ausgabe der Generatoren |
| Amigo (Spielfigur) | `assets/sprites/amigo.aseprite`, Grundlage in `docs/art/amigo/` | Aus einem Figurenblatt „AMIGO“ ausgeschnitten, auf 64 Pixel Höhe und 32 Farben reduziert (`docs/art/amigo/README.md`). Woher das Figurenblatt stammt, steht nicht im Repository |
| Grundformen einzelner Sprites | `docs/art/generator/basis/*.rgba` | Rohe RGBA-Bytes älterer Stände dieser Sprites (Meridian-Figuren, Vela, Bäume und Tor des Knochenhains), damit `meridian.py` und `gemini.py` bei jedem Lauf dieselbe Ausgabe erzeugen. Wie die ersten Stände entstanden, steht nicht im Repository |
| Level | `assets/levels/*.amigo` | Für das Spiel gebaut, im Editor der Engine bearbeitbar |
| Texte, Spieldaten | `assets/locale/`, `assets/data/` | Für das Spiel geschrieben |
| Drehbuch, Bilderbuch, Kinderbuch | `docs/scripts/` | Für das Spiel geschrieben |
| Weberin-Melodie (Leitmotiv) | `docs/audio/weberin.mid`, `weberin_melodie.mp3`, `weberin_skizze.mp3` | Die Tonfolge stammt aus der Antwort eines Sprachmodells (Google Gemini, `docs/audio/gemini-antwort.md`); `docs/audio/weberin.py` setzt sie als MIDI und rendert Melodie und Skizze mit einem eigenen Synthesizer (numpy), ohne fremde Samples |
| Audio-Briefing und Manifest | `docs/audio/gemini-prompt.md`, `gemini-antwort.md`, `manifest.tsv` | Briefing aus dem Projekt, Antwort von Google Gemini (Text, kein Audio) |
| Vorschauen und Fenster-Aufnahmen | `docs/art/` | Aus dem Spiel und den Generatoren erzeugt |

## Von Dritten

| Asset | Wo | Quelle | Lizenz |
| ----- | -- | ------ | ------ |
| Amigo Engine | Git-Dependency `amigo_engine` (`game/Cargo.toml`) | [amigo-labs/werft](https://github.com/amigo-labs/werft) | MIT oder Apache-2.0 (Lizenzdateien im Engine-Repository) |
| Spielschrift `threadwalker_pixel.ttf` | `assets/fonts/` | Die 5×7-Pixelschrift AmigoPixel der Engine (95 ASCII-Zeichen), von `assets/fonts/erweitern.py` um 14 Zeichen ergänzt (Umlaute, ß, Gedankenstriche, Anführungszeichen, …, ×) | wie die Engine: MIT oder Apache-2.0 |
| Rust-Bibliotheken | `game/Cargo.toml` | `ron`, `serde`, `serde_json`, `rustc-hash`, für Tests `winit`; dazu die Abhängigkeiten der Engine | je Crate, siehe crates.io |

## Lizenz dieses Repositories

MIT (`LICENSE`), soweit möglich: für den Code und für alles unter „Im Projekt entstanden“. Die
Einträge unter „Von Dritten“ behalten ihre eigene Lizenz; die Spielschrift ist eine Bearbeitung der
Engine-Schrift und steht wie diese unter MIT oder Apache-2.0.

Nicht belegt und deshalb vor einer Weitergabe zu klären: die Herkunft des Figurenblatts „AMIGO“ und
der ersten Stände in `docs/art/generator/basis/`. Für die Entwürfe und Texte von Google Gemini
gelten zusätzlich dessen Nutzungsbedingungen; dieses Repository kann dazu nichts zusichern.
