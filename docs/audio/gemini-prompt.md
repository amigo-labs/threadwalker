Du bist Komponist und Sounddesigner für das Indie-Spiel THREADWALKER. Erzeuge das komplette Audio des Spiels: Musik, Ambiences und Soundeffekte. Arbeite die Liste unten Asset für Asset ab. Wenn du ein Asset nicht direkt als Audiodatei erzeugen kannst, schreib stattdessen einen präzisen Generierungs-Prompt dafür (Instrumente, Tempo, Tonart, Länge, Stimmung, Mix), den ich in ein Musik- oder SFX-Werkzeug geben kann.

## Das Spiel

Pixel-Art-Abenteuer in 640×360, 13 Welten, jede ein anderes Genre. Amigo (16, laut, schlechte Witze, insgeheim heimatlos) reist mit einem Arm aus lebenden Kupferfäden durch Welten, die eine Macht namens Vela löscht. An seiner Seite: Bessi, ein kleines leuchtendes Wesen aus den Erinnerungen gelöschter Welten. Bessi spricht nie, sie summt. Grundton des Spiels: melancholisch-warm mit Witz, nie zynisch. Die Welten verbindet das „Loom“, eine kosmische Webkarte aus leuchtenden Fäden.

## Klangidentität

- Handgemacht, leicht lo-fi, warm. Kein Chiptune-Kitsch, kein Hollywood-Bombast. Orientierung im Gefühl: kleine, persönliche Indie-Soundtracks mit echten Instrumenten und etwas Rauschen.
- Wiederkehrendes Kupfer-/Faden-Motiv für Amigos Arm: gezupfte, leicht metallische Saite mit Hall.
- **Leitmotiv „Die Weberin-Melodie“** (wichtigstes Musikstück des Spiels): ein schlichtes, wiegenliedartiges Thema, 8 Takte, singbar, in Dur mit einer traurigen Wendung am Ende (z. B. ein unerwarteter Moll-Akkord im vorletzten Takt). Es ist im Geheimen das Lied von Amigos Mutter; das wird nie gesagt, man soll es nur fühlen. Erfinde es zuerst und halte es in Noten oder als Tonfolge fest, denn es taucht in vielen Varianten auf (siehe unten). Bessi summt es, eine Weberin in der Hub-Stadt summt es, in der Frequenz-Welt steckt es kaum hörbar im Hintergrund, im Finale fügt es sich vollständig zusammen.

## Technische Vorgaben

- Musik: OGG Vorbis, 44,1 kHz, Stereo, ca. -14 LUFS integriert. Loops nahtlos (Ende geht ohne Klick und ohne Hallabriss in den Anfang über); gib für jeden Loop Länge in Takten und die BPM an.
- Ambiences: OGG, Stereo, nahtlos loopend, 30–60 s, leiser als Musik (ca. -24 LUFS), damit sie darunter liegen.
- SFX: WAV, 44,1 kHz, 16 Bit, Mono (außer wenn anders angegeben), ohne Stille am Anfang (Spiel feuert sie im Moment der Aktion), kurz ausklingend, Spitzenpegel -1 dBFS. Häufige SFX (Schritte, Treffer, Schüsse) in 3 leicht unterschiedlichen Varianten `_1`, `_2`, `_3`, damit sie sich nicht wiederholen.
- Rhythmus-Welten (Amboss, Frequenz): Das Spiel läuft mit 60 Ticks pro Sekunde und rechnet den Beat selbst. Die Musik muss deshalb **exakt** im angegebenen Tempo stehen, ohne Tempo-Schwankung, und genau auf Schlag 1 beginnen (keine Stille, kein Auftakt).
- Dateinamen und Ordner genau wie in der Liste, Kleinbuchstaben, ohne Umlaute. Basisordner: `assets/audio/`.

## 1. Menüs, Loom, weltübergreifend

Musik
- `music/titel.ogg` – Titelbild. Die Weberin-Melodie solo auf einer gezupften Kupfer-Saite, darunter ein leises Pad und Bandrauschen. 70 BPM, Loop 16 Takte. Neugierig, einsam, hoffnungsvoll.
- `music/loom.ogg` – Weltkarte. Schwebend, kosmisch, langsam drehend: Glasharmonika, tiefe Bordun-Saite, vereinzelte Kupfer-Plinks wie Partikel auf Fäden. Fragmente der Weberin-Melodie. 60 BPM, Loop 32 Takte.
- `music/abschluss_jingle.ogg` – kurzer Sieg-Jingle nach einer abgeschlossenen Welt (3–4 s, kein Loop), warm statt triumphal, endet auf einer Variante der ersten Takte der Weberin-Melodie.
- `music/neustart_jingle.ogg` – kurzer, nicht strafender Jingle bei Niederlage/Neustart (2 s), eher ein Seufzer mit Augenzwinkern.

