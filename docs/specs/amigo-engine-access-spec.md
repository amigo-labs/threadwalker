# Amigo Engine Access Layer – Game Integration Spec

## Ziel

Threadwalker nutzt 12 Systeme der amigo-engine über eine Game-Layer-Abstraktionsschicht.
Jedes System bekommt ein eigenes Modul unter `game/src/systems/`, das die Engine-API
weltspezifisch konfiguriert und in den Game-Loop integriert.

---

## 1. Adaptive Difficulty

**Engine:** `StatusEffects`, `Economy`, `SimulationRunner` (Speed-Control)
**Game-Modul:** `systems/difficulty.rs`

### Datenmodell

```rust
struct PerformanceTracker {
    deaths_per_checkpoint: HashMap<String, u32>,   // checkpoint_id → count
    world_completion_times: HashMap<String, f64>,   // world_id → seconds
    resource_efficiency: f32,                       // 0.0–1.0
    rewind_count: u32,                              // Thread-Sense Rewinds
}

enum DifficultyTier { Story, Normal, Challenge, ThreadRiss }

struct WorldDifficultyConfig {
    enemy_hp_mult: f32,
    enemy_count_mult: f32,
    drop_rate_mult: f32,
    wave_speed_mult: f32,       // TD
    checkpoint_density: f32,     // Platformer
    loot_quality_mult: f32,      // Roguelike
}
```

### Regeln

- Unsichtbar: Kein UI-Element zeigt den Schwierigkeitsgrad.
- 3 Tode am selben Checkpoint → `Story` tier für diesen Abschnitt.
- Durchrauschen ohne Tod + <50% Zeit → `Challenge` tier.
- `ThreadRiss`-tier: Geheime Bonus-Challenges in jeder Welt, spawnen nur bei `Challenge`-Performance.
- Pro Genre anpassbar: TD = Wave-Speed, Platformer = Checkpoints, Roguelike = Loot-Tabellen.

---

## 2. State Rewind (Thread-Sense)

**Engine:** Neues Feature – siehe `docs/adrs/001-rewind-system.md`
**Game-Modul:** `systems/rewind.rs`

### Game-Layer API (gegen zukünftiges Engine-Feature)

```rust
struct RewindState {
    snapshots: VecDeque<GameSnapshot>,
    max_snapshots: usize,          // 300 = 5 Sekunden bei 60 Hz
    rewind_cost: f32,              // Arm-Wachstum pro Rewind
    total_rewinds: u32,
    destabilization: f32,          // 0.0–1.0, steigt mit jedem Rewind
}
```

### Story-Integration

- Arm-Fähigkeit "Thread-Sense": Rewind für max 5 Sekunden.
- Jeder Rewind erhöht `destabilization` — Post-Processing wird verzerrter.
- Glaszeit: Rewind als Kern-Mechanik (unbegrenzt, aber höherer Cost).
- Akt III Twist: Destabilization > 0.8 → gelöschte Welten im Archiv sichtbar.
- Geheimes Ende: 0 Rewinds → `ArmState::Resolved`.

---

## 3. Cutscene-System (Timeline)

**Engine:** `Timeline`, `TimelinePlayer`, `Track` (CameraPath, Dialogue, Sound, EntitySpawn)
**Game-Modul:** `systems/cutscenes.rs`

### Cutscene-Typen

| Typ | Dauer | Trigger |
|-----|-------|---------|
| Akt-Übergang | 15–30s | Story-Flag |
| Boss-Intro | 8–12s | Boss-Arena betreten |
| Welt-Intro | 5–8s | Erste Welt-Betreten |
| Finale | 60s+ | Archiv-Ende |

### Datenformat (RON)

```ron
(
    id: "act1_to_act2",
    duration: 20.0,
    skippable: true,
    tracks: [
        CameraPath([ (0.0, (240, 135)), (5.0, (480, 270)), (10.0, (240, 135)) ]),
        Dialogue([ (2.0, "orin_warning_01"), (8.0, "amigo_reaction_01") ]),
        Sound([ (0.0, MusicTransition("tension_theme")), (15.0, StopSound) ]),
        EntitySpawn([ (5.0, SpawnEntity("thread_riss", (300, 200))) ]),
    ],
)
```

