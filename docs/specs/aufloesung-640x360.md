---
status: todo
created: 2026-12-01
size: M
design: [../adrs/002-aufloesung-und-sprites.md Schritt 1, scope-vertical-slice-plan.md §4]
worlds: [meridian, kippfels, rostgarten, kabinett, meer, amboss, sporenwolke, frequenz]
---

# Auflösung 640×360 (ADR-002, Schritt 1)

## Context

ADR-002 legt 640×360 als virtuelle Auflösung fest. Schritt 1 stellt nur die Auflösung um. Die Welten
bleiben bei Rechtecken und ihren heutigen Tile-Größen. Jede Welt wird später einzeln auf 32-Pixel-
Tiles und Sprites umgebaut (Schritt 2 und 3).

Alle Bildschirme und Welten sind für 480×270 entworfen: 64 Stellen in elf Dateien rechnen mit 480,
270, 240 oder 135, dazu kommen viele feste Text- und HUD-Positionen. Schritt 1 fasst diese
Positionen nicht einzeln an. Stattdessen bleibt der alte Entwurfsbereich erhalten und sitzt mittig
im größeren Bild.

Beim Lesen der Engine ist außerdem ein Fehler aufgefallen: Die Engine-Kamera ist mittig verankert
und startet bei (0, 0). Das Spiel setzt sie nie und zeichnet ab der Ecke oben links. In einem Fenster
wäre das Bild damit um einen halben Bildschirm verschoben. Sichtbar geprüft ist das nicht, weil die
Cloud-Session kein Fenster hat. Die Engine rechnet aber eindeutig so (`Camera::view_rect`,
`Camera::world_to_screen`), und ihr `starter`-Beispiel setzt die Kamera ausdrücklich.

Begriffe:

- **Bild**: die virtuelle Auflösung, 640×360.
- **Entwurfsbereich**: das Rechteck von (0, 0) bis (480, 270), für das alle heutigen Layouts
  gezeichnet sind.
- **Sichtbereich**: das, was das Bild in Entwurfs-Koordinaten zeigt. Der Entwurfsbereich sitzt mittig
  darin, der Sichtbereich reicht also von (−80, −45) bis (560, 315).
- **Rand**: der Teil des Sichtbereichs außerhalb des Entwurfsbereichs, links und rechts je 80 Pixel,
  oben und unten je 45.
- **Kamera-Welt**: eine Welt, deren Karte größer als der Bildschirm sein kann und die Amigo mit
  einer Kamera folgt (Meridian, Kippfels, Kabinett, Meer, Sporenwolke).
- **Bildschirm-Welt**: eine Welt mit festem Layout ohne Kamera (Rostgarten, Amboss, Frequenz, der
  „Coming soon“-Platzhalter).

## Scope

### In scope

- Das Spiel startet mit 640×360 als virtueller Auflösung und einem Fenster von 1280×720.
- Die Kamera zeigt den Sichtbereich, sodass der Entwurfsbereich mittig im Bild sitzt.
- Kein Bildschirm zeigt im Rand ungefüllte Fläche: Hintergründe decken den ganzen Sichtbereich.
- Kamera-Welten zeichnen ihre Karte auch im Rand.
- Gemeinsame Konstanten für Bild, Entwurfsbereich und Sichtbereich statt verstreuter Zahlen für
  bildfüllende Flächen.
- Das HUD (Lebensbalken, Gold, Weltname, Genre) sitzt an den echten Bildecken.
- `AGENTS.md` nennt die neue Auflösung und den mittigen Entwurfsbereich.

### Out of scope

- 32-Pixel-Tiles und Sprites — because das sind Schritt 2 und 3 des ADR, je Welt eine eigene Spec.
- Neue Layouts für Titel, Loom, Dialoge, Journal und Inventar — because sie funktionieren mittig im
  Entwurfsbereich und werden mit der echten Grafik neu gestaltet.
- Das Spielfeld der Frequenz und der Schmiede-Aufbau im Amboss auf 640×360 strecken — because ihre
  Balancing-Werte in Pixeln hängen an 480×270 und werden mit dem Umbau der Welt neu bestimmt.
- Reichweiten und Geschwindigkeiten skalieren — because die Tile-Größen bleiben in diesem Schritt
  gleich, also bleiben auch die Verhältnisse gleich.
- Änderungen an der Engine — because die Engine ist für dieses Repo tabu, und sie kann alles Nötige.
- `systems/spatial_audio.rs` (halbe Bildbreite 240) — because das System ist `TODO(M3)` und nicht
  verdrahtet.

## Acceptance criteria

- [ ] AC-01 (always): Das Spiel hat gemeinsame Konstanten für Bild (640×360), Entwurfsbereich
  (480×270) und Sichtbereich. Der Programmstart nimmt die virtuelle Auflösung und die Fenstergröße
  (doppeltes Bild, 1280×720) aus diesen Konstanten und enthält dafür keine eigenen Zahlen.
