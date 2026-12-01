# ADR-002: Auflösung 640×360, 32-Pixel-Tiles und 64-Pixel-Figuren

## Status

Angenommen am 2026-12-01 (Entscheidung der Projektleitung im Gespräch), noch nicht umgesetzt.
Das Spiel läuft bis zur Umsetzung in 480×270 und zeichnet alles mit `draw_rect`.

## Kontext

Bisher gilt 480×270 als virtuelle Auflösung, und alle Welten zeichnen farbige Rechtecke. Im Repo lag
keine einzige Grafikdatei. Die vorhandenen Figurenblätter (Amigo, Grist, Orin) sind fein gezeichnet
und stark schattiert. Auf 16 oder 32 Pixel verkleinert gehen Gesicht und Kupferarm verloren.

Zwei Proben haben das gezeigt:

- `assets/sprites/amigo/`: Amigo aus dem Figurenblatt, auf 64 Pixel reduziert. In 480×270 ist er
  damit 24 % der Bildhöhe hoch, mehr als bei vergleichbaren Spielen.
- `docs/art/probe-640x360/`: dieselbe Figur im Meer bei 640×360 mit 32-Pixel-Tiles. Dort sind
  64 Pixel 18 % der Bildhöhe.

Die Engine setzt die Auflösung frei (`EngineBuilder::virtual_resolution`) und skaliert
standardmäßig ganzzahlig (`ScaleMode::PixelPerfect`). Sie lädt `.aseprite`-Dateien aus
`assets/sprites/` und registriert je Datei einen Sprite und je Tag eine Animation
(`sprites/amigo.aseprite` → Sprite `amigo`, Animationen `amigo/<tag>`), gezeichnet mit
`DrawContext::draw_animated`.

## Entscheidung

1. **Virtuelle Auflösung 640×360** statt 480×270.
2. **Tiles 32×32 Pixel** in gekachelten Welten statt 16×16.
3. **Figuren 64 Pixel hoch** in allen Welten (Amigo, NPCs, Gegner in Menschengröße).
4. **Sprites als `.aseprite`** unter `assets/sprites/`, mit Tags als Animationen. Bearbeitet werden
   sie in Pincel.
5. **Amigo trägt braune Jacke und grüne Hose**, der Kupferarm ist rechts.

## Begründung

- 640×360 skaliert ganzzahlig auf alle gängigen Bildschirme: ×3 auf 1080p, ×4 auf 1440p, ×6 auf 4K.
  480×270 trifft 1440p nur mit Faktor 5,33.
- Bei 640×360 bleiben 64-Pixel-Figuren unter 20 % der Bildhöhe und lassen Raum für die Welt.
- Es gibt noch keine echte Grafik im Spiel. Ein späterer Wechsel würde bedeuten, alles neu zu
  zeichnen.
- Die Engine liest `.aseprite` direkt. Es braucht kein eigenes Format und keinen Export-Schritt.

## Verworfene Optionen

- **480×270 mit 16- oder 32-Pixel-Figuren**: passt nicht zum Detailgrad der Figurenblätter.
- **480×270 mit 64-Pixel-Figuren**: die Figur füllt ein Viertel der Bildhöhe, zu wenig Übersicht.
- **Gemischte Figurengrößen (48 und 64)**: jede Figur müsste zweimal gepflegt werden.
- **Größere Figuren als 64 Pixel**: zu wenig Platz im Bild, und der Zeichenaufwand wächst mit der
  Fläche.

## Konsequenzen

- **Übersicht:** Bei 32-Pixel-Tiles sind 20 × 11 Felder sichtbar. Mit 16-Pixel-Tiles in 480×270
  waren es 30 × 17. Welten, die von Übersicht leben (Meer, Kabinett, Sporenwolke), brauchen
  angepasste Karten oder Werte. Ob das Schleichen im Meer so noch funktioniert, zeigt erst der
  Umbau.
- **Feste Zahlen im Code:** Elf Dateien rechnen mit 480, 270, 240 oder 135 (64 Stellen): Kamera,
  HUD, Loom, Dialoge und alle Welten. Sie verschwinden nicht in einem Schritt, sondern mit dem
  Umbau jeder Welt. Dort werden auch Reichweiten und Geschwindigkeiten in Pixeln neu bestimmt.
- **Seitenansicht auf Draufsicht-Karten:** Die Figurenblätter zeigen die Seitenansicht. In der Probe
  trägt das auch auf der Meer-Karte. Laufbilder nach oben und unten gibt es nicht.
- **Animationen:** Die Blätter liefern nur einzelne Posen. Fehlende Bilder (Laufzyklus, Blickrichtungen)
  müssen in Pincel gezeichnet werden.
- **Doku:** `AGENTS.md` nennt 480×270 als Konvention und wird mit Schritt 1 angepasst.
- **Kamera:** Die Engine-Kamera ist mittig verankert. Das Spiel muss sie setzen, sonst ist das Bild
  um einen halben Bildschirm verschoben.

## Umsetzung in Schritten

1. **Auflösung umstellen:** 640×360 setzen. Der alte Entwurfsbereich (480×270) bleibt erhalten und
   sitzt mittig im größeren Bild; Hintergründe und Karten füllen den Rand. Die Welten bleiben bei
   Rechtecken und ihren Tile-Größen. Dabei wird auch die Kamera richtig gesetzt (bisher nie
   gesetzt). Feature-Spec `docs/specs/aufloesung-640x360.md`.
2. **Meer als erste Welt:** 32-Pixel-Tiles, geladene Sprites, Amigo animiert. Eigene Feature-Spec,
   danach Playtest. Die Welt rechnet dann in vollen 640×360-Koordinaten, und ihre Reichweiten
   und Geschwindigkeiten in Pixeln werden dabei neu bestimmt.
3. **Weitere Welten** einzeln, in der Reihenfolge des Spec-Index.
