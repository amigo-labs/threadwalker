# Audio

Das Spiel hat einen ersten, im Spiel selbst erzeugten Satz Töne (Spec `ton`, `game/src/sound.rs`):
Effekte für die Oberfläche, für Kippfels, Amboss und Kabinett, dazu die Weberin-Melodie als
Schleife in Titel, Loom und Meridian. Das sind Platzhalter wie die erzeugten Sprites; sie entstehen
beim Start im Speicher, es gibt keine Audiodateien im Repository. Spatial Audio ist `TODO(M3)`.

Dieser Ordner bereitet die gelieferten Assets vor, die den Platzhalter-Satz ablösen sollen. Sie
sollen später unter `assets/audio/` liegen. Die Tonfolge in der Tabelle unten liest ein Test
(`ton_ac02_the_melody_is_the_weberin_melody_of_the_readme`) und vergleicht sie mit der Melodie im
Spiel; wer die Tabelle ändert, ändert `WEBERIN` in `game/src/sound.rs` mit.

| Datei | Inhalt |
| ----- | ------ |
| `gemini-prompt.md` | Das Audio-Briefing: Klangidentität, technische Vorgaben, alle Assets je Welt |
| `gemini-antwort.md` | Geminis Antwort darauf: je Asset ein Generierungs-Prompt, am Ende eine Tabelle. Audio hat Gemini nicht erzeugt |
| `manifest.tsv` | Alle 267 erwarteten Dateien aus Geminis Tabelle: Pfad, Typ, Kanäle, BPM, Schläge pro Takt, Loop-Takte, streng (Rhythmus-Stück) |
| `weberin.py` | Erzeugt die Vorlage der Weberin-Melodie (siehe unten) |
| `weberin.mid` | Melodie und Akkorde als MIDI, 70 BPM, 4/4, G-Dur |
| `weberin_melodie.mp3` | Nur die Melodie, gezupfte Saite mit Hall |
| `weberin_skizze.mp3` | Melodie, Pad und Bandrauschen |
| `pruefen.py` | Prüft gelieferte Dateien gegen das Manifest |

## Die Weberin-Melodie

Das Leitmotiv des Spiels (`drehbuch-umsetzung.md` §1.3). Die Weberin in Meridian summt es, Bessi
summt es, in der Frequenz liegt es kaum hörbar im Mix, im geheimen Ende fügt es sich zusammen.
Tonfolge nach Gemini, G-Dur, 4/4, jede Note ein Viertel, wo nicht anders angegeben:

| Takt | Akkord | Melodie |
| ---- | ------ | ------- |
| 1 | G | d' h' a' g' |
| 2 | e | e' g' a' h' |
| 3 | C – D | c'' h' a' g' |
| 4 | Dsus4 – D | a' (ganze Note) |
| 5 | G | d' h' a' g' |
| 6 | H7 – e | fis' g' a' h' |
| 7 | **c** | c'' es'' d'' b' (die traurige Wendung) |
| 8 | D7 – G | a' g' (je eine halbe Note, offen) |

Ein Musik-Generator spielt eine Tonfolge, die nur im Prompt steht, nicht nach. Damit jede Variante
dieselbe Melodie trägt, gehört die Vorlage als Datei dazu: `weberin_melodie.mp3` als Melodie- oder
Audio-Referenz hochladen, wo das Werkzeug das erlaubt, oder `weberin.mid` in einer DAW mit eigenem
Instrument einspielen.

`weberin_skizze` ist als Loop gerendert (der Hall läuft vom Ende in den Anfang über). Die MP3 hat
vorne und hinten Encoder-Stille, loopt also nicht sauber; die nahtlose WAV erzeugt `weberin.py`:

```sh
python3 docs/audio/weberin.py   # braucht numpy, für die MP3s ffmpeg; WAVs bleiben lokal
```

## Gelieferte Dateien prüfen

Fertige Dateien kommen nach `assets/audio/` (Ordner und Namen wie im Manifest). Dann:

```sh
python3 docs/audio/pruefen.py --nur-vorhandene   # was schon da ist
python3 docs/audio/pruefen.py                    # alles, fehlende Dateien sind Fehler
python3 docs/audio/pruefen.py music/amboss.ogg   # einzelne Dateien
```

Das Skript braucht ffmpeg und numpy. Es prüft:

- **Format:** OGG Vorbis für Musik, Ambience und Stimme, WAV 16 Bit für Effekte, 44,1 kHz,
  Stereo oder Mono wie im Manifest; Dateinamen nur mit Kleinbuchstaben, Ziffern und Unterstrich.
- **Pegel:** Spitze höchstens -1 dBFS. Musik -14 LUFS, Ambience -24 LUFS; ab 2 LU Abweichung ist
  das ein Fehler.
- **Effekte:** Der Ton beginnt spätestens nach 5 ms.
- **Loops:** kein Sprung an der Nahtstelle, kein Ausblenden am Ende. Loop-Musik soll genau
  Takte × Schläge × 60 / BPM lang sein, sonst passt das Überblenden der Varianten nicht
  (z. B. `meer` und `meer_entdeckt`); das ist eine Warnung.
- **Rhythmus-Stücke** (`amboss`, `frequenz_1` bis `frequenz_3_static` und deren Stems): Länge auf
  5 ms genau. Der erste Schlag liegt bei 0, gemessen im Bassband. Das Tempo wird aus dem Signal
  geschätzt (höchstens 0,25 BPM daneben). Die Schläge müssen sich über die ganze Länge auf dem
  Raster stapeln; zwischen erster und zweiter Hälfte darf sich das Raster höchstens um 15 ms
  verschieben. Das Spiel rechnet den Beat selbst mit 60 Ticks pro Sekunde (Amboss 100 BPM,
  Frequenz 100/120/150 BPM); KI-Musik hält das Tempo oft nicht genau.

Rückgabewert 1 bei einem Fehler. An synthetischen Dateien geprüft: Ein sauberes Stück besteht.
Erkannt werden 0,4 BPM zu schnell, ein Tempo, das von 100 auf 101,5 BPM driftet, ein Auftakt von
einem halben Schlag, falsches Tempo, Mono statt Stereo, zu leise und Stille vor einem Effekt.
