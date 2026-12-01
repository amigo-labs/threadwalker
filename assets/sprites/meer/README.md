# Meer: Sprite-Vorschlag (noch nicht im Spiel verdrahtet)

Stilprobe für echte Pixel-Art statt farbiger Rechtecke. Das Spiel zeichnet das Meer weiterhin mit
`draw_rect`; diese Dateien sind die Grundlage für die Entscheidung über den Stil.

- Zwei Paletten mit denselben Zeichnungen: `a-nebel/` (kühl, neblig) und `b-abendlicht/` (warm,
  violett).
- Je Sprite eine `.aseprite`-Quelle (in Pincel öffnen und nacharbeiten) und ein PNG-Export.
- Alle Sprites sind 16×16 Pixel, Bessi 8×8. Die Palette hat 19 Farben plus Transparenz.
- `vorschau/` zeigt beide Varianten als Szenenbild mit der echten Meer-Karte (480×270, doppelt
  vergrößert). Die Bilder sind aus den PNGs zusammengesetzt, nicht aus dem Spiel aufgenommen.

| Datei | Inhalt |
| ----- | ------ |
| `wasser` | Wasser-Tile |
| `steg` | Steg und Floß |
| `steg_verborgen` | aufgedeckter verborgener Steg |
| `haus` | Hausdach (sperrt und verdeckt die Sicht) |
| `laterne_aus`, `laterne_an` | Laterne, `an` ist der aktive Checkpoint |
| `koralle` | Tiefenkoralle (Ziel) |
| `amigo` | Amigo mit Kupferarm |
| `wache` | ein Vergesslicher |
| `bessi` | Bessi |

Erzeugt mit `pincel-mcp` (Werkzeuge `doc.new`, `palette.set`, `draw.pixels`, `doc.save`,
`export.png`). Offen: Animationen (Laufen, Wasser), Blickrichtungen, der Sichtkegel der Wachen und
das Laden der Sprites im Spiel.