SFX (`sfx/ui/`)
- `navigieren` (leiser Holz-/Saiten-Tick), `bestaetigen` (Kupfer-Pling), `zurueck` (gedämpft, abwärts), `gesperrt` (stumpfes Klopfen, Welt noch verschlossen), `welt_betreten` (Faden spannt sich und reißt einen in die Welt, 1,5 s, Stereo), `welt_verlassen` (umgekehrt), `speichern` (Federstrich + Glöckchen), `laden`, `pause`, `text_weiter` (Textbox-Klick), `text_tippen` (sehr kurzer weicher Blip pro Buchstabe, 3 Tonhöhen), `stern` (Bewertungsstern erscheint, 3 aufsteigende Tonhöhen für Stern 1/2/3), `item_erhalten` (Cross-World-Item: kurzes, besonderes Motiv mit Kupfer-Arpeggio, 2 s), `journal_eintrag` (Seite blättern + Füller), `journal_oeffnen`, `journal_schliessen`.

Amigo und der Arm (`sfx/amigo/`)
- `schritt_stein_1..3`, `schritt_holz_1..3`, `schritt_metall_1..3`, `schritt_weich_1..3` (Moos/Pilz/Erde)
- `arm_summen_loop` (leise, loopend, Mono: lebendige Kupferfäden, wird lauter, je näher ein Geheimnis ist)
- `arm_grip` (Faden schießt aus dem Arm und greift: Zischen + Saiten-Twang), `arm_grip_loesen`
- `arm_schnitt_1..3` (Arm-Klinge durchtrennt Fäden: scharfes Sirren mit metallischer Saite)
- `treffer_amigo_1..3` (Amigo wird getroffen, kurz, nicht brutal), `amigo_faellt` (Niederlage)
- `zurueckspulen_loop` (Rewind beim Halten: rückwärts laufendes Band, Uhrwerk rückwärts, Tonhöhe sinkt leicht, loopend) und `zurueckspulen_ende`

Bessi (`sfx/bessi/`)
- `summen_gluecklich`, `summen_aengstlich`, `summen_traurig` (bricht mitten in der Phrase ab), `summen_wuetend`, `summen_erinnernd` – je 2–4 s, wortlose, weiche, leicht hallende Stimme, die Fragmente der Weberin-Melodie summt. Klingt klein, nicht menschlich-erwachsen, eher wie ein Glühwürmchen, das singen kann.
- `zirpen_1..3` (kurze Reaktion, „Achtung, hier ist etwas“), `projektion` (Bessi projiziert ein Bild: schimmernder Glasklang), `verstecken` (sie wird fast unsichtbar: Klang verschwindet ins Rauschen)

## 2. Welt für Welt

Für jede Welt: Musik-Loop, Ambience-Loop und die genannten SFX unter `sfx/<welt>/`.

### Welt 1 – Meridian (Hub-Stadt, isometrisch)
Stadt an der Kreuzung aller Realitäten, Gebäude aus allen Welten nebeneinander. Lebendig, aber etwas stimmt nicht; manchmal flackert ein Gebäude.
- `music/meridian.ogg` – Marktplatz-Stück, das die Instrumente aller Welten zitiert (Gamelan, Akkordeon, Cembalo, Glockenspiel), zusammengehalten von der Weberin-Melodie als Hauptthema. Freundlich mit einer leisen Unruhe darunter. 92 BPM, Loop 32 Takte. **Wichtig:** Welt 12 nutzt dieses Stück verzerrt, also klare, wiedererkennbare Melodie.
- `ambience/meridian.ogg` – Stimmengewirr in unverständlichen Sprachen, Brunnen, ferne Hämmer, nachts Fäden, die knarzen.
- SFX: `portal_summen_loop`, `portal_betreten`, `npc_ansprechen`, `haendlerin_kauf` (Münzen), `brunnen_loop`, `gebaeude_flackern` (digitales Stottern, kurzes Aussetzen der Welt), `weberin_summen` (eine alte, warme Frauenstimme summt die Weberin-Melodie, 8 Takte, ohne Begleitung).

