---
status: todo
created: 2026-12-05
size: M
design: [../adrs/002-aufloesung-und-sprites.md, threadwalker-spec.md]
worlds: [meridian, inverser-meridian, kippfels, rostgarten, kabinett, meer, amboss, sporenwolke, frequenz, knochenhain, parlament, glaszeit, archiv]
---

# Gemini-Entwürfe als Sprites übernehmen

## Context

Gemini hat die Kontaktbögen aus `docs/art/gemini/` (Prompt `PROMPT.md`) neu gezeichnet. Geliefert
kamen 17 große JPEGs (2576 x 1438) mit Magenta-Grund, nicht im Pixelraster, teils mit
Beschriftungen, Rahmen und anderen Hintergründen. Sie liegen unverändert unter
`docs/art/gemini/antwort/`. Ein Import-Skript (`docs/art/generator/gemini.py`) macht daraus Sprites
in Originalgröße. Was nicht passt, bleibt beim bisherigen Sprite.

## Scope

**In:**
- Import-Skript: Ausschnitt je Sprite, Magenta freistellen (nur vom Rand her erreichbares
  Magenta), flächengemittelt verkleinern, Palette auf höchstens 32 Farben (Hintergründe 64),
  dunkler Rand innerhalb der Form (außer Licht), Tiles mittig quadratisch und voll deckend.
- Übernommen (Name: Gemini-Vorlage):
  - Meridian: `tiles` (Pflaster 0–2, dunkle Mauer 3–4, Dach 5), `brunnen`, `portal`, `orin`,
    `haendlerin`, `waechter`.
  - Inverser Meridian: `bank`, `truhe`.
  - Kippfels: `tiles` (Fels 0–2, Dornen 3), `hintergrund`, `wegpunkt`, `kristall`, `anker`,
    `anker_nah`.
  - Rostgarten: `tiles` (Erde 0–3, Pfad 4–5), `creep`, `kern`, `turm`, `turm_verbunden` (Gemini
    zeichnete ein Turmpaar mit Blitz; genommen wird der freie Turm, aufgehellt mit leuchtendem
    Kristall).
  - Kabinett: `tiles` (Dielen 0–3, Bild 3 = Bild 2 gespiegelt, Schrank 4, Türen 5–6),
    `erinnerung`, `schnitt`.
  - Meer: `tiles` 0–9, `wache`, `laterne_an`, `laterne_aus`, `koralle`, `steg_schatten`.
  - Amboss: `hintergrund` (Ränder mit Geminis Zeilennummern weg, der gemalte Amboss durch das
    gespiegelte Nachbarstück ersetzt, Bodenkante auf Zeile 247), `werkstueck_0..2`.
  - Sporenwolke: `tiles`, `pilz_0..2`, `symbiont_0..2` (Gemini lieferte je ein Bild; Bild 1 ist
    dasselbe, 2 Pixel höher, also ein Hüpfer).
  - Frequenz: `hintergrund` (Schallringe außen, Geminis Spektrogramm mit Rahmen genau aufs
    Spielfeld 480 x 270 bei 80, 45), `licht`, `dissonanz`, `static`, `schuss_stark`,
    `schuss_schwach` (Schüsse um 90° gedreht, Kopf nach oben).
  - Knochenhain: `tiles` 0–2 und 5, `barrikade`, `feuer`, `wurzel`.
  - Parlament: `sevra`, `spaeher`, `sturm`, `heiler`, `bomber`, `schatten`.
  - Glaszeit: `kristall_kind` (Ei mit Kind), `kristall_klang` (Edelstein auf Goldsockel).
  - Archiv: `tiles`, `ausgang`, `datenkugel`, `kern`, `knoten`, `schatten`, `schatten_gold`,
    `splitter`.

- Angeglichen (keine passende Gemini-Vorlage, aber im Gemini-Stil nachgezogen, damit jede Welt in
  sich stimmig ist):
  - `sporenwolke/koeder_0..2`: Geminis roter Pilz, für Blau und Gelb im Farbton gedreht.
  - `sporenwolke/nest_0..2`: Geminis Glutnest, Glut im Farbton Rot/Blau/Gelb (spielwichtige
    Zuordnung bleibt).
  - `parlament/tiles`: Geminis Dielen aus dem Kabinett, wärmer, Lichtverlauf geglättet; das Nest ist
    Geminis Erdnest aus der Sporenwolke auf diesen Dielen.
  - `knochenhain/tiles` 3–4 (Knochenbaum, Tor) und `knochenhain/urbaum`: die alte Form
    (`docs/art/generator/basis/knochenhain_*.rgba`) auf Geminis Moos bzw. mit schattierten,
    gemaserten Knochen und dunklem Rand.
  - `archiv/vela`: Gemini zeichnete eine Laterne; Velas alte Form (`basis/archiv_vela.rgba`) mit
    gemasertem, schattiertem Mantel.

