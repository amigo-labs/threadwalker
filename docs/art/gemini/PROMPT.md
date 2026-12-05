# Prompt für Gemini: Sprites von Threadwalker verbessern

Alle 81 Sprites des Spiels, Stand 2026-12-05, als Kontaktbögen in diesem Ordner. Gemini (Bildmodell)
soll sie neu zeichnen, ohne dass sich am Spiel etwas ändern muss: gleiche Namen, gleiche Größen,
gleiche Bildzahl, gleiche Bedeutung jedes Bilds.

## So benutzen

Eine Anfrage pro Welt. Jede Anfrage bekommt:

1. den **allgemeinen Teil** unten (immer gleich),
2. den **Block der Welt**,
3. als Bilder: `00_amigo.png` (Stil-Anker), den Bogen der Welt (`NN_<welt>.png`) und, falls
   vorhanden, `NN_<welt>_hintergrund.png`.

Die Bögen zeigen jedes Sprite 4-fach vergrößert (große 2-fach), Hintergründe in Originalgröße.
Beschriftung: `name  Breite x Höhe px  Bildzahl`, darunter „Bild 0, Bild 1 …“.

Ergebnis zurück ins Spiel: Die Bilder auf Originalgröße verkleinern (Nearest Neighbour), Magenta
freistellen, mit `docs/art/generator/pixel.py` (`save_all`) als `.aseprite` speichern. Danach
müssen die Tests in `game/tests/consistency.rs` grün bleiben.

---

## Allgemeiner Teil (in jede Anfrage kopieren)

```text
Du bist Pixel-Art-Künstler für das 2D-Spiel „Threadwalker“. Ich gebe dir Kontaktbögen mit den
aktuellen Sprites einer Welt. Zeichne jedes Sprite neu und besser, im Stil und Detailgrad der
Figur „Amigo“ (Bild 00_amigo.png). Amigo selbst bleibt unverändert; er ist die Referenz.

Das Spiel:
Multi-Genre-Pixel-Abenteuer, 13 Welten, jede ein anderes Genre. Amigo, ein Junge mit
Kupferarm (leuchtende türkise Adern), reist mit seiner Begleiterin Bessi durch den
„Loom“, ein Geflecht aus Fäden, das die Welten verbindet. Ton: melancholisch, warm,
handgemacht; leicht düster, nie grell. Virtuelle Auflösung 640 x 360, Kacheln 32 x 32,
Figuren 64 x 64, Ansicht von schräg oben bzw. von der Seite (je Welt angegeben).

Feste Regeln – ohne sie kann das Spiel die Bilder nicht benutzen:
1. Gleiche Pixelgröße wie angegeben (z. B. 32 x 32). Liefere jedes Sprite genau
   4-fach vergrößert (32 x 32 → 128 x 128), jedes Original-Pixel als 4 x 4-Block,
   ohne Kantenglättung, ohne Unschärfe, ohne Halbtöne zwischen Blöcken.
2. Echte Pixel-Art: harte Kanten, begrenzte Palette (höchstens ~24 Farben je Sprite),
   kein Verlauf aus hunderten Farben, keine Fotostruktur, kein Rauschen auf Pixelebene.
3. Hintergrund außerhalb der Form: reines Magenta #FF00FF (wird freigestellt).
   Kacheln und Hintergründe sind voll deckend und haben kein Magenta.
4. Figuren und Objekte: 1 Pixel dunkler Umriss (fast schwarz, leicht farbig), Licht von
   oben links, 3–4 Stufen Schattierung, ein heller Kantenlicht-Pixel oben links.
   Ausnahme: Licht, Schüsse, Leuchten – ohne dunklen Umriss.
5. Kacheln (32 x 32) müssen nahtlos aneinanderpassen, in jede Richtung, auch mit sich
   selbst. Keine Umrandung um die Kachel. Varianten einer Sorte (z. B. Boden 0–3) gleiche
   Grundfarbe und Helligkeit, nur andere Details.
6. Gleiche Bildzahl und Reihenfolge. Bei Animationen (mehrere Bilder) bleibt die Figur an
   derselben Stelle stehen; nur die Bewegung ändert sich.
7. Füße/Fußpunkt unten im Bild, die Form nutzt das Feld so aus wie im Original
   (ein 32 x 48-Sprite ragt 16 Pixel über sein Feld hinaus).
8. Figuren und Objekte müssen sich klar vom Boden ihrer Welt abheben (Helligkeit oder Farbe).
9. Kein Text, keine Buchstaben, kein Logo im Bild.

Liefere jedes Sprite als eigenes Bild, benannt wie im Bogen (z. B. „kippfels_tiles_bild3.png“),
oder einen Bogen in genau derselben Anordnung wie meiner, mit 16 px Magenta-Abstand.
Wenn eine Regel mit „schöner“ kollidiert, gewinnt die Regel.
```