### Welt 2 – Kippfels (Platformer mit Schwerkraft-Umkehr)
Schwebende Steininseln über einem bodenlosen Abgrund. Amigo dreht die Schwerkraft (Boden ↔ Decke), greift mit dem Arm nach Ankern, sammelt Mementos, kann zurückspulen.
- `music/kippfels.ogg` – Gamelan trifft Ambient: metallisch, hallend wie in einer Kathedrale, schwindelig-verspielt. Verzahnte Gamelan-Figuren, die sich gegeneinander verschieben. 104 BPM, Loop 32 Takte.
- `ambience/kippfels.ogg` – Wind im Abgrund, Steine knirschen, ferne Windspiele.
- SFX: `sprung`, `landen_1..3`, `schwerkraft_flip` (Welt kippt: Tonhöhen-Sweep auf/ab + Luftzug, 2 Varianten: nach oben / nach unten), `anker_greifen`, `anker_nah` (leiser Hinweis-Ton, wenn ein Anker in Reichweite ist), `memento_sammeln` (helles Glöckchen + Kupfer), `kristall_sammeln`, `wegpunkt` (Checkpoint), `dornen_treffer`, `dornen_fallen` (Dorn bricht ab und stürzt in den Abgrund), `in_abgrund_fallen` (langer, sich entfernender Ton), `level_neu`.

### Welt 3 – Rostgarten (Tower Defense)
Alles Organische wurde durch Mechanik ersetzt; ein letzter echter Garten (der Kern) wird von einer Maschinenarmee angegriffen. Türme aus Dampf und Zahnrädern, Türme lassen sich verbinden.
- `music/rostgarten.ogg` – Steampunk-Walzer im 3/4-Takt: Akkordeon, Celesta, Uhrwerk-Percussion (Ticken, Federn, Zahnräder), gezupfter Bass. Melancholisch-schön. 132 BPM (Walzer), Loop 48 Takte.
- `music/rostgarten_welle.ogg` – Intensivere Variante desselben Walzers während einer laufenden Welle (gleiches Tempo, gleiche Tonart, gleiche Länge, damit das Spiel überblenden kann): dazu Dampfstöße und tiefere Percussion.
- `ambience/rostgarten.ogg` – zischender Dampf, tickende Uhrwerke, irgendwo ein einzelner Vogel aus dem echten Garten.
- SFX: `turm_bauen` (Ratschen, Nieten), `turm_verbinden` (Kupferfaden spannt sich zwischen zwei Türmen, singender Ton), `turm_schuss_1..3` (Dampfkanone: Puff + Zischen), `creep_schritt_loop` (marschierende Mechanik), `creep_treffer_1..3` (Blech), `creep_zerstoert` (zerfallendes Uhrwerk, Federn springen), `kern_getroffen` (Garten leidet: Glas + gedämpftes Blätterrascheln), `welle_start` (Dampfpfeife), `welle_geschafft`, `cursor` (kleines Zahnrad-Klicken), `zu_wenig_energie`.

### Welt 4 – Das Kabinett (Dungeon-Crawler)
Amigo ist ameisenklein in den Erinnerungen einer sterbenden Gottheit, einem endlosen viktorianischen Haus. Er schneidet mit dem Arm Erinnerungs-Monster durch und sammelt Erinnerungen, bis sich der Ausgang öffnet.
- `music/kabinett.ogg` – verstimmte Spieluhr, darunter tiefe, langsame Streicher. Unheimlich, aber schön, Tim-Burton-Gefühl. 76 BPM, Loop 32 Takte.
- `ambience/kabinett.ogg` – riesige Standuhr in der Ferne (sehr langsam), Holz knarrt, Staub rieselt, ein Atem, der vielleicht das Haus ist.
- SFX: `erinnerung_sammeln` (Spieluhr-Ton + Hauch), `monster_naehert_loop` (Flüstern), `monster_treffer_1..3`, `monster_aufgeloest` (zerfällt in Staub und einen kurzen Fetzen Kinderlachen), `ausgang_offen` (große Tür knarrt auf, Spieluhr-Akkord), `spiegel_echo` (alles um eine Sekunde versetzt wiederholt, verhallt).