**Out (bleibt unverändert, mit Grund):**
- `amigo`: Referenz, laut Prompt nicht neu zu zeichnen; Geminis Bögen zeigen ihn fast gleich.
- `amboss/amboss`, `amboss/grist`, `amboss/schlot_an`, `amboss/schlot_aus`: auf ein gemaltes
  Szenenbild gesetzt, nicht freistellbar; im Fenster passen sie zu Geminis Halle.
- `glaszeit/samen`, `glaszeit/tiles`: Gemini lieferte Sanduhren, die keinem Sprite entsprechen; die
  Glaszeit-Kacheln sind unter sich stimmig und gut lesbar, eine Mischung aus Kacheln anderer Welten
  würde die Bedeutung (Fluss, Kluft, Brücke, Beet) verwischen.

## Acceptance criteria

- [ ] AC-01 (always): Jedes übernommene Sprite behält Namen, Bildgröße, Bildzahl und Animationen
  (Tags) der Datei davor.
- [ ] AC-02 (always): In keinem übernommenen Sprite bleibt ein deckendes Pixel in Magenta
  (Rot und Blau über 200, Grün unter 60). Violettes Leuchten innerhalb einer Form (das Portal des
  Archiv-Ausgangs) ist kein Magenta und bleibt.
- [ ] AC-03 (always): Übernommene Kachelblätter und Hintergründe sind voll deckend.
- [ ] AC-04 (always): Übernommene Figuren und Objekte haben einen dunklen Rand (mindestens 85 %
  der Randpixel mit Helligkeit unter 0,3) und mindestens 10 Farben; Licht (`frequenz/licht`,
  Schüsse, `kabinett/schnitt`, Werkstücke, die Dornenkachel) ist davon ausgenommen.
- [ ] AC-05 (always): Was nicht übernommen wird (Liste „Out“), bleibt pixelgleich.
- [ ] AC-10 (always): Angeglichene Sprites (Liste „Angeglichen“) behalten Größe und Bildzahl;
  Figuren und Objekte darunter (nicht die voll deckenden Kachelblätter) haben einen dunklen Rand
  wie AC-04; Köder und Nester behalten ihre Farbe: Nest und Köder 0 rot, 1 blau,
  2 gelb (mittlere Farbe der farbigen Pixel).
- [ ] AC-06 (always): Die Meer-Planken 4–7 sind warm (Rot über Blau), das Wasser 0–3 kühl
  (Blau über Rot); ersetzt sprites-sporenwolke-meer AC-05.
- [ ] AC-07 (always): Der Amboss-Hintergrund zeigt keinen zweiten Amboss: Um die Spielposition des
  Ambosses (x 292–348, y 201–247) weicht die mittlere Helligkeit höchstens 25 % von der der
  Streifen daneben (x 200–256 und 384–440) ab.
- [ ] AC-08 (always): Das Import-Skript erzeugt bei erneutem Lauf dieselben Pixel.
- [ ] AC-09 (manual): Im Fenster wirken Meridian, Rostgarten, Meer, Amboss, Sporenwolke, Frequenz,
  Parlament und Archiv mit den neuen Sprites stimmig; Figuren heben sich vom Boden ab, das HUD
  bleibt lesbar.

## Decisions

- Die bisherigen Generator-Specs (sprites-kippfels-frequenz, sprites-kacheln-…, sprites-objekte-…,
  sprites-sporenwolke-meer, sprites-amboss, sprites-meridian, sprites-glaszeit-archiv) bleiben mit
  ihren Eigenschafts-ACs gültig; die Gemini-Sprites müssen sie ebenfalls erfüllen. Zwei ACs hielten
  ausdrücklich die alten Bilder fest und werden ersetzt: sprites-sporenwolke-meer AC-05 (Planken
  unverändert) durch AC-06 hier, sprites-meridian AC-03 (Grundfigur bleibt) entfällt, weil Gemini
  drei verschiedene Menschen gezeichnet hat (Ziel jener Spec).