### Integration

- `GameState::Cutscene(id)` → lädt Timeline aus `assets/data/cutscenes/{id}.ron`.
- `TimelinePlayer::update()` im Game-Loop, `PlaybackState::Finished` → zurück zum vorherigen State.
- Boss-Intros: Kamera-Zoom + Musik-Switch + Dialog-Bark.

---

## 4. Fog of War + Metroidvania

**Engine:** `FogOfWarGrid` (Chebyshev BFS, `TileVisibility`)
**Game-Modul:** `systems/exploration.rs`

### Pro-Welt-Config

```rust
struct ExplorationConfig {
    fog_enabled: bool,
    grid_width: u32,
    grid_height: u32,
    reveal_radius: u32,          // Tiles um den Spieler
    arm_bonus_radius: u32,       // Extra-Radius durch Arm-Upgrades
    persist_explored: bool,      // Explored Tiles bleiben sichtbar
}
```

### Metroidvania-Gates

```rust
enum GateRequirement {
    ArmState(ArmState),          // Mindest-Arm-Level
    CrossWorldItem(String),      // Bestimmtes Item
    StoryFlag(String),           // Story-Fortschritt
}
```

- Rostgarten: Fog bestimmt TD-Lanes. Unerforschte Tiles = keine Creeps, keine Türme.
- Jede Welt: Wiederspielwert durch verborgene Bereiche.
- Arm-Upgrades öffnen Bereiche in bereits besuchten Welten.

---

## 5. Behavior Trees + Utility AI

**Engine:** `BehaviorTree` (BtNode, BtRegistry), `Agent` (Needs, AgentMemory)
**Game-Modul:** `systems/npc_ai.rs`

### Einsatz pro Welt

| Welt | System | Beschreibung |
|------|--------|--------------|
| Meridian (Hub) | Agent/Needs | NPCs mit Tageszyklen, Bedürfnissen, Beziehungen |
| Sporenwolke | BehaviorTree | Kreaturen: Hunger, Flucht, Territorialverhalten |
| Parlament | Agent/Needs | Krähen-Fraktionen mit eigenen Needs |
| Meer | BehaviorTree | Wachen-Patrouillen mit Alertness-States |

### Meridian NPC-Template

```rust
struct MeridianNpc {
    agent: Agent,
    schedule: DaySchedule,       // Wo der NPC zu welcher Tageszeit ist
    relationship: f32,           // -1.0 bis 1.0 mit Amigo
    dialogue_pool: Vec<String>,  // Abhängig von relationship + needs
}
```

- Grist: Tagsüber Schmiede, abends Taverne. Hunger + Social needs.
- Orin: Nachts im Journal schreiben (nur sichtbar als Markierungen).

---

## 6. Spatial Audio

**Engine:** `SpatialEmitter`, `SpatialListener`, `AttenuationModel`, `SpatialAudioSystem`
**Game-Modul:** `systems/spatial_audio.rs`

### Pro-Welt-Config

```rust
struct WorldAudioConfig {
    ambient_emitters: Vec<AmbientSource>,  // Statische Klangquellen
    attenuation: AttenuationModel,         // Linear / InverseSquare
    listener_viewport_half: f32,           // Hörreichweite
}

struct AmbientSource {
    position: (f32, f32),
    sound_id: String,
    max_distance: f32,
    looping: bool,
}
```

### Welt-spezifisch

- **Meer:** Wassergeräusche, Wachen-Schritte, Kanal-Echo. Spieler hört Gefahren vor dem Sehen.
- **Sporenwolke:** Pilze summen positionsabhängig.
- **Frequenz:** Instrumente kommen aus verschiedenen Richtungen (Rhythmus-Gameplay).

---

## 7. Post-Processing pro Welt

**Engine:** `PostProcessPipeline`, `PostEffect` (Bloom, ChromaticAberration, Vignette, CRT, ColorGrading, ColorblindFilter)
**Game-Modul:** `systems/post_processing.rs`

### Welt-Effekt-Profile

```rust
struct WorldPostFx {
    world_id: String,
    effects: Vec<PostEffect>,
}
```

