pub mod amboss;
pub mod archiv;
pub mod frequenz;
pub mod glaszeit;
pub mod inverse_meridian;
pub mod kabinett;
pub mod kippfels;
pub mod knochenhain;
pub mod meer;
pub mod meridian;
pub mod parlament;
pub mod rostgarten;
pub mod sporenwolke;

use amigo_engine::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::systems::localization::GameLocale;

// ---------------------------------------------------------------------------
// World trait – jede Welt implementiert dieses Interface
// ---------------------------------------------------------------------------

/// Gemeinsames Interface für alle 13 Welten.
/// Ablehnungsgrund für ein Level, in dem keine Ebene als fest gekennzeichnet
/// ist (Spec feste-ebenen, Engine-ADR-0015).
pub const NO_SOLID_LAYER: &str =
    "keine feste Ebene: im Editor bei der Wand-Ebene „Solid“ ankreuzen";

/// Die Ebenen eines Levels, die eine Welt nicht beim Namen kennt (Spec
/// weitere-ebenen): Sie zeichnet sie unverändert aus ihrem Kachelblatt.
pub fn extra_layers(
    level: &amigo_engine::prelude::LoadedLevel,
    known: &[&str],
) -> Vec<amigo_engine::amigo_core::level_loader::TileLayerData> {
    level
        .layers
        .iter()
        .filter(|layer| !known.contains(&layer.name.as_str()))
        .cloned()
        .collect()
}

/// Zeichnet die weiteren Ebenen einer Welt in der Reihenfolge der Datei.
/// `cam_x`/`cam_y` ist die linke obere Ecke des Bildausschnitts in Weltpixeln.
pub fn draw_extra_layers(
    ctx: &mut amigo_engine::prelude::DrawContext,
    layers: &[amigo_engine::amigo_core::level_loader::TileLayerData],
    tile: f32,
    tileset: &str,
    (cam_x, cam_y): (f32, f32),
) {
    let origin = amigo_engine::prelude::RenderVec2::new(-cam_x, -cam_y);
    for layer in layers {
        ctx.draw_level_layer(layer, tile as u32, tileset, origin);
    }
}

/// Anzeigename einer Welt in der gewählten Sprache (HUD, Loom, Übergang).
/// Der Key entsteht aus der ID; `every_world_has_a_name_and_subtitle_in_both_languages`
/// (tests/consistency.rs) prüft, dass es ihn für jede Welt gibt.
pub fn world_name(locale: &GameLocale, world_id: &str) -> String {
    locale.get(&format!("world_{world_id}_name"))
}

/// Untertitel einer Welt in der gewählten Sprache (Loom).
pub fn world_subtitle(locale: &GameLocale, world_id: &str) -> String {
    locale.get(&format!("world_{world_id}_subtitle"))
}

pub trait World {
    fn init(&mut self, ctx: &mut GameContext);
    fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction;
    /// Zeichnet die Welt. `locale` liefert alle UI-Texte (HUD, Hinweise,
    /// Dialog-Rahmen) – Welten halten keine hardcodierten Strings.
    fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale);

    /// Bildschirm-Position (in virtuellen Pixeln), an der Bessi neben Amigo
    /// schweben soll. `None` = Bessi wird in dieser Welt nicht gezeichnet
    /// (z.B. bevor der Spieler sie im Rostgarten trifft).
    fn companion_pos(&self, _player: &PlayerData) -> Option<(f32, f32)> {
        None
    }

    /// Serialisiert den Welt-Zustand für das Rewind-System (Thread-Sense).
    /// `None` = Welt unterstützt kein Rewind (Default).
    fn snapshot(&self) -> Option<Vec<u8>> {
        None
    }

    /// Stellt einen mit `snapshot` erzeugten Zustand wieder her.
    fn restore(&mut self, _data: &[u8]) {}

    /// Hash über alles, was sich in der Welt im Spielverlauf ändert (Spec
    /// `replays`): gleiche Eingaben, gleicher Hash. `None` = die Welt bietet
    /// noch keinen. Darstellung (Animationen) gehört nicht hinein.
    fn state_hash(&self) -> Option<u64> {
        None
    }

    /// Die Mark-Salbe füllt Amigos eigenes Leben in dieser Welt auf (Leben,
    /// Resonanz …). `true`, wenn etwas fehlte und aufgefüllt wurde. Welten
    /// ohne eigenes Leben behalten die Vorgabe (Spec mark-salbe, AC-05).
    fn heal_with_salve(&mut self, _player: &PlayerData) -> bool {
        false
    }
}

