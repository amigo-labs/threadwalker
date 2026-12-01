# Amigo: Sprite-Grundlage in 64 Pixel (noch nicht im Spiel verdrahtet)

Aus dem Figurenblatt „AMIGO“ (braune Jacke, grüne Hose, Kupferarm) ausgeschnitten und auf
64 Pixel Höhe reduziert. Gedacht als Grundlage zum Nacharbeiten in Pincel, nicht als fertiges
Asset.

- `amigo.aseprite`: 64×64, vier Frames, Tags `stand` (Frame 0), `lauf` (1–2), `sprung` (3).
  Die Füße stehen unten mittig. Palette mit 32 Farben plus Transparenz.
- `amigo_sheet.png` und `amigo_sheet.json`: Sprite-Sheet (256×64) mit Frame-Rechtecken im
  Aseprite-Format.
- `vorschau/amigo_sheet_x6.png`: das Sheet sechsfach vergrößert.
- `vorschau/amigo_im_bild.png`: die vier Posen im Bildformat des Spiels (480×270, doppelt
  vergrößert). Links daneben zum Vergleich der 16-Pixel-Amigo aus der Meer-Stilprobe.

So entstanden: Hintergrund vom Rand her gefüllt und entfernt, das Original auf die Palette
reduziert, dann je Zielpixel die häufigste Farbe genommen (hält Outlines und Akzente schärfer als
Mitteln). Geschrieben mit `pincel-mcp`.

Bekannte Schwächen:

- Gesichter sind nur angedeutet (Augen ein bis zwei Pixel), in den Laufbildern unruhig.
- Der Kupferarm ist dunkel und geht in der Jacke fast unter.
- Die Vorlage hat nur zwei Laufbilder mit fast gleicher Beinstellung. Ein Laufzyklus braucht
  mindestens vier.
- Es gibt nur die Seitenansicht nach rechts. Für Welten in Draufsicht fehlen Ansichten.