| Welt | Effekte |
|------|---------|
| Glaszeit | Vignette(0.6, 0.8), ColorGrading(1.0, 1.1, 0.6) |
| Frequenz | Bloom(0.3, 1.5), ChromaticAberration(2.0) – pulsiert zum Beat |
| Knochenhain | Vignette(0.8, 0.4), ColorGrading(0.8, 1.2, 0.7) |
| Inv. Meridian | CrtFilter(0.5, 0.3), ColorGrading(1.0, 1.0, -1.0) |

### Arm-Wachstum-Verzerrung

- Global: `ChromaticAberration` steigt mit `ArmState` (Elbow=0, Full=4.0).
- `destabilization` aus Rewind-System addiert Vignette + CA on top.

---

## 8. Lighting pro Welt

**Engine:** `PointLight`, `AmbientLight`, `LightingState`
**Game-Modul:** `systems/lighting.rs`

### Welt-Lighting-Profile

```rust
struct WorldLighting {
    ambient: AmbientLight,
    static_lights: Vec<PointLight>,
}
```

| Welt | Ambient | Lights |
|------|---------|--------|
| Rostgarten | Warm Kupfer (1.0, 0.7, 0.3), 0.4 | Schmelzöfen, Zahnrad-Funken |
| Knochenhain | Kalt Mond (0.5, 0.5, 0.8), 0.2 | Lagerfeuer, Glühwürmchen |
| Kabinett | Dunkel (0.2, 0.15, 0.1), 0.15 | Flackernde Kerzen |
| Meer | Blau-Grün (0.2, 0.4, 0.5), 0.3 | Laternen, Biolumineszenz |

### Bessi als Lichtquelle

```rust
fn bessi_light(form: &BessiForm) -> PointLight {
    match form {
        Spark  => PointLight { color: AMBER, intensity: 0.3, radius: 40.0, .. },
        Flame  => PointLight { color: ORANGE, intensity: 0.5, radius: 60.0, .. },
        Wisp   => PointLight { color: CYAN, intensity: 0.7, radius: 80.0, .. },
        Nova   => PointLight { color: WHITE, intensity: 1.0, radius: 120.0, .. },
    }
}
```

---

## 9. Localization

**Engine:** `LocaleManager` (StringEntry, PluralCategory, fallback chain, variable interpolation)
**Game-Modul:** `systems/localization.rs`

### Setup

- Deutsch (de) = Hauptsprache, Englisch (en) = Fallback.
- Alle Texte über `get_string("key")`, nie hardcoded.
- Dateien: `assets/locale/de.ron`, `assets/locale/en.ron`.

### Konvention

```ron
// assets/locale/de.ron
{
    "title_press_start": "Drücke ENTER zum Starten",
    "item_crystal": Plural(
        one: "{count} Gravitit-Kristall",
        other: "{count} Gravitit-Kristalle",
    ),
    "npc_grist_greeting": "Gute Arbeit. Wer auch immer das geschmiedet hat.",
}
```

### Integration

- `LocaleManager::new("de")` in `Threadwalker::init()`.
- `ctx.locale.get("key")` überall statt String-Literale.
- Sprache wechselbar im Pause-Menü.

---

## 10. Splines

**Engine:** `CatmullRomSpline`, `CubicBezier` (fixed-point arithmetic)
**Game-Modul:** `systems/splines.rs`

### Einsatz

| Feature | Spline-Typ | Beschreibung |
|---------|-----------|--------------|
| Kamera-Follow | CatmullRom | Smooth camera in jeder Welt statt hartem Snap |
| Bessi-Movement | CatmullRom | Bessi folgt Amigo auf Kurve, nicht linear |
| Loom-Fäden | CubicBezier | Verbindungen als animierte Kurven mit Partikeln |
| Projektile | CubicBezier | Boss-Angriffe auf Kurven |

### Loom-Faden-Animation

```rust
struct LoomThread {
    bezier: CubicBezier,
    particle_t: f32,           // 0.0–1.0, animiert
    pulse_speed: f32,
    color: Color,
    active: bool,              // Faden intakt oder gerissen?
}
```

---

## 11. Achievement-System

**Engine:** `AchievementTracker`, `AchievementDef`, `AchievementCondition`
**Game-Modul:** `systems/achievements.rs`