---

## Blöcke je Welt

### 00 – Amigo (nur Referenz)

`amigo` 64 x 64, 10 Bilder: 0–1 Stehen, 2–3 Gehen, 4–8 Laufen, 9 Sprung. **Nicht neu zeichnen.**
Er ist der Maßstab für Detailgrad, Umriss und Palette aller anderen Sprites.

### 01 – Meridian (Hub, Stadt zwischen den Fäden; Ansicht schräg von oben)

```text
Welt: Meridian, die Stadt im Zentrum des Loom. Warme Pflasterplätze, Fachwerk, ein Brunnen,
ein Portal in die anderen Welten. Ruhiger, sicherer Ort.
Sprites:
- meridian/tiles 32x32, 6 Bilder: 0–2 Pflaster (Varianten, warmgrau), 3–4 Stadtmauer am Rand
  (zwei Varianten, DUNKEL – auf ihr steht weiße HUD-Schrift, die lesbar bleiben muss),
  5 Dach (blau, Ziegel).
- meridian/brunnen 128x96: runder Brunnen mit Steinrand und Wasserstrahl in der Mitte.
- meridian/portal 96x96: steinerner Ring mit goldenen Nieten, darin ein leuchtender violetter Wirbel.
- meridian/orin 64x64: Orin, alter Gelehrter, Mantel, Schal, Buch unter dem Arm.
- meridian/haendlerin 64x64: die Händlerin, Kopftuch, Kiepe voller Waren auf dem Rücken, Beutel.
- meridian/waechter 64x64: der Wächter, Helm mit rotem Busch, Abzeichen, Gürtel, Speer.
Die drei Figuren sollen unterschiedliche Menschen sein (Alter, Statur, Gesicht), nicht dieselbe
Figur mit Zubehör. Sie werden im „Inversen Meridian“ getönt wiederverwendet.
```

### 02 – Inverser Meridian (Welt 12, Spiegelstadt; schräg von oben)

```text
Welt: der Inverse Meridian, ein verdrehtes Spiegelbild der Stadt; nutzt die Kacheln und
Figuren des Meridians getönt. Eigene Sprites:
- inverse_meridian/bank 32x32: Holzbank auf dem Platz.
- inverse_meridian/truhe 32x32: verschlossene Truhe (Vela hat darin ihren Archivar-Schlüssel).
```

### 03 – Kippfels (Welt 2, Plattformer mit Schwerkraft-Kippen; Seitenansicht)

```text
Welt: schwebende Steininseln über einem bodenlosen Abgrund. Die Schwerkraft kippt; Boden und
Decke sind beide begehbar. Kühle Violett- und Schiefertöne, Gravitit-Funken (türkis).
Sprites:
- kippfels/tiles 32x32, 4 Bilder: 0–2 Fels (Varianten, Schichten, Funken), 3 Dornen
  (rote Kristalldornen, nur im UNTEREN Teil der Kachel, oben durchsichtig = Magenta).
- kippfels/hintergrund 640x360: dunkler Abgrund mit fernen Insel-Silhouetten, deutlich
  DUNKLER als der Fels, damit die Plattformen vorn liegen.
- kippfels/wegpunkt 32x32: Steinmännchen mit kleinem türkisen Wimpel (Speicherpunkt).
- kippfels/kristall 32x32: blauer Kristall (Ziel des Levels).
- kippfels/anker 16x16: ferner Anker-Ring (matt), kippfels/anker_nah 16x16: derselbe Ring in
  Reichweite, golden leuchtend – deutlich heller als anker.
```