### Welt 5 – Das Meer, das erinnert (Stealth)
Überflutete Kanalstadt, Nebel, Laternen auf dunklem Wasser. Wachen patrouillieren mit Sichtkegeln. Wer ins Wasser schaut, sieht die Vergangenheit und verliert dabei Erinnerung. Laternen sind Checkpoints.
- `music/meer.ogg` – Gondelgesang, rückwärts abgespielt, mit Unterwasser-Resonanz und leisen Streichern. Leise, neblig, viel Raum. 66 BPM, Loop 32 Takte.
- `music/meer_entdeckt.ogg` – Spannungs-Variante, wenn eine Wache Amigo sieht (gleiches Tempo, gleiche Länge, für Überblendung): Pulsierende tiefe Streicher, Herzschlag.
- `ambience/meer.ogg` (Sound-ID im Code: `sfx_water_ambient`) – Wasser plätschert an Holzpfählen, Seile knarren, ferne Glocke im Nebel. Stereo, ruhig.
- SFX: `wache_schritt_1..3` (nasse Holzplanken), `wache_bemerkt` (kurzer Stich), `wache_verliert_spur`, `wasser_blick_loop` (Eintauchen in die Erinnerung: Klang wird dumpf, unter Wasser, Stimmen von früher), `erinnerung_schwindet` (Tick, wenn Erinnerung sinkt), `steg_erscheint` (verborgener Steg wird sichtbar), `laterne_entzuenden` (Checkpoint), `tiefenkoralle` (Ziel gefunden), `erwischt`.

### Welt 6 – Ambosswelt (Rhythmus-Schmieden)
Eine Welt aus einem kosmisch großen Amboss; die Schmiede sprechen in Hammerschlägen. Grist (grummelig, zart) gibt ein Muster vor, Amigo schlägt es nach. Wertung: Perfekt, Gut, Daneben.
- `music/amboss.ogg` – Percussion-Ensemble, industrial meets tribal: Kesseltrommeln, metallische Obertöne, tiefer Drone. **Exakt 100 BPM, 4/4**, Achtel klar spürbar, beginnt auf Schlag 1. Loop 16 Takte. Sparsam genug, dass die Hammerschläge des Spielers obenauf Platz haben.
- `ambience/amboss.ogg` – Esse faucht, Funken, ferne Riesenhämmer, Boden vibriert.
- SFX: `metronom_klick` (Holz/Metall, kurz, sehr präziser Transient), `metronom_betont` (Takt-Eins), `grist_schlag_1..3` (sein Vorschlag, tief und schwer), `schlag_perfekt` (heller, singender Amboss-Klang mit Funken), `schlag_gut` (solide, weniger Glanz), `schlag_daneben` (stumpf, schepperig), `muster_geschafft`, `muster_wiederholen`, `werkstueck_fertig` (Abschrecken in Wasser: Zischen), `eisenbluete` (besonderes Item: blühender Metallklang).

### Welt 7 – Die Sporenwolke (Ködern und Binden)
Pilzwald, biolumineszent, alles atmet. Amigo legt Köder, lockt Symbionten an und bindet sie; gebundene leuchten oder graben. Zu hastiges Handeln verscheucht sie. Komische Tonlage, Levity.
- `music/sporenwolke.ogg` – Ambient-Electronica mit organischen Klängen: verarbeitete Naturaufnahmen, Blubbern, minimaler weicher Beat, Marimba. Psychedelisch-natürlich und ein bisschen albern. 88 BPM, Loop 32 Takte.
- `ambience/sporenwolke.ogg` (Sound-ID im Code: `sfx_spore_hum`) – Pilze summen, Sporen rieseln wie feiner Regen, Atmen des Waldes.
- SFX: `koeder_waehlen`, `koeder_legen` (feuchtes Plopp), `symbiont_naehert` (neugieriges Trippeln + Gurren), `symbiont_frisst` (Schmatzen), `binden` (Faden + Sporenwolke + freudiges Zwitschern), `verscheucht` (beleidigtes Quieken, flüchtet), `leuchten_faehigkeit` (Licht geht an: warmes Brummen), `graben_faehigkeit` (Erde, Geröll weicht), `geroell_weg`, `nest_erreicht`, `sporenecho` (Item).

