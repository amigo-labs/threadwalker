# Drehbuch → Spiel: Umsetzungsplan

> Basierend auf Review von `docs/scripts/threadwalker-drehbuch.md`
> Stand: 2026-04-07

---

## 1. Narrative Mechaniken

### 1.1 Bessis Kommunikationssystem
**Status:** Offen
**Priorität:** Hoch (Bessi ist ab Welt 3 permanent dabei)

Bessi spricht nie, kommuniziert aber durch:
- Lichtfarbe und -intensität (5+ Zustände: glücklich, ängstlich, traurig, wütend, erinnernd)
- Projektionen (hologrammartige Bilder aus Erinnerungen)
- Summen (Melodie-Fragmente, Stille als bewusste Kommunikation)
- Körpersprache (Schwebehöhe, Größe, Transparenz)

**Technisch:** Partikel-System + Projektions-Overlay + Audio-States
**Code-Referenz:** `game/src/bessi/bessi.rs` → `BessiState`; Persistierung in `game/src/systems/persistence.rs`

**Offene Fragen:**
- Wie viele visuelle Zustände braucht Bessi pro Akt?
- Projektionen als Sprite-Overlays oder eigenes Render-Layer?

### 1.2 Orins Tagebuch-Pacing
**Status:** Offen
**Priorität:** Mittel

7 Tagebucheinträge, verteilt über 13 Welten:
1. Welt 2 (Kippfels) — Liebevoll, väterlich
2. Welt 4 (Kabinett) — Albtraum, Schuld
3. Welt 6 (Amboss) — Wut über "Wartung"
4. Welt 8 (Frequenz) — AUDIOBOTSCHAFT (Wendepunkt!)
5. Welt 9 (Knochenhain) — "Deine Welt war die erste"
6. Welt 10 (Parlament) — Lüge wird Wahrheit bei #33
7. Welt 11 (Glaszeit) — Zeitfragment, letzter Eintrag

**Code-Referenz:** `game/src/player/journal.rs` → `JournalEntry`, `JournalCategory::Lore`
**Offene Frage:** Eintrag #4 ist Audio, nicht Text — braucht separates System

### 1.3 Weberin-Melodie-System
**Status:** Offen
**Priorität:** Mittel (optionales Environmental Storytelling, aber emotional zentral)

Die Melodie verbindet:
- Weberin summt sie (Welt 1, Meridian)
- Bessi summt dieselbe (ab Welt 3)
- Frequenz-Welt enthält sie als unhörbares Schlaflied (Welt 8)
- Bessi wird unruhig bei der Weberin (Rückkehr nach Meridian)

**Wahrheit:** Weberin = Datenfragment von Amigos Mutter. Wird NIE explizit gesagt.
**Technisch:** Ein Audio-Asset (Melodie) in verschiedenen Variationen (gesummt, instrumental, fragmentiert)

---

## 2. Spielerentscheidungen

### 2.1 Orin-Vergebung (Welt 12)
**Auslöser:** Handlung, nicht Menü (Spieler setzt sich neben Orin ODER geht zur Tür)
**Flags:** `orin_forgiven` / `orin_not_forgiven`
**Auswirkungen:**
- Epilog-Variante (Orin neben Amigo vs. Orin geht allein)
- Bossfight: Orin heilt einmal (vergeben) vs. härtere letzte Phase (nicht vergeben)
- Finale Dialog-Varianten in Welt 13

### 2.2 Glaszeit-Wahl (Welt 11)
**Auslöser:** Zeitkristall auf Klangwesen ODER Fischerdorf richten
**Flags:** `glaszeit_saved_child` / `glaszeit_saved_klangwesen`
**Auswirkungen:**
- Bessi verliert Lyras Licht (Kind gerettet) ODER Davans Echo stirbt (Klangwesen gerettet)
- Bossfight: Weniger Zeitangriffe (Kind) vs. Bessi hat Klang-Attacke (Klangwesen)
**Offene Frage:** Im Drehbuch entscheidet Amigo automatisch — soll der Spieler wählen?

### 2.3 Sevra-Allianz (Welt 10)
**Auslöser:** Sevras Rückkehr im Parlament
**Flag:** `sevra_allied`
**Auswirkung:** Sevra kämpft im Bossfight mit

### 2.4 Vier-Welten-Versagen (zwischen Akt I und II)
**Auslöser:** Spieler versucht alle 4 Welten gleichzeitig zu schützen (MUSS scheitern)
**Flag:** `four_worlds_lost`
**Auswirkung:** Vela hat 4 extra Fragmente im Bossfight, mehr HP
**Design-Entscheidung:** Das Scheitern muss SPIELBAR sein, nicht nur erzählt. Der Spieler muss die Unmöglichkeit selbst erleben.

---

## 3. Vela-Bossfight Design

### Konzept
Das Drehbuch definiert das Finale als reines Gespräch. Erweiterung:
**Dialog ZUERST → dann epischer Mehrphasen-Bossfight → Schwierigkeit abhängig von Story-Entscheidungen.**

### Phase 1: Das Gespräch
Wie im Drehbuch. Amigo und Vela reden. Die Dialoge bleiben vollständig erhalten.
Die Entscheidung (Ending A oder B) wird hier getroffen.
Danach: Vela akzeptiert nicht. Sie KANN nicht aufhören — Sucht nach Existenz.
Der Kampf beginnt.

### Phase 2: Der Kampf — 5 Phasen

**2a. Daten-Sturm** (Bullet-Hell, Frequenz-Stil)
- Vela greift mit rohen Datenströmen an
- Amigos Arm ist Waffe und Schild gleichzeitig
- Musik synchronisiert sich mit Angriffsmustern
- *Sevra-Support (wenn allied):* Lenkt Datenströme ab

