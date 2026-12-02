# Fenster-Prüfung in 1920×1080

Aufnahmen des echten Spiels (Debug-Build) in einem virtuellen Bildschirm: Xvfb mit 1920×1080 und
dem Software-Vulkan-Treiber lavapipe. Das ist kein echter Monitor und keine echte Grafikkarte, zeigt
aber Fensterinhalt, Skalierung und Schrift so, wie die Engine sie ausgibt.

- `titel.png`, `loom.png`, `meridian.png`, `kippfels.png`: Stand nach der Umstellung auf 640×360
  (Spec `aufloesung-640x360`). Das Bild füllt 1920×1080 mit Faktor 3: Der Lebensbalken (80×8
  virtuelle Pixel) misst genau 240×24. Das HUD sitzt in den Bildecken. `meridian.png` und
  `kippfels.png` stammen von vor der Schrift-Korrektur.
- `amboss.png`, `sporenwolke.png`, `frequenz.png`: drei der neuen Welten nach den Korrekturen aus
  dieser Prüfung (eigene Schrift mit Umlauten, HUD-Zeilen und Hinweise im Rand, Grists Text
  umbrochen).
- `sporenwolke_sprites_koeder.png`, `sporenwolke_sprites_leuchter.png`: die Sporenwolke nach dem
  Umbau (ADR-002 Schritt 3): Köder mit rotem Abstandsring; Leuchter gebunden, Durchgang hell.
- `frequenz_sprites.png`: die Frequenz nach dem Umbau, Phase 1 mit einem starken und einem
  schwachen Schuss.
- `kabinett_sprites.png`: das Kabinett nach dem Umbau, Schnitt gegen eine Erinnerung im Licht
  des Lebend-Samens.
- `kippfels_sprites_flug.png`, `kippfels_sprites_decke.png`: der Kippfels nach dem Umbau mit dem
  flacheren Level: Amigo im Flug nach dem Umkehren und kopfüber an der Decke.
- `meridian_sprites_platz.png`, `meridian_sprites_dialog.png`: Meridian nach dem Umbau, Amigo bei
  der Händlerin am Brunnen, mit Ansprech-Hinweis und im Dialog.
- `rostgarten_sprites_welle.png`, `rostgarten_sprites_kern.png`: der Rostgarten nach dem Umbau
  (Gitter 32×18, die Kamera folgt dem Cursor): erste Welle oben; Kern mit Amigo unten links.
- `editor_palette.png`, `editor_figuren.png`: der Editor mit den echten Kacheln des Kabinetts in der
  Palette und mit den Figuren-Typen der Welt im Figuren-Werkzeug.
- `sporenwolke_level_editor.png`: die Sporenwolke aus `assets/levels/sporenwolke.amigo` im Editor
  (File → Open).
- `kabinett_level_gemalt.png`: zwei im Editor gemalte Möbelfelder im laufenden Spiel (danach
  wieder zurückgesetzt).
- `kabinett_level_spiel.png`, `kabinett_level_editor.png`: das Kabinett aus `assets/levels/kabinett.amigo`
  (ADR-003) und der Editor der Engine darüber (F9, `--features editor`).
- `amboss_sprites.png`: der Amboss nach dem Umbau auf Sprites (ADR-002 Schritt 3), Grist ruft das
  erste Muster.
- `meer_sprites_start.png`, `meer_sprites_lauf.png`, `meer_sprites_blick.png`: das Meer nach dem
  Umbau auf 32-Pixel-Felder und geladene Sprites (ADR-002 Schritt 2): Start, Amigo im Lauf, der
  Blick ins Wasser mit aufgedecktem Steg.
- `vorher_kamera_fehler.png`: Stand vor der Umstellung (Commit 4a9748b, Fenster 960×540). Das
  Spiel erscheint nur im rechten unteren Viertel des Fensters, der Rest zeigt die Löschfarbe. Die
  Engine-Kamera war nie gesetzt.

In dieser Prüfung gefunden und behoben:

- Umlaute fehlten in allen Texten: Die eingebaute Engine-Schrift kennt nur ASCII.
- HUD-Zeilen und Steuerungshinweise lagen auf der Karte.
- Grists Einführungstext lief aus dem Kasten, das Genre stieß an den Bildrand.

Aufgefallen und offen: Farben aus `Color::new` erscheinen heller als gesetzt (die Engine behandelt
sie als linear und gibt sRGB aus). Für geladene Sprites ist das voraussichtlich kein Thema.

Spielstand mit allen Schlüssel-Items: im Loom F5 drücken, in
`~/.local/share/threadwalker/saves/slot_0/data.json` die Items ergänzen, die CRC32 der Datei in
`meta.json` eintragen (`zlib.crc32`), dann F9 (mit `--features editor`: F8).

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