### Welt 8 – Frequenz (Rhythmus-Shmup)
Eine Welt aus Schallwellen. Amigo fliegt als Lichtpunkt und schießt nach oben. Schüsse auf dem Beat sind stark, daneben schwach und kosten Resonanz. Feinde sind Dissonanz. Drei Phasen mit steigendem Tempo, Phase 3 ist der Boss „Static“.
- `music/frequenz_1.ogg` – **exakt 100 BPM**, `music/frequenz_2.ogg` – **exakt 120 BPM**, `music/frequenz_3_static.ogg` – **exakt 150 BPM**. Je 4/4, beginnen auf Schlag 1, Loop 16 Takte. Electronica: Breakbeats, Synth-Pads, verarbeitete Stimmen; die Kick muss jeden Beat klar markieren, damit man darauf schießen kann. Phase 3 rauer und chaotischer (Static, Feedback), aber der Beat bleibt unbeirrbar. In allen drei Stücken steckt die Weberin-Melodie als kaum hörbares Schlaflied tief im Mix, wie ein Radio im Nebenzimmer.
- Optional: die drei Stücke zusätzlich als Stems (`_drums`, `_bass`, `_pads`, `_lead`), damit das Spiel Schichten zuschalten kann, wenn der Spieler gut trifft.
- SFX: `schuss_stark_1..3` (auf dem Beat: satter, harmonischer Synth-Hit, passend zur Tonart), `schuss_schwach_1..3` (daneben: dünn, leicht verstimmt), `dissonanz_treffer`, `dissonanz_zerstoert` (Kratzgeräusch löst sich in einen sauberen Ton auf), `durchbruch` (Feind entkommt: Feedback-Quietschen), `amigo_getroffen` (Störgeräusch), `resonanz_voll`, `resonanz_niedrig_loop` (Warnung), `phase_wechsel`, `static_auftritt` (Boss: weißes Rauschen, das sich zu einem Fraktal aufbaut, 3 s, Stereo), `static_treffer_1..3`, `static_besiegt` (Rauschen kollabiert in Stille, dann ein einzelner reiner Ton), `rhythmus_splitter` (Item).
- Sprache: `voice/orin_audiobotschaft` – siehe Abschnitt 3.

### Welt 9 – Knochenhain (Survival mit Tag und Nacht)
Wald aus Knochenbäumen, Denkmäler gelöschter Spezies. Ehrfürchtig, nicht gruselig. Tagsüber Holz hacken und Barrikaden bauen, nachts das Lagerfeuer gegen wandernde Wurzeln halten. Nach drei Nächten öffnet sich der Weg zum Ur-Baum.
- `music/knochenhain_tag.ogg` – Nordic Folk: Nyckelharpa, Knochen-Percussion (Klappern, hohle Schläge), ruhig, Herbstlicht. 84 BPM, Loop 32 Takte.
- `music/knochenhain_nacht.ogg` – gleiches Tempo und gleiche Länge (für Überblendung), dunkler: tiefe Frauenstimme singt wortlos etwas Namenloses, Trommeln drängender, Knarzen.
- `ambience/knochenhain_tag.ogg` (Wind durch Knochenäste wie Windspiele, Laub), `ambience/knochenhain_nacht.ogg` (Knarzen, Knirschen, Wurzeln unter der Erde).
- SFX: `holz_hacken_1..3` (Axt in Knochenholz: hohl, trocken), `barrikade_bauen`, `barrikade_bricht`, `feuer_loop` (Lagerfeuer, Intensität in 3 Stufen: `feuer_gross_loop`, `feuer_mittel_loop`, `feuer_klein_loop`), `feuer_nachlegen`, `feuer_erlischt`, `wurzel_kriecht_loop`, `wurzel_angriff`, `nacht_beginnt` (tiefer Gong aus Knochen), `morgen` (erster Vogel, Licht), `ur_baum` (Sperre öffnet sich, tiefer, uralter Akkord), `knochenmark` (Item).