/// Trägt eine Mark-Salbe auf, wenn Amigo verletzt ist: Lebenspunkte aufs
/// Maximum, die aktive Welt füllt ihr Leben auf, eine Salbe wird verbraucht.
/// Ohne Verletzung bleibt sie (Spec mark-salbe, AC-03, AC-04).
pub fn apply_marrow_salve(player: &mut PlayerData, world: Option<&mut ActiveWorld>) -> bool {
    if !player.inventory.has("marrow_salve") {
        return false;
    }
    let world_healed = world.is_some_and(|w| w.inner.heal_with_salve(player));
    if !world_healed && player.hp >= player.max_hp {
        return false;
    }
    player.hp = player.max_hp;
    player.inventory.remove("marrow_salve", 1)
}

/// Rückgabewert von World::update – steuert Zustandsübergänge.
#[derive(Debug, Clone, PartialEq)]
pub enum WorldAction {
    /// Welt läuft weiter.
    Continue,
    /// Spieler verlässt die Welt zurück zum Loom.
    ExitToLoom,
    /// Welt abgeschlossen mit Stern-Bewertung.
    Complete { stars: u8 },
}

// ---------------------------------------------------------------------------
// Sprites mit Rückfall
// ---------------------------------------------------------------------------

/// Zeichnet den Sprite `name` mit der linken oberen Ecke bei (x, y); ist er
/// nicht geladen, stattdessen `fallback`. So zeichnet eine Welt nie nichts,
/// und Tests ohne geladene Assets sehen weiter die Szene aus Rechtecken.
pub(crate) fn sprite_or(
    ctx: &mut DrawContext,
    name: &str,
    x: f32,
    y: f32,
    flip: bool,
    fallback: impl FnOnce(&mut DrawContext),
) {
    let before = ctx.sprites.len();
    ctx.draw_sprite_ex(name, RenderVec2::new(x, y), |s| s.flip_x = flip);
    if ctx.sprites.len() == before {
        fallback(ctx);
    }
}

// ---------------------------------------------------------------------------
// Genre-Typen
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Genre {
    Hub,
    Platformer,
    TowerDefense,
    DungeonCrawler,
    Stealth,
    FarmingCrafting,
    Collection,
    RhythmShmup,
    Survival,
    TacticsRPG,
    PuzzleAdventure,
    StoryRPG,
    Roguelike,
}

impl Genre {
    /// Alle Varianten (für Konsistenztests: jede braucht einen Locale-Key).
    pub const ALL: [Genre; 13] = [
        Genre::Hub,
        Genre::Platformer,
        Genre::TowerDefense,
        Genre::DungeonCrawler,
        Genre::Stealth,
        Genre::FarmingCrafting,
        Genre::Collection,
        Genre::RhythmShmup,
        Genre::Survival,
        Genre::TacticsRPG,
        Genre::PuzzleAdventure,
        Genre::StoryRPG,
        Genre::Roguelike,
    ];