### 04 – Rostgarten (Welt 3, Tower Defense; schräg von oben)

```text
Welt: ein verrosteter Garten, Maschinen-Creeps laufen einen Pfad zum lebenden Baum (Kern).
Rostbraune Erde, Gras, Schrauben, Kupfer.
Sprites:
- rostgarten/tiles 32x32, 6 Bilder: 0–3 Erde (2 mit Gras), 4–5 Pfad (Schotter, DUNKLER als die
  Erde, klar als Weg erkennbar).
- rostgarten/creep 24x24, 2 Bilder (Laufen): rostiger Käfer-Automat mit Fühlern und Beinen.
- rostgarten/kern 32x48: der lebende Baum im Herzen des Gartens, grün glühendes Herz im Stamm.
- rostgarten/turm 32x40: Kupfer-Spulenturm mit DUNKLEM Kristall (frei).
- rostgarten/turm_verbunden 32x40: derselbe Turm, Kristall HELLBLAU leuchtend mit Funken
  (mit Nachbarn verbunden) – sichtbar heller als turm.
```

### 05 – Kabinett (Welt 4, Dungeon Crawler im Halbdunkel; schräg von oben)

```text
Welt: ein verlassenes Kuriositätenkabinett, Schubladenschränke, Dielen, Licht nur um Amigo.
Sprites:
- kabinett/tiles 32x32, 7 Bilder: 0–3 Dielen (Fugen, Nägel), 4 Schrankwand mit Messinggriffen,
  5 Ausgang geschlossen (Tür), 6 Ausgang offen (leuchtet grün-weiß, deutlich heller als 5).
- kabinett/erinnerung 32x32, 2 Bilder (Zucken): ein Geist aus Erinnerungen, violett, viele
  Augen; die Augen sind die hellsten Pixel (er erscheint im Halbdunkel).
- kabinett/schnitt 32x32: Bogen eines Arm-Schnitts (Licht, orange-weiß, ohne Umriss).
```

### 06 – Meer (Welt 5, Schleichen und Rätsel; schräg von oben)

```text
Welt: ein nächtliches Meer mit Holzstegen, Laternen und Geisterwachen. Dunkelblau, Holz, warmes
Laternenlicht.
Sprites:
- meer/tiles 32x32, 10 Bilder: 0–3 Wasser (Wellenkämme, Glitzern), 4–7 Steg (Holzplanken),
  8 Geistersteg (türkis, halb durchscheinend wirkend), 9 Dach (Schiefer).
- meer/wache 64x64, 2 Bilder (Stand, Lauf): Geisterwache, bläulich-grau, Laterne.
- meer/laterne_an 32x48 (brennt, warm), meer/laterne_aus 32x48 (kalt, dunkel).
- meer/koralle 32x32: rosa Koralle (Erinnerungsstück).
- meer/steg_schatten 32x7: dunkler Schattenstreifen unter einer Stegkante (halbtransparent wirkend,
  im Original dunkelblau).
```

### 07 – Amboss (Welt 6, Rhythmus-Handwerk; Seitenansicht)

```text
Welt: eine Schmiedehalle, der Schmied Grist schlägt einen Takt vor, Amigo schlägt nach.
Glut, Eisen, Ziegel, Ruß.
Sprites:
- amboss/hintergrund 640x360: Zeilen 0–67 Decke aus genieteten Eisenträgern (DUNKEL, dort steht
  HUD-Schrift), Zeilen 68–246 Hallenwand mit fernen Schloten und Glut, ab Zeile 247 Steinboden
  (heller als die Wand) mit Glutschein unter dem Amboss in der Mitte (x 320).
- amboss/grist 64x64: Grist, kräftiger Schmied, Schürze.
- amboss/amboss 56x46: Amboss auf Holzklotz, glühende Kante.
- amboss/schlot_an 20x96: gemauerter Schlot, oben Feuer; amboss/schlot_aus 20x96: kalt.
- amboss/werkstueck_0..2 22x5: drei Werkstücke (glühende Eisenstangen in drei Stufen).
```