- [ ] AC-02 (event): Wenn das Spiel initialisiert ist, dann zeigt die Kamera genau den Sichtbereich:
  das Rechteck von (−80, −45) bis (560, 315). Der Punkt (240, 135) liegt in der Bildmitte.
- [ ] AC-03 (always): In jedem dieser Zustände zeichnet das Spiel mindestens eine einzelne Fläche, die
  den ganzen Sichtbereich deckt (Deckkraft beliebig): Laden, Titel, Loom, Welt-Übergang, Pause, jede
  der acht gebauten Welten und der „Coming soon“-Platzhalter. Journal und Inventar sind Overlays
  über einem dieser Zustände und brauchen keine eigene Fläche.
- [ ] AC-04 (state): Solange in einer Kamera-Welt Karte unter einem Rand liegt, zeichnet das Spiel
  dort Karten-Felder. Geprüft am Kippfels beim Betreten: Die Karte ist 720 Pixel breit und reicht
  rechts über den Entwurfsbereich hinaus, also liegen Karten-Felder bei x ≥ 480. Wo die Karte endet, zeigt der Rand
  den Hintergrund der Welt.
- [ ] AC-05 (always): Das HUD zeichnet den Lebensbalken im linken oberen Rand: seine linke obere
  Ecke liegt höchstens 16 Pixel von der Ecke des Sichtbereichs (−80, −45) entfernt, in jeder
  Richtung.
- [ ] AC-06 (always): Im Spiel-Code steht keine Fläche mehr mit der festen Zahlenfolge
  `0.0, 0.0, 480.0, 270.0`. Ein Test durchsucht den Quelltext. Das ist nur eine Absicherung gegen
  Rückfälle; das eigentliche Verhalten prüft AC-03.
- [ ] AC-07 (always): Spielregeln und Karten bleiben unverändert: Alle bestehenden Tests der Welten
  laufen ohne Änderung ihrer erwarteten Werte durch.
- [ ] AC-08 (event): Wenn das Spiel headless durch Titel, Loom und alle acht Welten läuft (Update und
  Draw mit der neuen Bildgröße), dann tritt keine Panic auf.
- [ ] AC-09 (state, manual: braucht ein Fenster): Solange das Spiel in einem Fenster läuft, sitzt das
  Bild mittig und ist nicht um einen halben Bildschirm verschoben. Auf 1080p ist jedes Pixel ein
  gleich großer Block. Weltname und Genre stehen oben rechts im Bild, Gold unter dem Lebensbalken.

## Technical notes

- Die Kamera wird einmal bei der Initialisierung auf die Mitte des Entwurfsbereichs gesetzt
  (240, 135). In der Engine geprüft: Die Kamera steht im Modus `Fixed` still und bleibt zwischen
  `init` und dem Zeichnen erhalten, und `draw_text` läuft wie `draw_rect` durch die Welt-Kamera. Welten, die später auf volle 640×360-Koordinaten umgebaut werden, setzen die Kamera
  beim Zeichnen selbst (`DrawContext::set_camera_position`).
- Kamera-Welten rechnen weiter mit dem Bildmittelpunkt (240, 135). Nur ihr Sichtbarkeits-Test für
  Felder und ihr Hintergrund reichen jetzt über den ganzen Sichtbereich.
- Die Frequenz bekommt einen sichtbaren Rahmen um ihr Spielfeld, damit der Rand als Absicht lesbar
  ist. Dissonanzen erscheinen weiter am oberen Feldrand (y = 0) und brechen bei y = 270 durch.
- Die Loom-Positionen in `worlds.ron` bleiben unverändert.

## Edge cases

| Scenario | Expected behavior |
| -------- | ----------------- |
| Karte kleiner als das Bild (Meer: 512×288, Sporenwolke gleich) | Die ganze Karte ist sichtbar, der Rest des Sichtbereichs zeigt den Hintergrund der Welt |
| Kippfels: Karte nur 264 Pixel hoch | Oben und unten zeigt der Rand den Hintergrund, die Karte bleibt auf ihrer Höhe im Entwurfsbereich |
| Fenster kleiner als 640×360 | Die Engine skaliert passend herunter (bestehendes Verhalten der Engine) |
| Toasts und das Rewind-Overlay | Bleiben mittig im Entwurfsbereich; das Rewind-Overlay deckt den ganzen Sichtbereich |
| Bessi am Rand des Entwurfsbereichs | Wird normal gezeichnet, auch wenn sie in den Rand ragt |

## Assumptions

