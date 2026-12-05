# Sprite-Generatoren

Skripte, die Sprites des Spiels als `.aseprite` erzeugen. Die Grafik ist erzeugt, nicht von Hand
gezeichnet; die Skripte halten fest, wie sie entsteht, und erzeugen bei jedem Lauf dieselben Pixel
(feste Zufallszahlen).

| Skript | Erzeugt |
| ------ | ------- |
| `glaszeit.py` | `assets/sprites/glaszeit/` (Kacheln der drei Zeiten, Hindernisse, Samen, Kristalle) |
| `archiv.py` | `assets/sprites/archiv/` (Kacheln der Fragment-Räume, Schatten, Kern, Splitter, Kugel, Knoten, Ausgang, Vela) |
| `kippfels.py` | `assets/sprites/kippfels/` (Fels, Dornen, Abgrund-Hintergrund, Wegpunkt, Kristall, Anker) |
| `frequenz.py` | `assets/sprites/frequenz/` (Hintergrund, Lichtpunkt, Dissonanz, Static, Schüsse) |
| `kacheln.py` | Kachelblätter `rostgarten/tiles`, `kabinett/tiles`, `meridian/tiles` (auch im Inversen Meridian) |
| `objekte.py` | `rostgarten/` Creep, Kern, Türme; `kabinett/erinnerung` (mit Animationen) |
| `sporen_meer.py` | `sporenwolke/tiles`, `sporenwolke/pilz_0..2`, Wasser in `meer/tiles` (übrige Meer-Bilder unverändert übernommen) |
| `amboss.py` | `amboss/` Hintergrund, Amboss, Schlote |
| `meridian.py` | `meridian/` Brunnen, Portal; Orin, Händlerin, Wächter aus den Grundfiguren in `basis/` |
| `gemini.py` | übernimmt Geminis Entwürfe (`docs/art/gemini/antwort/`) für die meisten Welten; läuft **nach** den Generatoren oben und überschreibt deren Ausgabe (Liste in `docs/specs/sprites-gemini.md`) |
| `pixel.py` | gemeinsame Helfer: Schattierung, Umriss, Rauschen, Schein, Speichern |
| `mcp.py` | kleiner MCP-Client für `pincel-mcp` |

## Aufruf

```sh
cd docs/art/generator
python3 glaszeit.py        # schreibt die Sprites und docs/art/glaszeit_vorschau.png
NUR_VORSCHAU=1 python3 archiv.py   # nur die Vorschau, ohne Dateien zu ändern
```

Nötig sind Python 3 mit `numpy` und `Pillow` und der MCP-Server von
[amigo-pincel](https://github.com/amigo-labs/amigo-pincel) (`pincel-mcp`), der die
`.aseprite`-Dateien schreibt. Sein Pfad kommt aus `PINCEL_MCP`, Vorgabe
`/home/user/amigo-labs/amigo-pincel/target/release/pincel-mcp`.

## Regeln, die Tests prüfen

`game/tests/consistency.rs` (Spec `sprites-glaszeit-archiv`):

- Name, Bildgröße und Bildzahl bleiben, damit die Welten die Dateien unverändert zeichnen.
- Bodenkacheln haben mindestens 8 Farben, keine Farbe deckt mehr als 60 %.
- Figuren und Objekte haben einen dunklen Umriss (mindestens 85 % der Randpixel) und mindestens
  6 Farben. Eine Form, die bis an den Bildrand reicht, hat dort keinen Umriss; also einen Pixel
  Abstand lassen.