- Für die übernommenen Sprites ist `gemini.py` die Quelle. Ein erneuter Lauf eines alten
  Generators überschreibt sie; danach `gemini.py` erneut laufen lassen.
- Die Parlament-Einheiten sind bei Gemini Menschen statt Krähen. Übernommen auf ausdrücklichen
  Wunsch („nimm die Sprites“); die Texte sprechen weiter von Krähen.
- Nach der Sichtprüfung im Fenster: Der Rostgarten-Pfad wird auf 62 % abgedunkelt (Geminis
  Schotter war kaum vom Boden zu unterscheiden). Sporenwolke-Moos 0–3 und Knochenhain-Boden 0–2
  nehmen nur eine bzw. zwei gleichfarbige Gemini-Kacheln und deren Spiegelungen; Geminis
  verschiedenfarbige Böden im Wechsel ergaben ein Schachbrett. Die dunkle Sporenwolke-Kachel 5
  ist auf 30 % abgedunkelt (Vorgabe: fast schwarz).
- Auf Wunsch „alle Assets in sich stimmig“: Sprites ohne passende Vorlage werden im Gemini-Stil
  angeglichen statt alt gelassen (Liste „Angeglichen“). Die alten Formen liegen als rohe Bytes in
  `basis/`, damit ein zweiter Lauf nicht auf schon angeglichenen Dateien aufbaut (AC-08).
- Nicht nahtlose Kacheln (Geminis Kacheln haben eigene Fugen) werden nicht nachbearbeitet.

## Evidence

| AC | Test / Beleg | Status | Commit |
| -- | ------------ | ------ | ------ |
| AC-01 | `gemini_sprites_keep_size_frames_and_tags` (game/tests/consistency.rs); Liste aus den Dateien vor dem Import, prüft auch den Bildbereich jedes Tags (Gegenprobe: mit `meer/wache` `lauf` = Bild 1 rot, Fund des spec-check) | built | dc2ec5c |
| AC-02 | `gemini_sprites_have_no_magenta_left` | built | dc2ec5c |
| AC-03 | `gemini_sheets_and_backgrounds_are_opaque` | built | dc2ec5c |
| AC-04 | `gemini_figures_have_a_dark_edge`; dazu die Eigenschafts-Tests der älteren Sprite-Specs | built | dc2ec5c |
| AC-05 | `sprites_not_taken_from_gemini_stay` (Prüfsummen der 7 Dateien der Liste „Out“; gegengeprüft: byte-gleich mit `229a845`) | built | dc2ec5c |
| AC-06 | `meer_planks_are_warm_and_water_is_cool` | built | dc2ec5c |
| AC-07 | `amboss_background_has_no_painted_anvil`; Gegenprobe ohne Ausbessern: Fleck 0,153 gegen 0,091 daneben (rot), mit Ausbessern 0,097 | built | dc2ec5c |
| AC-08 | zweiter Lauf von `gemini.py`: md5 aller 65 Dateien gleich | built | dc2ec5c |
| AC-10 | `gemini_sprites_keep_size_frames_and_tags`, `gemini_figures_have_a_dark_edge` (Liste enthält die angeglichenen), `koeder_and_nests_keep_their_colours` | built | ea9b6b0 |
| AC-09 | `docs/art/fenster-1080p/*_gemini.png` (Meridian, Kippfels, Rostgarten, Kabinett, Meer, Amboss, Sporenwolke, Frequenz, Knochenhain, Parlament im Kampf, Glaszeit, Archiv); Abnahme durch einen Menschen offen | open | |

## Log

- 2026-12-06: spec-check NOT READY: Tag `lauf` der Meer-Wache umfasste nur noch Bild 1 (Wache lief starr); behoben, AC-01-Test prüft jetzt Bildbereiche. AC-09 wartet auf menschliche Abnahme.

- 2026-12-05: AC-01–AC-06 und AC-08 sind Eigenschafts-Leitplanken, die schon die alten Dateien
  hielten; rot vor den Korrekturen waren mit Geminis Rohausschnitten 11 ältere Eigenschafts-Tests
  (Umriss, Turm-Leuchten, dunkle Kachel, Static-Flackern, Tags `stand`/`lauf`) und AC-07 ohne
  Ausbessern des gemalten Ambosses.