| Assumption | Reason | Risk |
| ---------- | ------ | ---- |
| Der Entwurfsbereich bleibt mittig statt jedes Layout neu zu setzen | Ein kleiner, überprüfbarer Schritt. Jede Welt wird ohnehin einzeln umgebaut | Titel, Loom und Menüs wirken bis dahin klein im größeren Bild |
| Fenster 1280×720 | Doppelte Bildgröße, passt auf übliche Bildschirme | Keine |
| Die Kamera-Verschiebung ist ein echter Fehler | Folgt aus dem Code der Engine und ihrem `starter`-Beispiel | Nicht im Fenster geprüft (AC-09) |

## Open questions

## Evidence

| AC    | Test | Status | Commit |
| ----- | ---- | ------ | ------ |
| AC-01 | `resolution_comes_from_shared_constants` (game/tests/consistency.rs) | built |        |
| AC-02 | `camera_shows_the_view_with_the_design_area_centred` (game/tests/smoke.rs) | built |        |
| AC-03 | `every_screen_fills_the_whole_view` (game/tests/smoke.rs) | built |        |
| AC-04 | `camera_world_draws_map_tiles_in_the_margin` (game/tests/smoke.rs) | built |        |
| AC-05 | `hud_health_bar_sits_in_the_top_left_corner_of_the_view` (game/tests/smoke.rs) | built |        |
| AC-06 | `no_fullscreen_rect_with_the_old_fixed_size` (game/tests/consistency.rs) | built |        |
| AC-07 | alle bestehenden Welt-Tests unverändert grün (`cargo test -p threadwalker --lib`, 84 Tests) | built |        |
| AC-08 | `every_screen_fills_the_whole_view` und die Smoke-Tests je Welt (game/tests/smoke.rs) | built |        |
| AC-09 | manual: Claude checked Bildlage, Faktor 3 und HUD-Ecken im virtuellen 1080p-Fenster (Xvfb, lavapipe), 2026-12-01; Aufnahmen in `docs/art/fenster-1080p/`. Auf echtem Monitor nicht geprüft | built |        |

## Decisions

- 2026-12-01: Umstieg auf 640×360 in Schritten, wie in ADR-002 beschlossen. Schritt 1 hält den alten
  Entwurfsbereich mittig, statt 64 Stellen und alle Text-Positionen einzeln umzurechnen.
- 2026-12-01 (Klärungsrunde): ADR-002 beschrieb Schritt 1 als „alle festen Bildschirmzahlen durch
  Konstanten ersetzen“ und nannte das Mitskalieren von Reichweiten ohne Schritt. Beides ist im ADR
  jetzt so gefasst wie hier: Schritt 1 hält den Entwurfsbereich mittig, skaliert wird beim Umbau
  jeder Welt.
- 2026-12-01 (Klärungsrunde): Die Position von Weltname, Genre und Gold lässt sich headless nicht
  prüfen, weil ohne Font kein Text in der Draw-Liste steht. Sie gehört deshalb zu AC-09.
- 2026-12-01 (spec-build): AC-04 wird am Kippfels geprüft statt am Kabinett. Im Kabinett sind Felder
  außerhalb des Lichtkreises unsichtbar, und Meridians Karte ist genau so groß wie der
  Entwurfsbereich.
- 2026-12-01 (spec-build): Die Smoke-Tests liefen im ersten roten Lauf nicht, weil der Lauf bei den
  Konsistenztests abbrach. Nachgeholt per Mutationsprobe: Ohne das Setzen der Kamera beginnt der
  Sichtbereich bei (−320, −180), und `camera_shows_the_view_with_the_design_area_centred` schlägt
  fehl. Ohne bildfüllenden Loom-Hintergrund schlägt `every_screen_fills_the_whole_view` fehl.
- 2026-12-01 (spec-build): Die Mutationsprobe bestätigt den Kamera-Fehler rechnerisch: Vor der
  Korrektur lag der Punkt (0, 0) in der Bildmitte, das Bild war also um einen halben Bildschirm
  verschoben. Im Fenster gesehen hat das niemand (AC-09).
- 2026-12-01 (spec-build): Sichtprüfung mit dem Behelfs-Renderer in 640×360 für Kippfels, Meer,
  Amboss und Frequenz: HUD in der Ecke, Layouts mittig, Rand gefüllt.
- 2026-12-01 (Fenster-Prüfung): Das Spiel lief im virtuellen 1080p-Fenster (Xvfb mit lavapipe). Die
  neue Fassung füllt das Bild mit Faktor 3, der Lebensbalken misst genau 240×24 Pixel, das HUD sitzt
  in den Ecken. Der Stand vor der Korrektur zeigt das Spiel nur im rechten unteren Viertel: Der
  Kamera-Fehler ist damit auch sichtbar belegt. Die Annahme „nicht im Fenster geprüft“ gilt nur noch
  für einen echten Monitor.
- 2026-12-01 (Fenster-Prüfung): Neu gefunden und nicht Teil dieser Spec: In allen Texten fehlen die
  Umlaute. Ursache noch nicht untersucht.