### 08 – Sporenwolke (Welt 7, Sammeln; schräg von oben)

```text
Welt: ein Pilzwald voller Sporen. Moos, Wurzeln, Glutkappen, kleine Symbionten.
Sprites:
- sporenwolke/tiles 32x32, 8 Bilder: 0–3 Moosboden, 4 Dickicht (darauf steht ein Pilz),
  5 Dunkel (FAST SCHWARZ, unbeleuchtet), 6 Dunkel beleuchtet (warmes Glutlicht, heller als Moos),
  7 Geröll (Steine auf Moos).
- sporenwolke/pilz_0..2 32x48: drei verschiedene Pilzformen fürs Dickicht (Kuppel violett,
  Spitzhut türkis, Büschel rosa).
- sporenwolke/koeder_0..2 16x16: Köder-Pilzchen in Rot, Blau, Gelb.
- sporenwolke/nest_0..2 32x32: Erdnester mit Glutrand in Rot, Blau, Gelb.
- sporenwolke/symbiont_0..2 24x24, je 2 Bilder (Hüpfen): kleine runde Wesen mit Fühlern in
  Rot, Blau, Gelb.
Farbe Rot/Blau/Gelb gehört zusammen (Köder, Nest, Symbiont) und muss gleich bleiben.
```

### 09 – Frequenz (Welt 8, Rhythmus-Shmup; von oben)

```text
Welt: eine Welt aus Schall. Amigo ist hier ein Lichtpunkt; Dissonanzen greifen an; Boss „Static“.
Sprites:
- frequenz/hintergrund 640x360: das Spielfeld (480x270) sitzt bei x 80, y 45 mit Rahmen; innen
  sehr dunkles Spektrogramm aus Frequenzbändern, außen dunkle Schallringe. Dunkel halten.
- frequenz/licht 24x24: Amigo als Lichtpunkt (weißer Kern, cyan Schein, kein Umriss).
- frequenz/dissonanz 24x24, 2 Bilder: rotes zackiges Kratzwesen, die Bilder zucken gegeneinander.
- frequenz/static 48x40, 3 Bilder: Boss, chaotisches graues Fraktal mit Auge und Störstreifen;
  die drei Bilder sollen deutlich verschieden sein (Flackern).
- frequenz/schuss_stark 8x16 (türkis, hell), frequenz/schuss_schwach 4x10 (violett, klein).
  Licht, ohne Umriss.
```

### 10 – Knochenhain (Welt 9, Überleben; schräg von oben)

```text
Welt: ein Hain aus Knochenbäumen, Wurzeln kriechen nachts heran, ein Lagerfeuer schützt.
Fahles Grau-Grün, Knochenweiß, Feuerorange.
Sprites:
- knochenhain/tiles 32x32, 6 Bilder: 0–2 Boden, 3 Knochenbaum, 4 Tor, 5 Pfad.
- knochenhain/urbaum 64x96: der uralte Baum im Zentrum.
- knochenhain/feuer 32x48, 2 Bilder (brennt): Lagerfeuer.
- knochenhain/wurzel 32x32, 2 Bilder (kriecht): angreifende Wurzel mit grünem Kopf.
- knochenhain/barrikade 32x32: Barrikade aus Ästen und Knochen.
```

### 11 – Parlament (Welt 10, Rundentaktik; schräg von oben)