### Achievement-Kategorien

```ron
// assets/data/achievements.ron
[
    // Welt-spezifisch
    (id: "rostgarten_no_tower_loss", name: "Kein Turm fällt",
     condition: Custom("rostgarten_perfect"), hidden: false),
    (id: "glaszeit_speedrun", name: "Zeitmeister",
     condition: Custom("glaszeit_under_5min"), hidden: false),

    // Cross-World
    (id: "all_creatures_bound", name: "Sporenflüsterer",
     condition: FlagSet("sporenwolke_all_bound"), hidden: false),
    (id: "max_relationships", name: "Amigo aller Amigos",
     condition: Custom("all_npcs_max_relationship"), hidden: false),

    // Geheim
    (id: "no_rewind", name: "???",
     condition: StatReached("total_rewinds", 0), hidden: true),
    (id: "thread_riss_all", name: "???",
     condition: All([
         FlagSet("thread_riss_rostgarten"),
         FlagSet("thread_riss_kippfels"),
         // ... alle 13
     ]), hidden: true),
]
```

### Integration

- `AchievementTracker` in `Threadwalker` struct.
- `report_event()` / `set_flag()` / `report_stat()` an relevanten Gameplay-Punkten.
- Toast-Notification bei Unlock über UI-System.

---

## 12. Autosave + Quicksave

**Engine:** `SaveManager` (Rotation, CRC32, Autosave-Slots, Quicksave/Quickload)
**Game-Modul:** `systems/persistence.rs`

### Config

```rust
let config = SaveConfig {
    max_slots: 10,
    autosave_slots: 3,
    autosave_interval_secs: 0.0,  // Manuell getriggert, nicht zeitbasiert
    app_name: "threadwalker".into(),
    compression: false,
};
```

### Save-Trigger

| Event | Save-Typ |
|-------|----------|
| Welt betreten/verlassen | Autosave (3 rotierende Slots) |
| Pause-Menü "Speichern" | Manueller Save |
| F5 | Quicksave (Slot 0) |
| F9 | Quickload (Slot 0) |

### Save-Daten

```rust
#[derive(Serialize, Deserialize)]
struct ThreadwalkerSave {
    player: PlayerData,
    bessi: BessiState,
    world_states: HashMap<String, WorldSaveData>,
    performance: PerformanceTracker,
    achievements: AchievementSaveData,
    rewind: RewindSaveData,
    playtime: f64,
    version: u32,
}
```

### Corruption-Handling

- `SaveError::CorruptedSave` → UI-Warnung, nicht stummer Crash.
- Autosave-Rotation: Maximal 1 kaputter Save verloren.

---

## Modul-Struktur

```
game/src/
├── systems/
│   ├── mod.rs
│   ├── difficulty.rs        // #1 Adaptive Difficulty
│   ├── rewind.rs            // #2 State Rewind (Game-Layer, gegen Engine-API)
│   ├── cutscenes.rs         // #3 Timeline/Cutscenes
│   ├── exploration.rs       // #4 Fog of War + Metroidvania
│   ├── npc_ai.rs            // #5 Behavior Trees + Utility AI
│   ├── spatial_audio.rs     // #6 Spatial Audio
│   ├── post_processing.rs   // #7 Post-Processing
│   ├── lighting.rs          // #8 Lighting
│   ├── localization.rs      // #9 Localization
│   ├── splines.rs           // #10 Splines
│   ├── achievements.rs      // #11 Achievements
│   └── persistence.rs       // #12 Save/Load
```

## Priorität (Implementation Order)

| Phase | Systeme | Begründung |
|-------|---------|------------|
| 0 (jetzt) | 12-Persistence, 9-Localization | Grundlage für alles |
| 1 | 7-PostFx, 8-Lighting, 10-Splines | Visuelle Identität |
| 2 | 3-Cutscenes, 6-SpatialAudio | Atmosphäre + Story |
| 3 | 4-FogOfWar, 5-NPC AI | Gameplay-Tiefe |
| 4 | 1-Difficulty, 11-Achievements | Meta-Systeme |
| 5 | 2-Rewind | Wartet auf Engine-Feature |