### Welt 10 – Das Parlament der Krähen (Runden-Taktik)
Kluge Krähen in einem Parlament aus Nestern in einem kilometerhohen Baum; Fraktionen Rabenschwarze, Dohlen, Elstern. Taktik auf einem Raster gegen Velas Schatten, Sevra (Rebellin) kämpft mit. Ernst gemeintes Pathos, keine Parodie.
- `music/parlament.ogg` – Barock-Kammermusik: Cembalo, Streichquartett, Basso continuo; gelegentlich ein Krähen-Krächzen, das genau im Takt sitzt. 108 BPM, Loop 32 Takte.
- `music/parlament_kampf.ogg` – Kampf-Variante (Gegnerzug): dramatischer, gleiche Tonart, gleiches Tempo.
- `ambience/parlament.ogg` – Wind in großer Höhe, Gefieder, Getuschel und Gekrächze im Plenarsaal.
- SFX: `fraktion_rabenschwarz`, `fraktion_dohlen`, `fraktion_elstern` (je ein charakteristisches Krächzen/Rufen beim Wählen), `cursor`, `einheit_waehlen`, `einheit_ziehen` (Flügelschlag), `angriff_1..3` (Schnabelhieb + Federn), `heilen`, `warten`, `zuruecknehmen`, `schatten_zug` (Velas Schatten: verwischtes, digitales Flattern), `einheit_faellt`, `sieg`, `niederlage`, `stimmsiegel` (Item: Wachs, Siegel, Hall im Saal).

### Welt 11 – Glaszeit (Zeitebenen-Rätsel)
Zeit ist kristallisiert. Amigo wechselt zwischen Vergangenheit, Gegenwart und Zukunft. Ein Samen in der Vergangenheit wird zur Baumbrücke. Am Zeitkristall entscheidet er: das Kind aus dem Fischerdorf oder das Klangwesen retten.
- `music/glaszeit.ogg` – Klavierstück, das sich vorwärts und rückwärts gleichzeitig spielen lässt (Palindrom/Krebs-Kanon), Glockenspiel, sanfte Dissonanz. Kristallin, melancholisch-hoffnungsvoll. 72 BPM, Loop 32 Takte.
- Drei Färbungen derselben Musik für die Zeitebenen (gleiche Länge und Takt, damit das Spiel nahtlos wechselt): `music/glaszeit_vergangenheit.ogg` (wärmer, heller, Spieluhr), `music/glaszeit_gegenwart.ogg` (= Grundversion), `music/glaszeit_zukunft.ogg` (karger, gebrochene Töne, verhallt).
- `ambience/glaszeit.ogg` – feines Glasklirren, Rieseln wie in einer Sanduhr, Windspiele aus Kristall.
- SFX: `zeitwechsel` (Glas zerspringt rückwärts und setzt sich neu zusammen, 1 s, Stereo), `zeitwechsel_blockiert`, `samen_pflanzen`, `baum_waechst` (Zeitraffer: Holz knackt, Blätter, Glas), `kristall_ausrichten`, `wahl_kind` (warmes Kinderlachen, das verklingt), `wahl_klangwesen` (ein Wesen aus reinem Klang, das einen Akkord singt), `glaserinnerung` (Item).

### Welt 12 – Der inverse Meridian (Social Deduction)
Schattenkopie der Hub-Stadt, subtil falsch. Bewohner lügen über die richtige Truhe. Orin, Amigos Mentor und früherer Welten-Löscher, gesteht hier alles; Amigo setzt sich neben ihn (vergeben) oder geht zur Tür.
- `music/inverser_meridian.ogg` – **dasselbe Stück wie `meridian.ogg`**, aber in Moll, leicht verstimmt, etwas zu langsam (84 BPM), mit Knistern, Rauschen und Aussetzern wie eine beschädigte Schallplatte. Uncanny Valley.
- `music/orin_gestaendnis.ogg` – leise, gebrochen: Solo-Cello oder Kupfer-Saite, eine zerbrechliche Variante der Weberin-Melodie. 60 BPM, Loop 16 Takte.
- `ambience/inverser_meridian.ogg` – die Meridian-Ambience rückwärts und gefiltert, Stimmen, die fast Worte sind.
- SFX: `luege_summen` (das Knochenmark summt, wenn jemand lügt: tiefer, unheimlicher Brummton), `truhe_echt` (Schlüssel, warmes Klicken), `truhe_falle` (Falle: Boden kippt, Rücksprung zum Start), `archivar_schluessel` (Item), `bank_setzen` (Holz, ein Ausatmen), `tuer_gehen` (Schritte, Tür fällt ins Schloss), `inverser_faden` (Item).

