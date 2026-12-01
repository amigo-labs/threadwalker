# Amigo: Sprite-Grundlage in 64 Pixel (noch nicht im Spiel verdrahtet)

Aus dem Figurenblatt „AMIGO“ (braune Jacke, grüne Hose, Kupferarm) ausgeschnitten und auf
64 Pixel Höhe reduziert. Gedacht als Grundlage zum Nacharbeiten in Pincel, nicht als fertiges
Asset.

- `amigo.aseprite`: 64×64, zehn Frames, Palette mit 32 Farben plus Transparenz. Die Füße stehen
  unten mittig. Tags:
  - `stand` (Frames 0–1): Standbild und Atmen (Oberkörper einen Pixel tiefer).
  - `gehen` (2–3): die zwei Gehbilder aus dem Blatt mit brauner Jacke.
  - `lauf` (4–8): Laufzyklus aus dem Blatt mit grüner Jacke, auf braune Jacke und grüne Hose
    umgefärbt.
  - `sprung` (9).
- `amigo_sheet.png` und `amigo_sheet.json`: Sprite-Sheet (640×64) mit Frame-Rechtecken im
  Aseprite-Format.
- `vorschau/amigo_lauf.gif`, `vorschau/amigo_stand.gif`: die Animationen vierfach vergrößert.
- `vorschau/amigo_sheet_x4.png`: das Sheet vierfach vergrößert.
- `vorschau/lauf_vorschau.png`: Standbild und Laufzyklus nebeneinander.
- `vorschau/amigo_im_bild.png`: vier Posen im alten Bildformat 480×270.

So entstanden: Hintergrund vom Rand her gefüllt und entfernt, das Original auf die Palette
reduziert, dann je Zielpixel die häufigste Farbe genommen (hält Outlines und Akzente schärfer als
Mitteln). Geschrieben mit `pincel-mcp`.

Bekannte Schwächen:

- Gesichter sind nur angedeutet (Augen ein bis zwei Pixel), in den Laufbildern unruhig.
- Der Kupferarm ist dunkel und geht in der Jacke fast unter.
- Der Laufzyklus stammt aus einem anderen Blatt mit kleineren Figuren. Er ist etwas weicher
  gezeichnet als das Standbild, und die Stiefel sind beim Umfärben teils grün geworden.
- Die zwei Gehbilder haben fast dieselbe Beinstellung und taugen nicht als Zyklus.
- Es gibt nur die Seitenansicht nach rechts. Für Welten in Draufsicht fehlen Ansichten.