**2b. Welt-Fragmente** (Platformer, Kippfels-Stil)
- Arena aus Fragmenten gelöschter Welten
- Schwerkraft wechselt zwischen Fragmenten
- Vela manifestiert Erinnerungen als Angriffe
- *Grist-Support (wenn allied):* Hämmert Velas Rüstung, reduziert Defense

**2c. Erinnerungs-Angriff** (Stealth/Puzzle, Meer-Stil)
- Vela nutzt Amigos verlorene Erinnerungen als Waffe
- Visuell: Entsättigte Flashbacks, die Schaden machen
- Spieler muss echte von falschen Erinnerungen unterscheiden
- *Nori-Effekt (wenn gefunden):* Emotionale Cutscene, kurze Verschnaufpause

**2d. Kern** (Mixed, alle Genres)
- Velas wahre Form: Alle Gesichter aller absorbierten Welten
- Ending A: Vela kämpft verzweifelt (will nicht sterben)
- Ending B: Vela kämpft reflexhaft (kann nicht aufhören)
- *Orin-Support (wenn vergeben):* Heilt Amigo einmal, opfert eigene Energie
- *Bessi-Support (wenn evolved):* Projektions-Schild absorbiert einen Hit

**2e. [Secret: Die Brücke]** (nur mit allen 13 Cross-World-Items)
- Arm entfaltet sich, Regenbogen statt Kupfer
- Kein Kampf — Transformation
- Vela erkennt die Brücke, Widerstand bricht zusammen
- Übergang direkt in Ending B Secret-Sequenz

### Schwierigkeits-Matrix

| Story-Flag | Effekt | Kategorie |
|-----------|--------|-----------|
| `orin_forgiven` | Orin heilt einmal in Phase 2d | Hilfe |
| `orin_not_forgiven` | Härtere Phase 2d, kein Support | Erschwernis |
| `sevra_allied` | Sevra kämpft mit in Phase 2a | Hilfe |
| `four_worlds_lost` | Vela +4 Fragmente, +25% HP | Erschwernis |
| `glaszeit_saved_child` | Weniger Zeitangriffe in Phase 2b | Hilfe |
| `glaszeit_saved_klangwesen` | Bessi hat Klang-Attacke, aber Zeitangriffe stärker | Trade-off |
| `bessi_evolved` (alle) | Projektions-Schild in Phase 2d | Hilfe |
| `nori_found` | Cutscene-Pause in Phase 2c | Hilfe |
| `grist_allied` | Defense-Reduktion in Phase 2b | Hilfe |
| `all_worlds_complete` | Secret Phase 2e statt 2d | Alternativ |

**Design-Prinzip:** Kein Flag macht den Kampf trivial. Jede Hilfe ist EIN Moment, keine permanente Verstärkung. Der Kampf soll IMMER episch und fordernd sein — aber die Geschichte des Spielers formt HOW er kämpft.

---

## 4. Technische Umsetzung

### 4.1 Arm-Visuelles & Farbentsättigung
**Status:** Teilweise implementiert (chromatische Aberration existiert)
**Code-Referenz:** `game/src/systems/exploration.rs` → `arm_progression_index()`

Neues System: Globale Farbentsättigung basierend auf `ArmState`:
- Elbow/Shoulder: Volle Farben
- Chest: 90% Sättigung
- Half: 70% Sättigung, UI-Texte gelegentlich "glitchen"
- Full: 50% Sättigung, fast monochrom
- Resolved: Farben kehren zurück (wärmer als Original)

**Details:** Siehe `assets/data/arm_progression.ron`

### 4.2 Löschungswellen-FX
**Status:** Offen
**Priorität:** Hoch (Akt II Klimax in Welt 9)

Visuelle Darstellung der Welt-Löschung:
- Bäume → Daten → Code → Nichts (Pixel-Dissolve-Effekt)
- Wand aus Nichts, die sich auf den Spieler zubewegt
- Bessis Explosion (blendend weißes Licht)

### 4.3 Vier-Welten-Scheitern als Gameplay
**Status:** Offen — Design-Entscheidung nötig
**Priorität:** Hoch

Optionen:
1. Zeitbasiert: 4 Bedrohungen, Timer läuft, Spieler kann maximal 1-2 erreichen
2. Ressourcenbasiert: Nicht genug Faden-Energie für alle 4
3. Hybrid: Spieler DARF versuchen alle zu retten, aber die Mechanik macht es unmöglich

Option 3 ist am stärksten — der Spieler muss SELBST merken, dass es nicht geht.

---

## 5. Offene Punkte aus dem Drehbuch

Direkt aus `threadwalker-drehbuch.md` Abschnitt "Offene Punkte":

- [ ] Detaillierte Dialoge für Welt-NPCs
- [ ] Cutscene-Timings und Animationsanweisungen
- [ ] Verzweigungslogik für Story-Flags → **Adressiert in story_flags.ron**
- [ ] Nebenquest-Narratives pro Welt
- [ ] Arm-Progression: Detaillierter Stufenplan → **Adressiert in arm_progression.ron**
- [x] Grist: Rückkehr im Finale (im Drehbuch gelöst: Archiv-Szene)
- [x] Zwischen-Welt-Reisen als narrative Räume (2 existieren, weitere möglich)
- [ ] Orin-Entscheidung: Echte mechanische Konsequenzen → **Adressiert in Bossfight-Design**
- [ ] Bessi-Kommunikationstabelle: Erweiterung um Akt-III-Zustände
- [ ] Vela-Bossfight: Mechanisches Design → **Adressiert in Abschnitt 3**

---

*Dokument erstellt als Umsetzungsreferenz für das Threadwalker-Entwicklungsteam.*
