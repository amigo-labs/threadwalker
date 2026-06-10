# THREADWALKER — Scope- & Vertical-Slice-Plan

> Verbindliche Scope-Referenz. Begleitend zu `threadwalker-spec.md` (GDD),
> `drehbuch-umsetzung.md` (Umsetzung) und `amigo-engine-access-spec.md` (Engine).
> Stand: 2026-06-10

---

## 0. Warum dieses Dokument

Das GDD, das Drehbuch und der Umsetzungsplan beschreiben ein außergewöhnlich kohärentes,
originelles Spiel. **Die erzählerische Vision ist nicht das Risiko.** Das Risiko ist **Scope**:
13 vollwertige Genres, geschätzte 40–60 h Spielzeit, auf einer eigenen Engine.

Der Code-Stand bestätigt das. Die Kern-Infrastruktur steht bereits (~3675 LOC), aber **von
13 Welten ist nur Meridian (Hub) echt implementiert** (~500 LOC). Die anderen zwölf sind
1-Zeilen-Stubs, die zur Laufzeit über `StubWorld` ("Coming soon…") abgefangen werden.

Dieses Dokument legt eine **Vertical-Slice-Strategie** fest: nicht alle 13 Welten parallel,
sondern Hub + drei kontrastierende Welten end-to-end fertigstellen, die Kernformel beweisen,
und daraus eine engine-geteilte Priorisierung für den Rest ableiten — mit einem bewussten
**Decision Gate** dazwischen.

---

## 1. Status-Assessment (Ist-Stand)

**Kern steht (wiederverwendbar):**

| Bereich | Module |
|---|---|
| Worldmap | `loom/` (loom_state, world_node, transition, loom_renderer) |
| Companion | `bessi/` (bessi, bessi_behavior) |
| Story | `story/` (dialogue, flags, acts) |
| Cross-World | `cross_world/` (items, crafting, dependencies) |
| Systeme | `systems/` (lighting, post_processing, exploration, rewind, persistence, difficulty, cutscenes, npc_ai, splines, spatial_audio, achievements, localization) |
| Player | `player/` (amigo, arm, inventory, journal) |
| UI | `ui/` (hud, loom_ui, journal_ui, inventory_ui, dialogue_ui) |

**Inhalt fehlt:** 12/13 Welten sind `StubWorld`. Alle Welt-Definitionen sind datengetrieben über
`assets/data/worlds.ron`, `items.ron`, `story_flags.ron`, `arm_progression.ron`.

**Die Bauanleitung steht bereit.** Neue Welten implementieren das `World`-Trait
(`game/src/worlds/mod.rs`):

```rust
pub trait World {
    fn init(&mut self, ctx: &mut GameContext);
    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction;
    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData);
}
// WorldAction = Continue | ExitToLoom | Complete { stars }
```

Eine echte Welt ersetzt lediglich den `_ => StubWorld`-Zweig in `ActiveWorld::create`.
`meridian/mod.rs` dient als Referenz-Implementierung (Tilemap, NPCs, Dialog, HUD).

---

## 2. Grundsatzentscheidung: Breadth-first Novelty

**Festgeschrieben:** Threadwalker wird **breitenorientiert** entworfen, nicht tiefenorientiert.

- **Ziel pro Welt:** ~1–2 h fokussierte *Neuheit*, nicht ein vollwertiges Genre-Spiel.
- **Begründung:** Der Reiz des Pitches liegt in Abwechslung + dem durchgehenden Arm-/Story-Faden,
  nicht in TD- oder SRPG-Tiefe. Diese Variante ist mit vertretbarem Aufwand erreichbar; der
  Tiefe-Ansatz wäre faktisch der Bau von 13 Spielen.
- **Konsequenz:** Jede Welt liefert *eine* prägnante Mechanik-Idee, sauber umgesetzt, statt eines
  Genre-Vollumfangs. Diese Entscheidung steuert alle Aufwandsschätzungen unten.

Diese Entscheidung kann am Decision Gate (§5, M2) revidiert werden — aber bewusst, mit Daten.

---

## 3. Der Vertical Slice: Eröffnungsbogen (Welt 1–4)

**Empfehlung: Meridian (existiert) → Kippfels → Rostgarten → Kabinett.**

Warum genau dieser Bogen die gesamte Formel auf einmal beweist:

- **Zusammenhängender Story-Bogen (Akt I)**, inkl. **Bessi-Einführung** an ihrem kanonischen Ort
  (Welt 3, Rostgarten).
- **Zwei echte Cross-World-Dependency-Kanten** — beweist das Item-Netz *mechanisch*, nicht nur als
  RON-Datei:
  - Kippfels → Rostgarten: *Gravitit-Kristalle* schalten schwebende Abwehr-Plattformen frei.
  - Rostgarten → Kabinett: *Lebend-Samen* als lebendes Licht (Fackeln funktionieren im Kabinett nicht).
- **Drei Arm-Modi** beweisen „ein konstantes Element über Genres":
  - Platformer → **Thread-Grip / Grapple** an Faden-Punkte.
  - Tower Defense → **Tower-Link** (Türme für Synergie verbinden).
  - Dungeon Crawler → **Thread-Cut / Waffe**.
- **Engine-Sharing-Beleg:** Kabinett (isometrisch) teilt Tilemap/Iso-Tech mit Meridian; Rostgarten
  nutzt das im GDD referenzierte TD-System.
- **Genre-Kontrast:** Hub-RPG / Präzisions-Platformer / Strategie-TD / Loot-Crawler — vier klar
  unterscheidbare Spielgefühle.