```text
Welt: das Parlament der Krähen, Nester und Äste in einer riesigen Baumkrone; Rundenkämpfe auf
einem Raster. Drei Fraktionen: Rabenschwarze, Dohlen, Elstern. Gegner sind Velas Schatten.
Sprites (diese sind am schwächsten – bitte deutlich ausarbeiten):
- parlament/tiles 32x32, 3 Bilder: 0–1 Boden (Ast-/Rindenbretter), 2 Nest (von oben, mit Mulde).
- parlament/sevra 32x32: Sevra, ein MENSCH (Kämpferin), roter Hut, grüner Mantel, Schwert.
- parlament/spaeher 32x32: Späher-Krähe mit gelber Feder.
- parlament/sturm 32x32: Sturmvogel, schwarze Krähe mit rotem Halstuch.
- parlament/heiler 32x32: Heilerin, helle Krähe mit weißem Kreuz.
- parlament/bomber 32x32: Bomber-Krähe mit orangem Beutel/Bombe.
- parlament/schatten 32x32: Velas Schatten, violette Schattenkrähe mit roten Augen (Gegner).
Jede Einheit auf einen Blick an Form und Farbe zu unterscheiden; alle schauen nach rechts.
```

### 12 – Glaszeit (Welt 11, Zeit-Rätsel; schräg von oben)

```text
Welt: ein Garten in drei Zeiten (Vergangenheit, Gegenwart, Zukunft) aus Glas.
Sprites:
- glaszeit/tiles 32x32, 11 Bilder: 0 Vergangenheit (warmer Sandstein mit Moos), 1 Gegenwart
  (kühler blauer Stein), 2 Zukunft (dunkle Leere mit Sternen),
  3 Mauer, 4 Fluss, 5 Hecke, 6 Tür, 7 Geröll, 8 Kluft, 9 Brücke, 10 Beet.
- glaszeit/samen 32x32: ein Samen, der in der Zukunft zur Brücke wächst.
- glaszeit/kristall_kind 32x48: Zeitkristall auf Sockel, darin ein Kind aus dem Fischerdorf;
  glaszeit/kristall_klang 32x48: derselbe Kristall, darin Lyras Klangwesen (goldene Schallringe).
  Amigo wählt eins von beiden – beide gleich groß und gleich wertig.
```

### 13 – Archiv der Gelöschten (Welt 13, Roguelike und Finale; schräg von oben)

```text
Welt: das Archiv, in dem Vela gelöschte Welten aufbewahrt. Kühles Blau, Gold, Datenlicht.
Sprites:
- archiv/tiles 32x32, 5 Bilder: 0 Boden (Sprung-Raum), 1 fest (Archivschränke mit Schubladen), 2 Flucht-Raum,
  3 Wacht-Raum, 4 Kern (Gespräch und Kampf).
- archiv/vela 96x96: Vela, die Archivarin (Endgegnerin), erhaben und traurig.
- archiv/kern 48x48: der Kern des Archivs.
- archiv/schatten 32x48, archiv/schatten_gold 32x48: Schattenwächter, normal und golden.
- archiv/splitter 32x32: Datensplitter; archiv/datenkugel 16x16: Geschoss (Licht, ohne Umriss).
- archiv/knoten 32x32: Knoten, den Amigo knüpft; archiv/ausgang 32x32: Ausgang.
```

---

## Liste aller Dateien

| Bogen | Inhalt |
| ----- | ------ |
| `00_amigo.png` | Amigo (Referenz) |
| `01_meridian.png` | Meridian |
| `02_inverse_meridian.png` | Inverser Meridian |
| `03_kippfels.png`, `03_kippfels_hintergrund.png` | Kippfels |
| `04_rostgarten.png` | Rostgarten |
| `05_kabinett.png` | Kabinett |
| `06_meer.png` | Meer |
| `07_amboss.png`, `07_amboss_hintergrund.png` | Amboss |
| `08_sporenwolke.png` | Sporenwolke |
| `09_frequenz.png`, `09_frequenz_hintergrund.png` | Frequenz |
| `10_knochenhain.png` | Knochenhain |
| `11_parlament.png` | Parlament |
| `12_glaszeit.png` | Glaszeit |
| `13_archiv.png` | Archiv |