    /// Locale-Key des Anzeigenamens (de.ron/en.ron, Abschnitt Genres).
    pub fn locale_key(&self) -> &'static str {
        match self {
            Genre::Hub => "genre_hub",
            Genre::Platformer => "genre_platformer",
            Genre::TowerDefense => "genre_tower_defense",
            Genre::DungeonCrawler => "genre_dungeon_crawler",
            Genre::Stealth => "genre_stealth",
            Genre::FarmingCrafting => "genre_farming_crafting",
            Genre::Collection => "genre_collection",
            Genre::RhythmShmup => "genre_rhythm_shmup",
            Genre::Survival => "genre_survival",
            Genre::TacticsRPG => "genre_tactics_rpg",
            Genre::PuzzleAdventure => "genre_puzzle_adventure",
            Genre::StoryRPG => "genre_story_rpg",
            Genre::Roguelike => "genre_roguelike",
        }
    }
}

// ---------------------------------------------------------------------------
// World Definition (geladen aus worlds.ron)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct WorldDefinition {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub genre: Genre,
    pub position: (f32, f32),
    pub color: (f32, f32, f32),
    pub locked: bool,
    pub required_items: Vec<String>,
    pub connections: Vec<String>,
}

// TODO(M3): Wird geladen, aber nicht gezeichnet – Story-Fäden auf dem Loom
// (z. B. knochenhain → archiv ab `act3_start`) kommen mit dem
// Loom-Rendering (siehe LoomThread in systems/splines.rs).
#[derive(Debug, Clone, Deserialize)]
pub struct StoryThread {
    pub from: String,
    pub to: String,
    pub visible_after: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WorldsData {
    pub worlds: Vec<WorldDefinition>,
    #[serde(default)]
    pub story_threads: Vec<StoryThread>,
}

// ---------------------------------------------------------------------------
// World Registry – lädt und verwaltet Welt-Definitionen
// ---------------------------------------------------------------------------

pub struct WorldRegistry {
    pub definitions: HashMap<String, WorldDefinition>,
    pub ordered_ids: Vec<String>,
    pub story_threads: Vec<StoryThread>,
}

impl Default for WorldRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldRegistry {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
            ordered_ids: Vec::new(),
            story_threads: Vec::new(),
        }
    }

    /// Lädt Welt-Definitionen aus eingebettetem RON-String.
    pub fn load_embedded() -> Self {
        let ron_str = include_str!("../../../assets/data/worlds.ron");
        let data: WorldsData = ron::from_str(ron_str).expect("Failed to parse worlds.ron");

        let ordered_ids: Vec<String> = data.worlds.iter().map(|w| w.id.clone()).collect();
        let mut definitions = HashMap::new();
        for world in data.worlds {
            definitions.insert(world.id.clone(), world);
        }

        Self {
            definitions,
            ordered_ids,
            story_threads: data.story_threads,
        }
    }

    pub fn get(&self, id: &str) -> Option<&WorldDefinition> {
        self.definitions.get(id)
    }

    /// Alle Welt-IDs in der Reihenfolge wie sie definiert sind.
    pub fn ordered_ids(&self) -> &[String] {
        &self.ordered_ids
    }

    /// Alle Welten außer dem Hub, in Definitionsreihenfolge. Der Hub
    /// (Meridian) liefert nie `WorldAction::Complete` und zählt daher nicht
    /// zum Abschluss aller Welten.
    pub fn non_hub_ids(&self) -> Vec<String> {
        self.ordered_ids
            .iter()
            .filter(|id| {
                self.definitions
                    .get(*id)
                    .is_some_and(|d| d.genre != Genre::Hub)
            })
            .cloned()
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Active World – Wrapper der die richtige Welt-Implementierung hält
// ---------------------------------------------------------------------------

pub struct ActiveWorld {
    pub world_id: String,
    pub genre: Genre,
    inner: Box<dyn World>,
}

impl ActiveWorld {
    /// Erstellt und initialisiert eine Welt anhand ihrer ID.
    pub fn create(world_id: &str, ctx: &mut GameContext) -> Option<Self> {
        let registry = WorldRegistry::load_embedded();
        let def = registry.get(world_id)?;
        let genre = def.genre.clone();

        // Echte Welten werden per ID aufgelöst; alles andere bleibt vorerst Stub.
        let mut inner: Box<dyn World> = match world_id {
            "meridian" => Box::new(meridian::MeridianWorld::new()),
            "kippfels" => Box::new(kippfels::KippfelsWorld::new()),
            "rostgarten" => Box::new(rostgarten::RostgartenWorld::new()),
            "kabinett" => Box::new(kabinett::KabinettWorld::new()),
            "meer" => Box::new(meer::MeerWorld::new()),
            "amboss" => Box::new(amboss::AmbossWorld::new()),
            "sporenwolke" => Box::new(sporenwolke::SporenwolkeWorld::new()),
            "frequenz" => Box::new(frequenz::FrequenzWorld::new()),
            "knochenhain" => Box::new(knochenhain::KnochenhainWorld::new()),
            "parlament" => Box::new(parlament::ParlamentWorld::new()),
            "glaszeit" => Box::new(glaszeit::GlaszeitWorld::new()),
            "inverse_meridian" => Box::new(inverse_meridian::InverseMeridianWorld::new()),
            "archiv" => Box::new(archiv::ArchivWorld::new()),
            _ => Box::new(StubWorld::new(world_id, &genre)),
        };

        inner.init(ctx);

        Some(Self {
            world_id: world_id.to_string(),
            genre,
            inner,
        })
    }

    /// Für Tests: eine Welt, die nicht aus der Registry kommt.
    #[cfg(test)]
    pub(crate) fn from_world(world_id: &str, genre: Genre, inner: Box<dyn World>) -> Self {
        Self {
            world_id: world_id.to_string(),
            genre,
            inner,
        }
    }

    pub fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> WorldAction {
        self.inner.update(ctx, player)
    }

    pub fn draw(&self, ctx: &mut DrawContext, player: &PlayerData, locale: &GameLocale) {
        self.inner.draw(ctx, player, locale);
    }

    /// Wo Bessi in der aktiven Welt schweben soll (falls überhaupt).
    pub fn companion_pos(&self, player: &PlayerData) -> Option<(f32, f32)> {
        self.inner.companion_pos(player)
    }

    /// Rewind-Snapshot der aktiven Welt (None = nicht unterstützt).
    pub fn snapshot(&self) -> Option<Vec<u8>> {
        self.inner.snapshot()
    }

    /// Zustands-Hash der aktiven Welt (None = nicht unterstützt).
    pub fn state_hash(&self) -> Option<u64> {
        self.inner.state_hash()
    }

    /// Rewind-Restore der aktiven Welt.
    pub fn restore(&mut self, data: &[u8]) {
        self.inner.restore(data);
    }
}

// ---------------------------------------------------------------------------
// Stub World – Platzhalter für noch nicht implementierte Welten
// ---------------------------------------------------------------------------

pub struct StubWorld {
    name: String,
    genre: Genre,
}

impl StubWorld {
    pub fn new(id: &str, genre: &Genre) -> Self {
        Self {
            name: id.to_string(),
            genre: genre.clone(),
        }
    }
}

impl World for StubWorld {
    fn init(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, _player: &mut PlayerData) -> WorldAction {
        if input::pressed(ctx, act::CANCEL) {
            return WorldAction::ExitToLoom;
        }
        WorldAction::Continue
    }

    fn draw(&self, ctx: &mut DrawContext, _player: &PlayerData, locale: &GameLocale) {
        ctx.draw_rect(crate::view_rect(), Color::new(0.05, 0.05, 0.1, 1.0));
        ctx.draw_text(
            &format!("{} ({})", self.name, locale.get(self.genre.locale_key())),
            140.0,
            120.0,
            Color::WHITE,
        );
        ctx.draw_text(
            &locale.get("stub_coming_soon"),
            180.0,
            145.0,
            Color::new(0.5, 0.5, 0.5, 1.0),
        );
        ctx.draw_text(
            &locale.get("stub_back"),
            160.0,
            200.0,
            Color::new(0.4, 0.4, 0.4, 1.0),
        );
    }
}