**Stretch / Alternative:** **Welt 5 (Meer das Erinnert, Stealth)** statt Kabinett, falls mehr
*Ton*-Kontrast gewünscht ist. Erkauft mit einer slice-lokalen Platzhalter-Gate, da Meer eigentlich
ein Welt-4-Item benötigt.

---

## 4. Engine-Sharing-Karte (13 Welten → ~6–7 Engine-Kerne)

Die 13 Welten brauchen **keine 13 Engines**. Sie gruppieren sich in wenige Tech-Familien; jeder
Kern wird einmal gebaut und mehrfach genutzt. Der Rest-Ausbau (M3) folgt diesen Clustern.

| Engine-Kern | Welten | Bemerkung |
|---|---|---|
| Iso-Tilemap + Dialog + Konsequenzen | 1 Meridian, 12 Inverser Meridian, (teilw.) 4 Kabinett | Inverser Meridian ist Dark-Mirror von Meridian → maximale Wiederverwendung |
| Orthogonaler Action / Tile-Movement | 2 Kippfels (Platformer), 5 Meer (Stealth) | Gravitations- bzw. Patrol-/FoW-Variante desselben Movement-Kerns |
| TD-System | 3 Rostgarten | Eigenständiges System (GDD-Referenz) |
| Procgen + Loot + Permadeath | 4 Kabinett, 13 Archiv | Archiv = Mixed-Genre-Roguelike auf demselben Procgen-Fundament |
| Grid-Taktik | 10 Parlament | SRPG-Grid |
| Audio-Sync / Rhythmus | 8 Frequenz (Shmup), 6 Amboss (Crafting-Rhythmus) | Gemeinsame Beat-Sync-Infrastruktur |
| Overworld-Exploration + Ressource/Creature | 7 Sporenwolke (Sammeln), 9 Knochenhain (Survival) | Overworld + Tag/Nacht + Ressourcen-Kern |
| Zeitebenen / Point-and-click | 11 Glaszeit | Layer-Switching-Spezialfall |

**Lesart:** ~7 Kerne decken 13 Welten. Priorisierung des Rest-Ausbaus = Kerne mit der höchsten
Wiederverwendung zuerst (Iso-Tilemap, orthogonaler Action-Kern, Procgen).

---

## 5. Meilensteine

- **M0 — erledigt:** Loom, Hub (Meridian), Kernsysteme.
- **M1 — Vertical Slice:** Welt 2–4 echt implementiert; eine vollständige Dependency-Kette
  funktional; Bessi ab Welt 3 präsent; Arm in drei Modi; Save/Load über den gesamten Bogen.
- **M2 — Decision Gate:** Slice durchspielen + playtesten. „Fun-pro-Stunde" bewerten, Aufwand pro
  Welt hochrechnen, ggf. Welt-Anzahl/Genre-Liste anpassen — **bevor** der Rest gebaut wird.
- **M3 — Rest nach Engine-Clustern** (Reihenfolge aus §4: höchste Wiederverwendung zuerst).
- **M4 — Narrative Schicht:** Journal-Pacing (7 Einträge), Bessi-Zustände, Endings,
  Vela-Bossfight (`drehbuch-umsetzung.md` §3).

---

## 6. Risiko-Mitigationen (aus dem Design-Review)

- **Gating vs. freie Loom-Navigation:** Das GDD verspricht freie Reihenfolge, aber mehrere
  Item-Dependencies sind harte Schlösser. → **2–3 Welten bewusst ungated/optional** halten, damit
  das Versprechen real wird.
- **Erzwungenes 4-Welten-Scheitern:** Narrativ stark, mechanisch heikel (Gefahr: wirkt wie Bug).
  → Sorgfältiges Telegrafieren, Option 3 aus dem Umsetzungsplan (Spieler darf versuchen, merkt
  selbst die Unmöglichkeit).
- **Frustrations-Spikes:** Memory-Drain-Game-Over (Welt 5) und Roguelike-Permadeath (Welt 13)
  brechen den sonst explorativ-emotionalen Ton. → Mit Accessibility-/Difficulty-Optionen abfedern
  (`systems/difficulty.rs` existiert bereits).
- **Emotionale Monotonie:** Auffällig viele Welten kreisen um Erinnerung/Verlust (4, 5, 9, 11, 13).
  → Bewusst Ton-Kontraste setzen (mehr wie Sporenwolke/Krähen), Levity nicht nur über Amigos Witze.

---

## 7. Akzeptanzkriterien des Vertical Slice (M1)

Der Slice gilt als „fertig", wenn:

1. **Navigation:** Loom → Welt 2 → 3 → 4 → zurück zum Loom durchgehend spielbar ist.
2. **Dependency-Kette:** Mindestens eine Cross-World-Kette blockt korrekt (gesperrt ohne Item)
   und entsperrt korrekt (freigeschaltet mit Item).
3. **Companion:** Bessi folgt Amigo ab Welt 3 und ist sichtbar präsent.
4. **Arm:** In jeder der drei Welten ist ein eigener Arm-Modus sichtbar *und* spielrelevant.
5. **Persistenz:** Speichern/Laden behält Fortschritt + Inventar über den gesamten Bogen.

---

## 8. Scope-Hinweis

Dieses Dokument ist eine **Planungs-/Design-Referenz** — es enthält keinen Spielcode. Die
eigentliche Implementierung des Vertical Slice (M1) ist ein separater, größerer Folgeauftrag,
den dieses Dokument anleitet.