### Welt 13 – Das Archiv der Gelöschten (Roguelike und Finale)
Patchwork aus Fragmenten gelöschter Welten, alles flackert. Drei Fragment-Räume (Sprung, Flucht, Wacht) in zufälliger Reihenfolge, dann das Gespräch mit Vela, dann Ende A (Kampf gegen Vela) oder das geheime Ende B (Verwandlung, Amigo webt aus allen Fragmenten eine neue Welt). Danach Epilog und Abspann.
- `music/archiv.ogg` – alle Welt-Soundtracks fragmentiert und gemischt (Gamelan, Walzer, Spieluhr, Gondelgesang, Ambosse, Pilz-Electronica, Breakbeats, Nyckelharpa, Cembalo, Rückwärts-Klavier), zerschnitten wie ein kaputtes Radio, aber mit einem Puls darunter. 110 BPM, Loop 32 Takte.
- `music/archiv_raum_sprung.ogg`, `music/archiv_raum_flucht.ogg`, `music/archiv_raum_wacht.ogg` – je ein Fragment-Raum, zitiert hörbar Kippfels / Meer / Rostgarten, alle in 110 BPM.
- `music/vela_gespraech.ogg` – Vela ist kein Monster, sondern ein System aus allen gelöschten Welten, süchtig nach Existenz, ehrlich überzeugt. Chorale Pads aus vielen überlagerten Stimmen, kalt und schön, sehr langsam. 50 BPM, Loop 16 Takte.
- `music/vela_kampf.ogg` – Ende A: episch, aber verzweifelt statt heroisch; Datenströme, Chor, die Ambosse, die Breakbeats. 140 BPM, Loop 32 Takte.
- `music/ende_b_verwandlung.ogg` – geheimes Ende: die Weberin-Melodie fügt sich **zum ersten Mal vollständig** zusammen, jedes Instrument aller Welten bringt eine Phrase ein, bis alles in einem warmen Tutti aufgeht. Kein Loop, 90–120 s.
- `music/epilog.ogg` – ruhig, versöhnlich, Kupfer-Saite und Bessis Summen. Kein Loop, ca. 90 s.
- `music/abspann.ogg` – Abspann, 3–4 Minuten, Medley aller Welt-Themen, endet mit Bessi, die die Weberin-Melodie allein summt.
- `ambience/archiv.ogg` – flackernde Stille, Daten-Rauschen, Echos aus allen Welten.
- SFX: `fragment_flackern_1..3`, `raum_wechsel`, `leben_verloren`, `archiv_splitter` (Meta-Fortschritt: kristallines Klingen), `vela_stimme_loop` (keine Worte, nur ein Teppich aus vielen Stimmen), `fadenknoten_treffer_1..3`, `fadenknoten_reisst`, `hilfe_sevra` (Kampfruf), `hilfe_orin` (Heilung: warmer Akkord), `hilfe_grist` (Hammerschlag), `hilfe_bessi` (Schild: Glasglocke), `vela_besiegt`, `arm_entfaltet` (Ende B: Kupfer wird Regenbogen, aufsteigender Klang aus allen Welten, 4 s, Stereo).

## 3. Stimme

- `voice/orin_audiobotschaft` (de und en, also `orin_audiobotschaft_de.ogg` und `orin_audiobotschaft_en.ogg`): alter Mann, müde, die Stimme bricht, er hat geweint. Klingt wie eine alte, beschädigte Aufnahme (Bandrauschen, Aussetzer). Text deutsch: „Ich war ein Archivar. Ich habe Welten gelöscht und es Wartung genannt. Deine Welt war mein erster Auftrag. Du warst drei. Alles außer dir – dein Arm hat sich am Riss festgekrallt. Vergib mir. Oder nicht. Beides ist mehr, als ich verdiene.“ Englisch sinngemäß übersetzen, gleiche Stimmung.
- Sonst keine Sprachausgabe: Figuren reden über Textboxen.

## Reihenfolge und Ausgabe

1. Zuerst die Weberin-Melodie (Tonfolge/Noten + kurze Audio-Skizze), dann `titel`, `meridian` und Bessis Summen, weil sie darauf aufbauen.
2. Danach Welt für Welt in der Reihenfolge oben: erst Musik, dann Ambience, dann SFX.
3. Gib am Ende eine Tabelle aus: Dateipfad, Typ (Musik/Ambience/SFX/Stimme), Länge, BPM, Tonart, Loop ja/nein, Loop-Länge in Takten.

Frag nach, bevor du von Tempo-, Format- oder Dateinamen-Vorgaben abweichst.
