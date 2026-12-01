# Fenster-Prüfung in 1920×1080

Aufnahmen des echten Spiels (Debug-Build) in einem virtuellen Bildschirm: Xvfb mit 1920×1080 und
dem Software-Vulkan-Treiber lavapipe. Das ist kein echter Monitor und keine echte Grafikkarte, zeigt
aber Fensterinhalt, Skalierung und Schrift so, wie die Engine sie ausgibt.

- `titel.png`, `meridian.png`, `kippfels.png`: Stand nach der Umstellung auf 640×360
  (Spec `aufloesung-640x360`). Das Bild füllt 1920×1080 mit Faktor 3: Der Lebensbalken (80×8
  virtuelle Pixel) misst genau 240×24. Das HUD sitzt in den Bildecken.
- `vorher_kamera_fehler.png`: Stand davor (Commit 4a9748b, Fenster 960×540). Das Spiel erscheint nur
  im rechten unteren Viertel des Fensters, der Rest zeigt die Löschfarbe. Die Engine-Kamera war nie
  gesetzt.

Aufgefallen und noch offen: Umlaute fehlen in allen Texten („Die F den aller Welten“, „H ndlerin“,
„Zur ckspulen“).

So wiederholbar:

```sh
sudo apt-get install -y xvfb mesa-vulkan-drivers libvulkan1 x11-utils imagemagick xdotool
Xvfb :99 -screen 0 1920x1080x24 &
export DISPLAY=:99 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
./target/debug/threadwalker &
W=$(xdotool search --name Threadwalker | head -1)
xdotool windowmove $W 0 0 windowsize $W 1920 1080
xdotool key --window $W Return        # Tasten senden
import -window root aufnahme.png      # Bildschirmfoto
```
