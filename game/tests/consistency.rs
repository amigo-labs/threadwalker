//! Regressionstests für die im Deep Scan gefundenen Fehlerklassen:
//! RON-Parsebarkeit, ID-/Flag-/Locale-Konsistenz zwischen Code und Assets,
//! Save/Load-Roundtrip und Kernlogik (Rewind, Splines, Inventar, Arm).

use std::collections::HashSet;

use amigo_engine::amigo_core::achievements::AchievementCondition;
use amigo_engine::amigo_core::localization::StringEntry;
use rustc_hash::FxHashMap;

use threadwalker::bessi::bessi::BessiForm;
use threadwalker::bessi::bessi_behavior::update_bessi_form;
use threadwalker::bessi::BessiState;
use threadwalker::cross_world::items::ItemCatalog;
use threadwalker::loom::LoomState;
use threadwalker::player::arm::{ArmProgression, ArmState};
use threadwalker::player::journal::Journal;
use threadwalker::player::PlayerData;
use threadwalker::story::acts::Act;
use threadwalker::story::dialogue::DialogueRunner;
use threadwalker::story::flags::FlagRegistry;
use threadwalker::systems::achievements::GameAchievements;
use threadwalker::systems::difficulty::PerformanceTracker;
use threadwalker::systems::localization::GameLocale;
use threadwalker::systems::persistence::{GamePersistence, ThreadwalkerSave, SAVE_VERSION};
use threadwalker::systems::rewind::{GameRewind, GameSnapshot};
use threadwalker::systems::splines::{CameraPath, LoomThread};
use threadwalker::worlds::meridian::{MERIDIAN_DIALOGUES, PORTAL_FLAG};
use threadwalker::worlds::{Genre, WorldRegistry};

// ---------------------------------------------------------------------------
// RON-Parse (alle eingebetteten Asset-Dateien)
// ---------------------------------------------------------------------------

#[test]
fn all_embedded_ron_files_parse() {
    // Jeder Loader panict bei defektem RON – der Test schlägt dann fehl.
    let _ = WorldRegistry::load_embedded();
    let _ = ItemCatalog::load_embedded();
    let _ = FlagRegistry::load_embedded();
    let _ = ArmProgression::load_embedded();
    let _ = GameLocale::load_embedded();
    let _ = GameAchievements::load_embedded();
}

// ---------------------------------------------------------------------------
// worlds.ron ↔ items.ron ↔ story_flags.ron
// ---------------------------------------------------------------------------

#[test]
fn world_required_items_exist_in_item_catalog() {
    let registry = WorldRegistry::load_embedded();
    let catalog = ItemCatalog::load_embedded();
    for def in registry.definitions.values() {
        for item in &def.required_items {
            assert!(
                catalog.get(item).is_some(),
                "Welt '{}' verlangt Item '{}', das nicht in items.ron existiert",
                def.id,
                item
            );
        }
    }
}

#[test]
fn world_connections_reference_existing_worlds() {
    let registry = WorldRegistry::load_embedded();
    for def in registry.definitions.values() {
        for conn in &def.connections {
            assert!(
                registry.get(conn).is_some(),
                "Welt '{}' verbindet zu unbekannter Welt '{}'",
                def.id,
                conn
            );
        }
    }
}

#[test]
fn item_source_worlds_exist() {
    let registry = WorldRegistry::load_embedded();
    let catalog = ItemCatalog::load_embedded();
    for item in catalog.items.values() {
        assert!(
            registry.get(&item.source_world).is_some(),
            "Item '{}' hat unbekannte source_world '{}'",
            item.id,
            item.source_world
        );
    }
}

#[test]
fn every_world_has_registered_complete_flag() {
    let registry = WorldRegistry::load_embedded();
    let flags = FlagRegistry::load_embedded();
    for id in registry.ordered_ids() {
        let flag = format!("{}_complete", id);
        assert!(
            flags.is_known(&flag),
            "Abschluss-Flag '{}' fehlt in story_flags.ron",
            flag
        );
    }
}

#[test]
fn code_set_flags_are_registered() {
    // Spiegelbild aller Flags, die der Code setzt (states.rs, Welten,
    // Meridian-Dialoge, Bessi-Evolution). Bei neuen set_flag-Aufrufen hier
    // ergänzen – die Debug-Warnung in PlayerData::set_flag deckt Laufzeit ab.
    let flags = FlagRegistry::load_embedded();
    for flag in [
        "act1_start",
        "act2_start",
        "act3_start",
        "bessi_found",
        "bessi_evolved",
        "talked_about_arm",
        "used_loom_portal",
    ] {
        assert!(
            flags.is_known(flag),
            "Im Code gesetztes Flag '{}' ist nicht in story_flags.ron registriert",
            flag
        );
    }
}

/// Jedes Flag, das der Code mit einem String-Literal setzt, steht in
/// `story_flags.ron` – auch in neuen Welten, ohne die Liste oben zu pflegen.
/// Flags aus einer Funktion (Fraktionen des Parlaments) sieht der Scanner
/// nicht; sie stehen unten von Hand.
#[test]
fn every_flag_literal_set_in_code_is_registered() {
    let flags = FlagRegistry::load_embedded();
    let mut sources = Vec::new();
    rust_sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut sources,
    );
    let mut found = 0;
    for (path, text) in &sources {
        for (at, _) in text.match_indices("set_flag(") {
            let rest = text[at + "set_flag(".len()..].trim_start();
            let Some(literal) = rest.strip_prefix('"') else {
                continue;
            };
            let Some(end) = literal.find('"') else {
                continue;
            };
            let flag = &literal[..end];
            found += 1;
            assert!(
                flags.is_known(flag),
                "{path}: Flag '{flag}' ist nicht in story_flags.ron registriert"
            );
        }
    }
    assert!(found > 10, "der Scanner findet die set_flag-Aufrufe nicht");

    for flag in ["parlament_raben", "parlament_dohlen", "parlament_elstern"] {
        assert!(
            flags.is_known(flag),
            "Fraktions-Flag '{flag}' ist nicht in story_flags.ron registriert"
        );
    }
}

#[test]
fn achievement_flag_conditions_are_registered_flags() {
    let achievements = GameAchievements::load_embedded();
    let flags = FlagRegistry::load_embedded();

    fn collect_flags(cond: &AchievementCondition, out: &mut Vec<String>) {
        match cond {
            AchievementCondition::FlagSet(f) => out.push(f.clone()),
            AchievementCondition::All(list) | AchievementCondition::Any(list) => {
                for c in list {
                    collect_flags(c, out);
                }
            }
            _ => {}
        }
    }

    for def in achievements.tracker.all_definitions() {
        let mut used = Vec::new();
        collect_flags(&def.condition, &mut used);
        for flag in used {
            assert!(
                flags.is_known(&flag),
                "Achievement '{}' referenziert unregistriertes Flag '{}'",
                def.id,
                flag
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Locale-Konsistenz (de ↔ en ↔ items.ron)
// ---------------------------------------------------------------------------

fn parse_locale(src: &str) -> FxHashMap<String, StringEntry> {
    ron::from_str(src).expect("Locale-RON nicht parsebar")
}

#[test]
fn locale_files_have_identical_key_sets() {
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    let en = parse_locale(include_str!("../../assets/locale/en.ron"));

    let de_keys: HashSet<&String> = de.keys().collect();
    let en_keys: HashSet<&String> = en.keys().collect();
    let only_de: Vec<_> = de_keys.difference(&en_keys).collect();
    let only_en: Vec<_> = en_keys.difference(&de_keys).collect();
    assert!(
        only_de.is_empty() && only_en.is_empty(),
        "Locale-Drift – nur in de.ron: {:?}, nur in en.ron: {:?}",
        only_de,
        only_en
    );
}

#[test]
fn locale_item_keys_match_item_catalog() {
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    let catalog = ItemCatalog::load_embedded();

    let locale_item_ids: HashSet<String> = de
        .keys()
        .filter_map(|k| k.strip_prefix("item_").map(str::to_string))
        .collect();
    let catalog_ids: HashSet<String> = catalog.items.keys().cloned().collect();

    let stale: Vec<_> = locale_item_ids.difference(&catalog_ids).collect();
    let missing: Vec<_> = catalog_ids.difference(&locale_item_ids).collect();
    assert!(
        stale.is_empty() && missing.is_empty(),
        "item_-Keys ↔ items.ron Drift – Karteileichen: {:?}, fehlende: {:?}",
        stale,
        missing
    );
}

/// Weltnamen und Untertitel kommen aus der Locale (HUD, Loom, Übergang).
/// Die Keys entstehen aus der Welt-ID, der Literal-Scanner sieht sie nicht.
/// `worlds.ron` bleibt die deutsche Quelle und deckt sich mit de.ron.
#[test]
fn every_world_has_a_name_and_subtitle_in_both_languages() {
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    let en = parse_locale(include_str!("../../assets/locale/en.ron"));
    let simple = |table: &FxHashMap<String, StringEntry>, key: &str| match table.get(key) {
        Some(StringEntry::Simple(text)) => text.clone(),
        _ => panic!("Locale-Key '{key}' fehlt"),
    };
    let registry = WorldRegistry::load_embedded();
    for id in registry.ordered_ids() {
        let def = registry.get(id).expect("Welt in der Registry");
        let (name, subtitle) = (format!("world_{id}_name"), format!("world_{id}_subtitle"));
        assert_eq!(simple(&de, &name), def.name, "{name}");
        assert_eq!(simple(&de, &subtitle), def.subtitle, "{subtitle}");
        assert!(!simple(&en, &name).is_empty());
        assert_ne!(simple(&en, &subtitle), def.subtitle, "{subtitle} übersetzt");
    }

    let mut locale = GameLocale::load_embedded();
    assert_eq!(threadwalker::worlds::world_name(&locale, "meer"), "Meer");
    locale.set_locale("en");
    assert_eq!(threadwalker::worlds::world_name(&locale, "meer"), "Sea");
    assert_eq!(
        threadwalker::worlds::world_subtitle(&locale, "meer"),
        "The still water lies"
    );
}

/// Die Meridian-Dialoge sind übersetzt: Jeder Knoten hat `dlg_<id>`, jede
/// Auswahl `dlg_<id>_choice_<n>`, jeder Sprecher ist ein Locale-Key. Der
/// deutsche Text in den Dialogdaten (er bestimmt das Tempo der Schrift)
/// deckt sich mit de.ron.
#[test]
fn meridian_dialogues_are_translated() {
    use threadwalker::ui::dialogue_ui::{choice_text, node_text, DIALOG_LINE_CHARS};
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    let en = parse_locale(include_str!("../../assets/locale/en.ron"));
    let mut runner = DialogueRunner::new();
    runner.load_from_str(MERIDIAN_DIALOGUES);
    let german = GameLocale::load_embedded();
    let mut english = GameLocale::load_embedded();
    english.set_locale("en");

    for node in runner.nodes.values() {
        assert!(
            de.contains_key(&node.speaker) && en.contains_key(&node.speaker),
            "Sprecher '{}' von '{}' ist kein Locale-Key",
            node.speaker,
            node.id
        );
        assert_eq!(node_text(node, &german), node.text, "{}", node.id);
        let translated = node_text(node, &english);
        assert_ne!(translated, node.text, "{} ist nicht übersetzt", node.id);
        let lines = threadwalker::ui::dialogue_ui::wrap_text(&translated, DIALOG_LINE_CHARS);
        assert!(
            lines.len() <= 2,
            "{} braucht {} Zeilen",
            node.id,
            lines.len()
        );
        for (i, choice) in node.choices.iter().enumerate() {
            assert_eq!(choice_text(node, i, &german), choice.text, "{}", node.id);
            assert_ne!(choice_text(node, i, &english), choice.text, "{}", node.id);
        }
    }
}

#[test]
fn locale_keys_used_in_code_exist() {
    // Scannt game/src nach `locale.get("…")`, `locale.get_fmt("…")` und
    // `locale.get_plural("…")`, auch wenn das Literal erst auf der nächsten
    // Zeile steht. Ein Tippfehler im Code würde sonst zur Laufzeit nur als
    // Key-Echo auffallen.
    fn collect(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).expect("src lesbar") {
            let path = entry.expect("Eintrag lesbar").path();
            if path.is_dir() {
                collect(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let src = std::fs::read_to_string(&path).expect("Quelle lesbar");
                for needle in ["locale.get(", "locale.get_fmt(", "locale.get_plural("] {
                    for (idx, _) in src.match_indices(needle) {
                        // rustfmt bricht lange Aufrufe um: Das Literal darf
                        // nach Leerraum auf der nächsten Zeile stehen.
                        let rest = src[idx + needle.len()..].trim_start();
                        let Some(rest) = rest.strip_prefix('"') else {
                            continue;
                        };
                        if let Some(end) = rest.find('"') {
                            out.push((path.display().to_string(), rest[..end].to_string()));
                        }
                    }
                }
            }
        }
    }

    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut used = Vec::new();
    collect(&src_dir, &mut used);
    assert!(
        !used.is_empty(),
        "Scanner hat keine Locale-Aufrufe gefunden"
    );

    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    for (file, key) in used {
        assert!(
            de.contains_key(&key),
            "{} benutzt Locale-Key '{}', der nicht in de.ron existiert",
            file,
            key
        );
    }
}

#[test]
fn every_genre_has_locale_key() {
    // Genre-Labels werden über locale_key() aufgelöst (kein Literal im Code,
    // daher vom Quelltext-Scanner nicht erfasst).
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    for genre in Genre::ALL {
        assert!(
            de.contains_key(genre.locale_key()),
            "Genre {:?} ohne Locale-Key '{}'",
            genre,
            genre.locale_key()
        );
    }
}

#[test]
fn locale_lookup_and_toggle_work() {
    let mut locale = GameLocale::load_embedded();
    assert_eq!(locale.current_locale(), "de");
    assert_eq!(locale.get("inventory_title"), "Inventar");
    assert!(locale.get_plural("item_health_potion", 2).contains("2"));

    locale.toggle_language();
    assert_eq!(locale.current_locale(), "en");
    assert_eq!(locale.get("inventory_title"), "Inventory");
    locale.toggle_language();
    assert_eq!(locale.current_locale(), "de");
}

// ---------------------------------------------------------------------------
// Save/Load-Roundtrip + Versions-Check
// ---------------------------------------------------------------------------

#[test]
fn save_roundtrip_preserves_state() {
    let mut player = PlayerData {
        gold: 42,
        playtime: 123.5,
        ..PlayerData::default()
    };
    player.set_flag("bessi_found");
    player.worlds_completed.insert("kippfels".into());
    player.inventory.add("gravitit_crystal", 1);

    let bessi = BessiState::default();
    let mut rewind = GameRewind::default();
    rewind.total_rewinds = 7;
    rewind.destabilization = 0.14;
    let performance = PerformanceTracker::default();

    let save = GamePersistence::build_save(
        &player,
        &bessi,
        &rewind,
        &performance,
        &GameAchievements::load_embedded(),
    );
    assert_eq!(save.version, SAVE_VERSION);
    // playtime-Metadata ist von player.playtime abgeleitet (eine Quelle).
    assert_eq!(save.playtime, player.playtime);

    let json = serde_json::to_string(&save).expect("Save serialisierbar");
    let restored: ThreadwalkerSave = serde_json::from_str(&json).expect("Save deserialisierbar");

    assert_eq!(restored.player.gold, 42);
    assert!(restored.player.story_flags.contains("bessi_found"));
    assert!(restored.player.worlds_completed.contains("kippfels"));
    assert_eq!(restored.player.inventory.count("gravitit_crystal"), 1);
    assert_eq!(restored.rewind.total_rewinds, 7);
    assert!((restored.rewind.destabilization - 0.14).abs() < f32::EPSILON);

    // Rückrichtung: Save-Daten in eine frische GameRewind-Instanz anwenden.
    let mut fresh = GameRewind::default();
    fresh.apply_save_data(&restored.rewind);
    assert_eq!(fresh.total_rewinds, 7);
    assert!(!fresh.is_rewinding());
    assert_eq!(fresh.buffer_len(), 0);
}

#[test]
fn newer_save_version_is_rejected() {
    let player = PlayerData::default();
    let mut save = GamePersistence::build_save(
        &player,
        &BessiState::default(),
        &GameRewind::default(),
        &PerformanceTracker::default(),
        &GameAchievements::load_embedded(),
    );
    assert!(GamePersistence::validate_version(&save).is_ok());
    save.version = SAVE_VERSION + 1;
    assert!(GamePersistence::validate_version(&save).is_err());
}

#[test]
fn save_roundtrip_preserves_achievements() {
    // Bug: Achievement-Fortschritt stand nicht im Save. Nach Neustart/Quickload
    // wurden alle Achievements über die gespiegelten Flags erneut freigeschaltet
    // (Toast-Spam) und Stat-basierte Achievements gingen verloren.
    let mut achievements = GameAchievements::load_embedded();
    achievements.tracker.set_flag("bessi_found");
    let _ = achievements.drain_recent();
    assert!(achievements.tracker.is_unlocked("bessi_found"));

    let save = GamePersistence::build_save(
        &PlayerData::default(),
        &BessiState::default(),
        &GameRewind::default(),
        &PerformanceTracker::default(),
        &achievements,
    );
    let json = serde_json::to_string(&save).expect("Save serialisierbar");
    let restored: ThreadwalkerSave = serde_json::from_str(&json).expect("Save deserialisierbar");

    let mut fresh = GameAchievements::load_embedded();
    fresh.apply_save_data(restored.achievements.as_ref());
    assert!(
        fresh.tracker.is_unlocked("bessi_found"),
        "Achievement-Fortschritt muss den Save-Roundtrip überleben"
    );
    assert!(
        fresh.drain_recent().is_empty(),
        "geladene Achievements dürfen keinen neuen Toast erzeugen"
    );
}

#[test]
fn v1_save_without_achievements_still_loads() {
    // Migrationspfad: Saves der Version 1 haben kein achievements-Feld.
    let save = GamePersistence::build_save(
        &PlayerData::default(),
        &BessiState::default(),
        &GameRewind::default(),
        &PerformanceTracker::default(),
        &GameAchievements::load_embedded(),
    );
    let mut value = serde_json::to_value(&save).expect("Save serialisierbar");
    let obj = value.as_object_mut().expect("Save ist ein JSON-Objekt");
    obj.remove("achievements");
    obj.insert("version".into(), serde_json::json!(1));

    let restored: ThreadwalkerSave =
        serde_json::from_value(value).expect("v1-Save ohne Achievements muss ladbar bleiben");
    assert_eq!(restored.version, 1);
    assert!(restored.achievements.is_none());
    assert!(GamePersistence::validate_version(&restored).is_ok());

    // Ohne gespeicherte Daten startet der Tracker sauber (keine Altlasten
    // aus der laufenden Session).
    let mut tracker = GameAchievements::load_embedded();
    tracker.tracker.set_flag("bessi_found");
    tracker.apply_save_data(restored.achievements.as_ref());
    assert!(!tracker.tracker.is_unlocked("bessi_found"));
}

// ---------------------------------------------------------------------------
// Loom: Lock-Status folgt dem Inventar in beide Richtungen
// ---------------------------------------------------------------------------

#[test]
fn loom_locks_follow_inventory_both_ways() {
    // Bug: Knoten wurden nur entsperrt, nie wieder gesperrt. Nach einem
    // Quickload auf einen Stand ohne das Item blieb die Welt betretbar.
    let mut loom = LoomState::from_registry();
    let registry = WorldRegistry::load_embedded();
    let gated = registry
        .definitions
        .values()
        .find(|d| d.locked && !d.required_items.is_empty())
        .expect("mindestens eine Welt mit Item-Schloss in worlds.ron");

    let mut player = PlayerData::default();
    let is_locked = |loom: &LoomState| {
        loom.nodes
            .iter()
            .find(|n| n.id == gated.id)
            .expect("Knoten existiert")
            .locked
    };

    loom.sync_with_player(&player);
    assert!(is_locked(&loom), "ohne Items muss der Knoten gesperrt sein");

    for item in &gated.required_items {
        player.inventory.add(item, 1);
    }
    loom.sync_with_player(&player);
    assert!(
        !is_locked(&loom),
        "mit allen Items muss der Knoten offen sein"
    );

    // Quickload auf einen Stand ohne Items: Schloss muss zurückkommen.
    let earlier = PlayerData::default();
    loom.sync_with_player(&earlier);
    assert!(
        is_locked(&loom),
        "nach Verlust der Items muss der Knoten wieder gesperrt sein"
    );

    // Von Haus aus offene Welten bleiben offen.
    let open_id = registry
        .definitions
        .values()
        .find(|d| !d.locked)
        .map(|d| d.id.clone())
        .expect("mindestens eine offene Welt");
    assert!(!loom.nodes.iter().find(|n| n.id == open_id).unwrap().locked);
}

// ---------------------------------------------------------------------------
// Dialoge: eingebettete Daten und Runner-Robustheit
// ---------------------------------------------------------------------------

#[test]
fn meridian_dialogues_parse_and_reference_existing_data() {
    // Bisher panikten fehlerhafte Dialogdaten erst beim Betreten von Meridian.
    let mut runner = DialogueRunner::new();
    runner.load_from_str(MERIDIAN_DIALOGUES);
    assert!(!runner.nodes.is_empty());

    let catalog = ItemCatalog::load_embedded();
    let flags = FlagRegistry::load_embedded();
    for node in runner.nodes.values() {
        if let Some(next) = &node.next {
            assert!(
                runner.nodes.contains_key(next),
                "Knoten '{}' verweist auf unbekannten next '{}'",
                node.id,
                next
            );
        }
        if let Some(item) = &node.gives_item {
            assert!(
                catalog.get(item).is_some(),
                "Knoten '{}' gibt unbekanntes Item '{}'",
                node.id,
                item
            );
        }
        if let Some(flag) = &node.sets_flag {
            assert!(
                flags.is_known(flag),
                "Knoten '{}' setzt unregistriertes Flag '{}'",
                node.id,
                flag
            );
        }
        for choice in &node.choices {
            if let Some(target) = &choice.next_node {
                let target_node = runner.nodes.get(target).unwrap_or_else(|| {
                    panic!(
                        "Choice '{}' in '{}' verweist auf unbekannten Knoten '{}'",
                        choice.text, node.id, target
                    )
                });
                // Preis an der Choice und Abbuchung am Zielknoten sind zwei
                // händisch gepflegte Zahlen – sie müssen zusammenpassen.
                if choice.cost > 0 {
                    assert_eq!(
                        target_node.gold_change,
                        -(choice.cost as i32),
                        "Choice '{}' kostet {}, Zielknoten '{}' bucht {}",
                        choice.text,
                        choice.cost,
                        target,
                        target_node.gold_change
                    );
                }
            }
            if let Some(flag) = &choice.sets_flag {
                assert!(
                    flags.is_known(flag),
                    "Choice '{}' setzt unregistriertes Flag '{}'",
                    choice.text,
                    flag
                );
            }
        }
    }

    // Vertrag zwischen Dialogdaten und MeridianWorld: Der Wächter-Dialog
    // bestätigt den Aufbruch über PORTAL_FLAG.
    let guard = runner
        .nodes
        .get("loom_guard")
        .expect("loom_guard-Dialog existiert");
    assert!(
        guard
            .choices
            .iter()
            .any(|c| c.sets_flag.as_deref() == Some(PORTAL_FLAG)),
        "loom_guard braucht eine Choice, die {} setzt",
        PORTAL_FLAG
    );
    assert!(flags.is_known(PORTAL_FLAG));
}

#[test]
fn dialogue_jump_to_unknown_node_ends_dialogue() {
    // Bug: advance/choose setzten die Ziel-ID ungeprüft. Bei einem Tippfehler
    // war der Dialog "aktiv" ohne Knoten – Input lief ins Leere, kein ESC.
    let mut runner = DialogueRunner::new();
    runner.load_from_str(
        r#"(dialogues: [
            (id: "a", speaker: "X", text: "linear", next: Some("fehlt")),
            (id: "b", speaker: "X", text: "choice", choices: [
                (text: "weiter", next_node: Some("fehlt_auch")),
            ]),
        ])"#,
    );

    runner.start("a");
    assert!(runner.is_active());
    runner.advance();
    assert!(
        !runner.is_active(),
        "advance auf unbekannten Knoten muss den Dialog beenden"
    );

    runner.start("b");
    runner.choose(0);
    assert!(
        !runner.is_active(),
        "choose auf unbekannten Knoten muss den Dialog beenden"
    );
}

// ---------------------------------------------------------------------------
// Sterne pro Welt: Bestwert, nie farmbar, im Loom sichtbar
// ---------------------------------------------------------------------------

#[test]
fn world_stars_keep_best_rating_without_farming() {
    let mut player = PlayerData::default();

    assert!(
        player.record_world_completion("kippfels", 2),
        "Erstabschluss"
    );
    assert_eq!(player.total_stars, 2);
    assert!(player.has_flag("kippfels_complete"));

    // Schlechtere Wiederholung: nichts ändert sich, kein Erstabschluss.
    assert!(!player.record_world_completion("kippfels", 1));
    assert_eq!(player.total_stars, 2);
    assert_eq!(player.world_stars.get("kippfels"), Some(&2));

    // Bessere Wiederholung: nur die Differenz kommt dazu.
    assert!(!player.record_world_completion("kippfels", 3));
    assert_eq!(player.total_stars, 3);
    assert_eq!(player.world_stars.get("kippfels"), Some(&3));

    // Gleiche Wertung noch zehnmal: kein Farming.
    for _ in 0..10 {
        player.record_world_completion("kippfels", 3);
    }
    assert_eq!(player.total_stars, 3);

    // Loom zeigt den Bestwert am Knoten.
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let node = loom.nodes.iter().find(|n| n.id == "kippfels").unwrap();
    assert_eq!(node.star_rating, Some(3));
    assert!(node.completed);
}

#[test]
fn v2_save_without_world_stars_still_loads() {
    let mut player = PlayerData::default();
    player.record_world_completion("kippfels", 3);
    let save = GamePersistence::build_save(
        &player,
        &BessiState::default(),
        &GameRewind::default(),
        &PerformanceTracker::default(),
        &GameAchievements::load_embedded(),
    );
    let mut value = serde_json::to_value(&save).expect("Save serialisierbar");
    value["version"] = serde_json::json!(2);
    value["player"]
        .as_object_mut()
        .expect("player ist ein Objekt")
        .remove("world_stars");

    let restored: ThreadwalkerSave =
        serde_json::from_value(value).expect("v2-Save ohne world_stars muss ladbar bleiben");
    assert!(GamePersistence::validate_version(&restored).is_ok());
    assert_eq!(restored.player.total_stars, 3, "Summe bleibt erhalten");
    assert!(restored.player.world_stars.is_empty());
    // Migrierte Welt: Die erste Wiederholung liefert nur den Bestwert nach,
    // die Summe darf die alten Sterne nicht doppelt zählen.
    let mut p = restored.player;
    assert!(!p.record_world_completion("kippfels", 3));
    assert_eq!(p.total_stars, 3);
    assert_eq!(p.world_stars.get("kippfels"), Some(&3));
    // Danach gilt die normale Bestwert-Regel.
    p.record_world_completion("kippfels", 1);
    assert_eq!(p.total_stars, 3);
}

// ---------------------------------------------------------------------------
// Bessi Nova: erreichbar über alle Nicht-Hub-Welten
// ---------------------------------------------------------------------------

#[test]
fn bessi_nova_reachable_after_all_non_hub_worlds() {
    let registry = WorldRegistry::load_embedded();
    let finale = registry.non_hub_ids();
    assert!(!finale.contains(&"meridian".to_string()), "Hub zählt nicht");
    assert_eq!(finale.len(), registry.ordered_ids().len() - 1);

    let mut player = PlayerData::default();
    let mut bessi = BessiState::default();
    for w in &finale[..finale.len() - 1] {
        player.worlds_completed.insert(w.clone());
    }
    update_bessi_form(&mut bessi, &mut player, &finale);
    assert_ne!(bessi.form, BessiForm::Nova, "eine Welt fehlt noch");

    player
        .worlds_completed
        .insert(finale.last().unwrap().clone());
    update_bessi_form(&mut bessi, &mut player, &finale);
    assert_eq!(bessi.form, BessiForm::Nova);
}

// ---------------------------------------------------------------------------
// Rewind-Logik
// ---------------------------------------------------------------------------

fn snapshot(tick: u64) -> GameSnapshot {
    GameSnapshot {
        player: PlayerData::default(),
        bessi: BessiState::default(),
        world_state: vec![tick as u8],
        tick,
    }
}

#[test]
fn rewind_skips_present_frame_and_respects_ring_limit() {
    let mut rewind = GameRewind::default();
    rewind.max_snapshots = 3;
    for t in 0..5 {
        rewind.push_snapshot(snapshot(t));
    }
    // Ring-Limit: nur die letzten 3 (Ticks 2,3,4).
    assert_eq!(rewind.buffer_len(), 3);

    rewind.start_rewind();
    // Present-Frame (Tick 4) wird verworfen → erster Schritt liefert Tick 3.
    let first = rewind.rewind_step().expect("Snapshot vorhanden");
    assert_eq!(first.tick, 3);
    let second = rewind.rewind_step().expect("Snapshot vorhanden");
    assert_eq!(second.tick, 2);
    // Puffer leer → Rewind endet automatisch und zählt als eine Nutzung.
    assert!(rewind.rewind_step().is_none());
    assert!(!rewind.is_rewinding());
    assert_eq!(rewind.total_rewinds, 1);
    assert!(rewind.destabilization > 0.0);
}

#[test]
fn rewind_reconstructs_exact_states_across_keyframes_and_ring_wrap() {
    // Sichert die Delta-Rekonstruktion des Engine-Buffers ab: jeder Schritt
    // zurück muss exakt den damals aufgezeichneten Zustand liefern – über
    // Keyframe-Grenzen (alle 30) und nach Überlauf des Rings hinweg.
    let mut rewind = GameRewind::default();
    rewind.max_snapshots = 50;
    let state = |t: u64| {
        let mut player = PlayerData {
            gold: t as u32 * 3,
            hp: 100 - (t % 50) as u32,
            playtime: t as f64 * 0.25,
            ..PlayerData::default()
        };
        if t.is_multiple_of(7) {
            player.set_flag("bessi_found");
        }
        player.inventory.add("health_potion", (t % 4) as u32);
        GameSnapshot {
            player,
            bessi: BessiState::default(),
            world_state: (0..(t % 13) as u8).collect(),
            tick: t,
        }
    };
    for t in 0..120 {
        rewind.push_snapshot(state(t));
    }
    assert_eq!(rewind.buffer_len(), 50, "Ring hält die letzten 50");

    rewind.start_rewind();
    let mut expected = 118;
    while let Some(snap) = rewind.rewind_step() {
        assert_eq!(
            snap,
            state(expected),
            "Tick {expected} falsch rekonstruiert"
        );
        expected -= 1;
    }
    assert_eq!(expected, 69, "49 Schritte zurück bis zum ältesten Frame");
    assert_eq!(rewind.total_rewinds, 1);

    // Nach dem Rewind aufzeichnen forkt die Zeitlinie: die alte Zukunft ist weg.
    rewind.push_snapshot(state(500));
    assert_eq!(rewind.buffer_len(), 2);
    rewind.start_rewind();
    assert_eq!(rewind.rewind_step(), Some(state(70)));
}

#[test]
fn rewind_with_single_snapshot_does_not_start_or_cost() {
    let mut rewind = GameRewind::default();
    rewind.push_snapshot(snapshot(1));
    // Nur der Present-Frame im Puffer → es gibt nichts zurückzuspulen.
    rewind.start_rewind();
    assert!(!rewind.is_rewinding());
    assert!(rewind.rewind_step().is_none());
    rewind.stop_rewind();
    assert_eq!(rewind.total_rewinds, 0, "kein Rewind → keine Kosten");
    assert_eq!(rewind.destabilization, 0.0);
    // Der Present-Frame bleibt erhalten.
    assert_eq!(rewind.buffer_len(), 1);
}

#[test]
fn rewind_clear_buffer_resets_state() {
    let mut rewind = GameRewind::default();
    rewind.push_snapshot(snapshot(1));
    rewind.push_snapshot(snapshot(2));
    rewind.start_rewind();
    rewind.clear_buffer();
    assert_eq!(rewind.buffer_len(), 0);
    assert!(!rewind.is_rewinding());
}

#[test]
fn snapshots_are_not_recorded_while_rewinding() {
    let mut rewind = GameRewind::default();
    rewind.push_snapshot(snapshot(1));
    rewind.push_snapshot(snapshot(2));
    rewind.start_rewind();
    rewind.push_snapshot(snapshot(3));
    // Während des Rewinds darf nichts aufgezeichnet werden.
    assert_eq!(rewind.buffer_len(), 1);
}

// ---------------------------------------------------------------------------
// Splines: keine NaN bei Randfällen
// ---------------------------------------------------------------------------

#[test]
fn spline_edge_cases_produce_finite_values() {
    let thread = LoomThread::new(
        (0.0, 0.0),
        (100.0, 50.0),
        amigo_engine::prelude::Color::WHITE,
    );
    // segments == 0 war eine Division durch 0.
    for (x, y) in thread.sample_points(0) {
        assert!(x.is_finite() && y.is_finite());
    }

    // duration == 0 war eine Division durch 0.
    let path = CameraPath::new(vec![(0.0, 0.0), (10.0, 0.0), (20.0, 5.0), (30.0, 5.0)], 0.0);
    let (x, y) = path.position();
    assert!(x.is_finite() && y.is_finite());
}

// ---------------------------------------------------------------------------
// Inventar
// ---------------------------------------------------------------------------

#[test]
fn inventory_add_remove_semantics() {
    let mut player = PlayerData::default();
    assert!(!player.inventory.has("health_potion"));
    player.inventory.add("health_potion", 2);
    assert_eq!(player.inventory.count("health_potion"), 2);
    assert!(player.inventory.remove("health_potion", 1));
    assert_eq!(player.inventory.count("health_potion"), 1);
    // Mehr entfernen als vorhanden schlägt fehl und ändert nichts.
    assert!(!player.inventory.remove("health_potion", 5));
    assert_eq!(player.inventory.count("health_potion"), 1);
}

// ---------------------------------------------------------------------------
// Arm-Progression & Akte
// ---------------------------------------------------------------------------

#[test]
fn arm_progression_follows_world_count() {
    let prog = ArmProgression::load_embedded();
    assert_eq!(prog.stage_for_completed(0), ArmState::Elbow);
    assert_eq!(prog.stage_for_completed(2), ArmState::Elbow);
    assert_eq!(prog.stage_for_completed(3), ArmState::Shoulder);
    assert_eq!(prog.stage_for_completed(5), ArmState::Shoulder);
    assert_eq!(prog.stage_for_completed(6), ArmState::Chest);
    assert_eq!(prog.stage_for_completed(9), ArmState::Half);
    assert_eq!(prog.stage_for_completed(12), ArmState::Full);
    // Resolved ist nur über das Ende erreichbar, nie über den Zähler.
    assert_eq!(prog.stage_for_completed(99), ArmState::Full);
}

#[test]
fn arm_abilities_and_acts_progress() {
    assert!(!ArmState::Elbow.has_thread_grip());
    assert!(ArmState::Shoulder.has_thread_grip());
    assert!(!ArmState::Shoulder.has_thread_cut());
    assert!(ArmState::Chest.has_thread_cut());

    assert_eq!(Act::for_arm(ArmState::Elbow), Act::One);
    assert_eq!(Act::for_arm(ArmState::Shoulder), Act::One);
    assert_eq!(Act::for_arm(ArmState::Chest), Act::Two);
    assert_eq!(Act::for_arm(ArmState::Half), Act::Three);
}

// ---------------------------------------------------------------------------
// Journal
// ---------------------------------------------------------------------------

#[test]
fn journal_unlocks_via_flags() {
    let mut journal = Journal::with_default_entries();
    assert!(journal.entries.iter().all(|e| !e.discovered));

    let mut flags = HashSet::new();
    flags.insert("bessi_found".to_string());
    journal.sync_with_flags(&flags);

    let bessi_entry = journal
        .entries
        .iter()
        .find(|e| e.id == "journal_bessi")
        .expect("journal_bessi existiert");
    assert!(bessi_entry.discovered);
    assert_eq!(
        journal.entries.iter().filter(|e| e.discovered).count(),
        1,
        "nur der Bessi-Eintrag darf freigeschaltet sein"
    );
}

/// Spec orins-tagebuch AC-01, AC-03: Der Erstabschluss der sieben Welten legt
/// je einen Eintrag aus Orins Tagebuch frei, in der Reihenfolge des Drehbuchs.
#[test]
fn orin_journal_entries_follow_world_completion() {
    let worlds = [
        "kippfels",
        "kabinett",
        "amboss",
        "frequenz",
        "knochenhain",
        "parlament",
        "glaszeit",
    ];
    let mut player = PlayerData::default();
    assert!(player.record_world_completion("meridian", 3));
    assert!(!player
        .story_flags
        .iter()
        .any(|f| f.starts_with("orin_journal")));
    for (i, world) in worlds.iter().enumerate() {
        assert!(player.record_world_completion(world, 2));
        let flag = format!("orin_journal_{}", i + 1);
        assert!(player.has_flag(&flag), "{world} → {flag}");
        player.journal.sync_with_flags(&player.story_flags);
        let entry = player
            .journal
            .entries
            .iter()
            .find(|e| e.id == format!("journal_orin_{}", i + 1))
            .expect("Eintrag existiert");
        assert!(entry.discovered, "{}", entry.id);
        assert_eq!(entry.title, format!("Orins Tagebuch #{}", i + 1));
    }
    let orin = player
        .journal
        .entries
        .iter()
        .filter(|e| e.id.starts_with("journal_orin") && e.discovered)
        .count();
    assert_eq!(orin, 7);
}

/// Spec orins-tagebuch AC-02: Ein alter Spielstand mit abgeschlossenen Welten
/// bekommt die Flags beim nächsten Tick.
#[test]
fn orin_journal_flags_reach_old_saves() {
    use amigo_engine::prelude::{Game, GameContext};
    use threadwalker::states::Threadwalker;

    let mut ctx = GameContext::new(threadwalker::SCREEN_W, threadwalker::SCREEN_H, "assets");
    let mut game = Threadwalker::new();
    game.init(&mut ctx);
    game.player.worlds_completed.insert("amboss".into());
    game.player.worlds_completed.insert("glaszeit".into());
    game.update(&mut ctx);
    assert!(game.player.has_flag("orin_journal_3"));
    assert!(game.player.has_flag("orin_journal_7"));
    assert!(!game.player.has_flag("orin_journal_1"));
    assert!(game
        .player
        .journal
        .entries
        .iter()
        .any(|e| e.id == "journal_orin_7" && e.discovered));
}

#[test]
fn journal_saves_only_ids_and_reads_legacy_saves() {
    // Neue Form: nur entdeckte IDs, keine Texte im Save.
    let mut journal = Journal::with_default_entries();
    journal.discover("journal_bessi");
    let json = serde_json::to_value(&journal).expect("Journal serialisierbar");
    assert_eq!(json, serde_json::json!({ "discovered": ["journal_bessi"] }));
    let back: Journal = serde_json::from_value(json).expect("Journal lesbar");
    assert_eq!(back, journal);

    // Alte Form (Save-Version ≤ 3): komplette Einträge mit veraltetem Text
    // und einem Eintrag, den es im Code nicht mehr gibt.
    let legacy = serde_json::json!({
        "entries": [
            {
                "id": "journal_bessi",
                "title": "Alter Titel",
                "text": "Alter Text",
                "category": "Character",
                "discovered": true,
                "unlocked_by": "bessi_found"
            },
            {
                "id": "journal_entfernt",
                "title": "Weg",
                "text": "Gibt es nicht mehr",
                "category": "Lore",
                "discovered": true
            }
        ]
    });
    let migrated: Journal = serde_json::from_value(legacy).expect("Alt-Save lesbar");
    let fresh = Journal::with_default_entries();
    assert_eq!(
        migrated.entries.len(),
        fresh.entries.len(),
        "Einträge kommen aus dem Code, auch neue"
    );
    let bessi = migrated
        .entries
        .iter()
        .find(|e| e.id == "journal_bessi")
        .unwrap();
    assert!(bessi.discovered, "Entdeckt-Status bleibt erhalten");
    assert_ne!(bessi.text, "Alter Text", "Text kommt aus dem Code");
    assert!(!migrated.entries.iter().any(|e| e.id == "journal_entfernt"));
}

#[test]
fn journal_flags_reference_registered_flags() {
    let flags = FlagRegistry::load_embedded();
    for entry in Journal::with_default_entries().entries {
        if let Some(flag) = entry.unlocked_by {
            assert!(
                flags.is_known(&flag),
                "Journal-Eintrag '{}' referenziert unregistriertes Flag '{}'",
                entry.id,
                flag
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Dialog: Flag-Gating + Kosten
// ---------------------------------------------------------------------------

const TEST_DIALOGUE: &str = r#"(
    dialogues: [
        (
            id: "start",
            speaker: "Test",
            text: "Hallo.",
            choices: [
                (text: "Kaufen", next_node: Some("buy"), cost: 10),
                (text: "Geheim", next_node: None, required_flag: Some("secret")),
                (text: "Tschüss", next_node: None),
            ],
        ),
        (
            id: "buy",
            speaker: "Test",
            text: "Gekauft!",
            choices: [],
            gives_item: Some("health_potion"),
            gold_change: -10,
        ),
    ],
)"#;

#[test]
fn dialogue_choices_respect_flags_and_costs() {
    let mut runner = DialogueRunner::new();
    runner.load_from_str(TEST_DIALOGUE);
    runner.start("start");

    let no_flags = HashSet::new();
    let visible = runner.visible_choices(&no_flags);
    assert_eq!(
        visible.len(),
        2,
        "Flag-gegatete Choice muss ausgeblendet sein"
    );
    assert_eq!(visible[0].1.cost, 10);
    assert_eq!(visible[1].1.cost, 0, "cost hat serde-Default 0");

    let mut with_flag = HashSet::new();
    with_flag.insert("secret".to_string());
    assert_eq!(runner.visible_choices(&with_flag).len(), 3);

    // Kauf-Choice führt zum Knoten mit Item + Gold-Abzug.
    runner.choose(0);
    let (_, items, gold) = runner.drain_effects();
    assert_eq!(items, vec!["health_potion".to_string()]);
    assert_eq!(gold, -10);
}

// ---------------------------------------------------------------------------
// Achievements: drain_recent liefert jede ID genau einmal
// ---------------------------------------------------------------------------

#[test]
fn achievements_drain_recent_only_once() {
    let mut achievements = GameAchievements::load_embedded();
    achievements.tracker.set_flag("bessi_found");

    let first = achievements.drain_recent();
    assert!(
        first.contains(&"bessi_found".to_string()),
        "Achievement muss beim Setzen des Flags freigeschaltet werden"
    );
    assert!(
        achievements.drain_recent().is_empty(),
        "zweiter Drain muss leer sein (Toast-Spam-Bug)"
    );
    assert!(achievements.tracker.is_unlocked("bessi_found"));
}

// ---------------------------------------------------------------------------
// Anti-Farming-Invarianten (Logik-Spiegel des Complete-Arms in states.rs)
// ---------------------------------------------------------------------------

#[test]
fn first_completion_gate_via_hashset_insert() {
    let mut player = PlayerData::default();
    let mut total_stars = 0u32;
    for _ in 0..3 {
        if player.worlds_completed.insert("kippfels".to_string()) {
            total_stars += 3;
        }
    }
    assert_eq!(
        total_stars, 3,
        "Sterne dürfen nur beim Erstabschluss vergeben werden"
    );

    // Item-Guard: has() verhindert Duplikate.
    for _ in 0..3 {
        if !player.inventory.has("gravitit_crystal") {
            player.inventory.add("gravitit_crystal", 1);
        }
    }
    assert_eq!(player.inventory.count("gravitit_crystal"), 1);
}

/// Spec meer AC-13: Der Erstabschluss des Meeres (Tiefenkoralle im Inventar,
/// Abschluss verbucht) setzt `meer_complete` und entsperrt den Amboss.
#[test]
fn meer_completion_sets_flag_and_unlocks_amboss() {
    let mut player = PlayerData::default();
    player.inventory.add("shadow_key", 1);
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let amboss = |l: &LoomState| l.nodes.iter().find(|n| n.id == "amboss").unwrap().locked;
    assert!(amboss(&loom), "Amboss ohne Tiefenkoralle gesperrt");

    // Was die Meer-Welt beim Erstabschluss gibt und der Spielzustand verbucht.
    player.inventory.add("deep_coral", 1);
    assert!(player.record_world_completion("meer", 3));
    assert!(player.has_flag("meer_complete"));
    loom.sync_with_player(&player);
    assert!(!amboss(&loom), "Tiefenkoralle entsperrt den Amboss");
}

/// Spec amboss AC-10: Der Erstabschluss des Ambosses (Eisenblüte im Inventar,
/// Abschluss verbucht) setzt `amboss_complete` und entsperrt die Sporenwolke.
#[test]
fn amboss_completion_sets_flag_and_unlocks_sporenwolke() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let sporen = |l: &LoomState| {
        l.nodes
            .iter()
            .find(|n| n.id == "sporenwolke")
            .unwrap()
            .locked
    };
    assert!(sporen(&loom), "Sporenwolke ohne Eisenblüte gesperrt");

    player.inventory.add("iron_bloom", 1);
    assert!(player.record_world_completion("amboss", 2));
    assert!(player.has_flag("amboss_complete"));
    loom.sync_with_player(&player);
    assert!(!sporen(&loom), "Eisenblüte entsperrt die Sporenwolke");
}

/// Spec sporenwolke AC-14: Der Erstabschluss der Sporenwolke (Sporenecho im
/// Inventar, Abschluss verbucht) setzt `sporenwolke_complete` und entsperrt
/// die Frequenz.
#[test]
fn sporenwolke_completion_sets_flag_and_unlocks_frequenz() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let frequenz = |l: &LoomState| l.nodes.iter().find(|n| n.id == "frequenz").unwrap().locked;
    assert!(frequenz(&loom), "Frequenz ohne Sporenecho gesperrt");

    player.inventory.add("spore_echo", 1);
    assert!(player.record_world_completion("sporenwolke", 3));
    assert!(player.has_flag("sporenwolke_complete"));
    loom.sync_with_player(&player);
    assert!(!frequenz(&loom), "Sporenecho entsperrt die Frequenz");
}

/// Spec frequenz AC-12: Der Erstabschluss der Frequenz (Rhythmus-Splitter im
/// Inventar, Abschluss verbucht) setzt `frequenz_complete` und entsperrt den
/// Knochenhain.
#[test]
fn frequenz_completion_sets_flag_and_unlocks_knochenhain() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let hain = |l: &LoomState| {
        l.nodes
            .iter()
            .find(|n| n.id == "knochenhain")
            .unwrap()
            .locked
    };
    assert!(hain(&loom), "Knochenhain ohne Rhythmus-Splitter gesperrt");

    player.inventory.add("rhythm_shard", 1);
    assert!(player.record_world_completion("frequenz", 3));
    assert!(player.has_flag("frequenz_complete"));
    loom.sync_with_player(&player);
    assert!(!hain(&loom), "Rhythmus-Splitter entsperrt den Knochenhain");
}

/// Spec knochenhain AC-13: Der Erstabschluss des Knochenhains (Knochenmark im
/// Inventar, Abschluss verbucht) setzt `knochenhain_complete` und entsperrt
/// das Parlament.
#[test]
fn knochenhain_completion_sets_flag_and_unlocks_parlament() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let parlament = |l: &LoomState| l.nodes.iter().find(|n| n.id == "parlament").unwrap().locked;
    assert!(parlament(&loom), "Parlament ohne Knochenmark gesperrt");

    player.inventory.add("bone_marrow", 1);
    assert!(player.record_world_completion("knochenhain", 3));
    assert!(player.has_flag("knochenhain_complete"));
    loom.sync_with_player(&player);
    assert!(!parlament(&loom), "Knochenmark entsperrt das Parlament");
}

/// Spec knochenhain AC-17: Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn knochenhain_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::knochenhain::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// Spec parlament AC-10: Der Erstabschluss des Parlaments (Stimmsiegel im
/// Inventar, Abschluss verbucht) setzt `parlament_complete` und entsperrt die
/// Glaszeit.
#[test]
fn parlament_completion_sets_flag_and_unlocks_glaszeit() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let glas = |l: &LoomState| l.nodes.iter().find(|n| n.id == "glaszeit").unwrap().locked;
    assert!(glas(&loom), "Glaszeit ohne Stimmsiegel gesperrt");
    player.inventory.add("voting_seal", 1);
    assert!(player.record_world_completion("parlament", 3));
    assert!(player.has_flag("parlament_complete"));
    loom.sync_with_player(&player);
    assert!(!glas(&loom), "Stimmsiegel entsperrt die Glaszeit");
}

/// Spec parlament AC-14: Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn parlament_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::parlament::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// Spec glaszeit AC-08: Der Erstabschluss der Glaszeit setzt
/// `glaszeit_complete` und entsperrt mit der Glaserinnerung den Inversen
/// Meridian.
#[test]
fn glaszeit_completion_sets_flag_and_unlocks_inverse_meridian() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let inv = |l: &LoomState| {
        l.nodes
            .iter()
            .find(|n| n.id == "inverse_meridian")
            .unwrap()
            .locked
    };
    assert!(inv(&loom), "Inverser Meridian ohne Glaserinnerung gesperrt");
    player.inventory.add("glass_memory", 1);
    assert!(player.record_world_completion("glaszeit", 3));
    assert!(player.has_flag("glaszeit_complete"));
    loom.sync_with_player(&player);
    assert!(
        !inv(&loom),
        "Glaserinnerung entsperrt den Inversen Meridian"
    );
}

/// Spec glaszeit AC-12: Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn glaszeit_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::glaszeit::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// Spec inverser-meridian AC-09: Der Erstabschluss setzt
/// `inverse_meridian_complete` und entsperrt mit dem Inversen Faden das Archiv.
#[test]
fn inverse_meridian_completion_sets_flag_and_unlocks_archiv() {
    let mut player = PlayerData::default();
    let mut loom = LoomState::from_registry();
    loom.sync_with_player(&player);
    let archiv = |l: &LoomState| l.nodes.iter().find(|n| n.id == "archiv").unwrap().locked;
    assert!(archiv(&loom), "Archiv ohne Inversen Faden gesperrt");
    player.inventory.add("inverse_thread", 1);
    assert!(player.record_world_completion("inverse_meridian", 3));
    assert!(player.has_flag("inverse_meridian_complete"));
    loom.sync_with_player(&player);
    assert!(!archiv(&loom), "Inverser Faden entsperrt das Archiv");
}

/// Spec inverser-meridian AC-14: Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn inverse_meridian_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::inverse_meridian::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// Spec archiv AC-13: Der Erstabschluss setzt `archiv_complete`; die Splitter-
/// und Ende-Flags sind registriert.
#[test]
fn archiv_completion_sets_flag_and_its_flags_are_registered() {
    let mut player = PlayerData::default();
    assert!(player.record_world_completion("archiv", 3));
    assert!(player.has_flag("archiv_complete"));
    let flags = include_str!("../../assets/data/story_flags.ron");
    for flag in [
        "archiv_splitter_sprung",
        "archiv_splitter_flucht",
        "archiv_splitter_wacht",
        "secret_ending_available",
        "ending_a_chosen",
        "ending_b_chosen",
        "all_worlds_complete",
        "vela_first_seen",
    ] {
        assert!(flags.contains(&format!("\"{flag}\"")), "{flag} fehlt");
    }
}

/// Spec archiv AC-09: Die Gegenstände des geheimen Endes sind genau die der
/// Welten 2–12 aus `worlds.ron`.
#[test]
fn archiv_secret_items_are_the_world_chain() {
    let worlds = include_str!("../../assets/data/worlds.ron");
    for item in threadwalker::worlds::archiv::CHAIN_ITEMS {
        assert!(
            worlds.contains(&format!("required_items: [\"{item}\"]")),
            "{item} ist kein Schlüssel der Item-Kette"
        );
    }
}

/// Spec archiv AC-18: Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn archiv_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::archiv::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

// ---------------------------------------------------------------------------
// Spec aufloesung-640x360
// ---------------------------------------------------------------------------

/// AC-01: gemeinsame Konstanten, der Programmstart nennt keine eigenen Zahlen.
#[test]
fn resolution_comes_from_shared_constants() {
    use threadwalker::{DESIGN_H, DESIGN_W, SCREEN_H, SCREEN_W};
    assert_eq!((SCREEN_W, SCREEN_H), (640.0, 360.0));
    assert_eq!((DESIGN_W, DESIGN_H), (480.0, 270.0));
    let main = include_str!("../src/main.rs");
    assert!(main.contains("SCREEN_W") && main.contains("SCREEN_H"));
    for number in ["480", "270", "640", "360", "960", "540", "1280", "720"] {
        assert!(!main.contains(number), "main.rs nennt {number} direkt");
    }
}

/// AC-06: keine Fläche mehr mit den festen Maßen des alten Bildes.
#[test]
fn no_fullscreen_rect_with_the_old_fixed_size() {
    fn scan(dir: &std::path::Path, hits: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("src lesbar") {
            let path = entry.expect("Eintrag lesbar").path();
            if path.is_dir() {
                scan(&path, hits);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let src = std::fs::read_to_string(&path).expect("Quelle lesbar");
                let flat: String = src.split_whitespace().collect();
                if flat.contains("0.0,0.0,480.0,270.0") {
                    hits.push(path.display().to_string());
                }
            }
        }
    }
    let mut hits = Vec::new();
    scan(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut hits,
    );
    assert!(hits.is_empty(), "alte Bildmaße in: {hits:?}");
}

// ---------------------------------------------------------------------------
// Schrift
// ---------------------------------------------------------------------------

/// Regression: Die eingebaute Engine-Schrift kennt nur ASCII, im Fenster
/// fehlten alle Umlaute („Die F den aller Welten“). Nach `init` muss die
/// Standardschrift für jedes Zeichen der Spieltexte und Spieldaten eine
/// sichtbare Glyphe haben.
#[test]
fn default_font_has_a_glyph_for_every_character_in_texts_and_data() {
    use amigo_engine::prelude::{Game, GameContext};
    use threadwalker::states::Threadwalker;

    let mut ctx = GameContext::new(threadwalker::SCREEN_W, threadwalker::SCREEN_H, "assets");
    let mut game = Threadwalker::new();
    game.init(&mut ctx);
    let font = ctx.fonts.default_font().expect("Standardschrift geladen");

    let sources = [
        include_str!("../../assets/locale/de.ron"),
        include_str!("../../assets/locale/en.ron"),
        include_str!("../../assets/data/worlds.ron"),
        include_str!("../../assets/data/items.ron"),
        include_str!("../../assets/data/achievements.ron"),
        include_str!("../../assets/data/arm_progression.ron"),
        include_str!("../../assets/data/story_flags.ron"),
    ];
    // Die Journal-Texte stehen im Code (orins-tagebuch AC-03).
    let journal: String = threadwalker::player::journal::Journal::with_default_entries()
        .entries
        .iter()
        .map(|e| format!("{}{}", e.title, e.text))
        .collect();
    let mut missing: Vec<char> = sources
        .iter()
        .copied()
        .chain([journal.as_str()])
        .flat_map(|s| s.chars())
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .filter(|c| font.glyph(*c).is_none_or(|g| g.width <= 0.0))
        .collect();
    missing.sort_unstable();
    missing.dedup();
    assert!(missing.is_empty(), "Zeichen ohne Glyphe: {missing:?}");
    // Die Zeichen, die im Fenster gefehlt haben.
    for c in "äöüÄÖÜß–—".chars() {
        assert!(font.glyph(c).is_some_and(|g| g.width > 0.0), "{c}");
    }
}

/// Spec meer AC-24: Für jeden Sprite-Namen des Meeres liegt eine
/// `.aseprite`-Datei vor, und Amigos Datei hat die Tags `stand` und `lauf`.
#[test]
fn meer_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    let mut names: Vec<&str> = threadwalker::worlds::meer::SPRITES
        .iter()
        .map(|s| s.0)
        .collect();
    names.push("meer/koralle");
    for name in names {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
    for (file, tags) in [
        ("amigo.aseprite", vec!["stand", "lauf"]),
        ("meer/wache.aseprite", vec!["lauf"]),
    ] {
        let bytes = std::fs::read(dir.join(file)).expect("Sprite-Datei lesbar");
        for tag in tags {
            assert!(
                bytes.windows(tag.len()).any(|w| w == tag.as_bytes()),
                "Tag {tag} fehlt in {file}"
            );
        }
    }
}

/// Spec amboss AC-20: Für jeden Sprite-Namen des Ambosses liegt eine
/// `.aseprite`-Datei vor.
#[test]
fn amboss_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::amboss::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// AC-26 (Sporenwolke): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor;
/// die Symbionten tragen den Tag `huepf`.
#[test]
fn sporenwolke_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::sporenwolke::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
        if name.contains("symbiont") {
            let bytes = std::fs::read(&path).unwrap_or_default();
            assert!(
                bytes.windows(5).any(|w| w == b"huepf"),
                "{name}: Tag huepf fehlt"
            );
        }
    }
}

/// AC-22 (Frequenz): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn frequenz_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::frequenz::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// AC-07 (kabinett-sprites): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn kabinett_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::kabinett::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// AC-09 (kippfels-sprites): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn kippfels_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::kippfels::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// AC-06 (meridian-sprites): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn meridian_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::meridian::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// AC-08 (rostgarten-sprites): Für jeden Sprite-Namen liegt eine `.aseprite`-Datei vor.
#[test]
fn rostgarten_sprites_exist_as_aseprite_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/sprites");
    for (name, _, _) in threadwalker::worlds::rostgarten::SPRITES {
        let path = dir.join(format!("{name}.aseprite"));
        assert!(path.is_file(), "{} fehlt", path.display());
    }
}

/// Spec feste-ebenen AC-01: In den Level-Dateien sind genau die Wand-Ebenen
/// als fest gekennzeichnet.
#[test]
fn level_files_flag_exactly_their_wall_layers_as_solid() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/levels");
    for (name, want) in [
        ("kabinett", vec!["moebel"]),
        ("sporenwolke", vec!["pilze"]),
        ("meridian", vec!["mauer", "dach"]),
        ("kippfels", vec!["fels"]),
        ("meer", vec!["haeuser"]),
        ("rostgarten", vec![]),
    ] {
        let path = dir.join(format!("{name}.amigo"));
        let level = amigo_engine::amigo_core::level_loader::load_level_from_file(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let solid: Vec<&str> = level
            .layers
            .iter()
            .filter(|l| l.solid)
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(solid, want, "{name}");
        // Der Editor liest dieselbe Datei strenger als das Spiel.
        amigo_engine::amigo_core::level::load_level(&path)
            .unwrap_or_else(|e| panic!("{} im Editor: {e}", path.display()));
    }
}

/// Spec mark-salbe AC-01, AC-02: drei Salben beim ersten Abschluss des
/// Knochenhains, einmal, auch für alte Spielstände.
#[test]
fn marrow_salves_come_once_with_the_knochenhain() {
    use threadwalker::player::amigo::MARROW_SALVES;
    let mut p = PlayerData::default();
    p.record_world_completion("knochenhain", 2);
    assert_eq!(p.inventory.count("marrow_salve"), MARROW_SALVES);
    assert_eq!(MARROW_SALVES, 3);
    assert!(p.has_flag("marrow_salve_given"));
    p.inventory.remove("marrow_salve", 2);
    p.record_world_completion("knochenhain", 3);
    p.sync_marrow_salve();
    assert_eq!(p.inventory.count("marrow_salve"), 1, "kein zweites Mal");

    // Alter Spielstand: Welt abgeschlossen, Flag fehlt.
    let mut old = PlayerData::default();
    old.worlds_completed.insert("knochenhain".into());
    old.sync_marrow_salve();
    old.sync_marrow_salve();
    assert_eq!(old.inventory.count("marrow_salve"), 3);
    let catalog = ItemCatalog::load_embedded();
    let salve = catalog.get("marrow_salve").expect("im Katalog");
    assert_eq!(salve.source_world, "knochenhain");
    assert_eq!(catalog.name("marrow_salve"), "Mark-Salbe");
    let flags = threadwalker::story::flags::FlagRegistry::load_embedded();
    assert!(flags.is_known("marrow_salve_given"));
}

// --- Spec sprites-glaszeit-archiv -------------------------------------------

fn sprite_frames(name: &str) -> amigo_engine::amigo_assets::AsepriteData {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/sprites")
        .join(format!("{name}.aseprite"));
    amigo_engine::amigo_assets::load_aseprite(&path).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn luminance(p: &[u8]) -> f32 {
    (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0
}

/// Ein Bild als Breite, Höhe und RGBA-Bytes.
fn frame_raw(data: &amigo_engine::amigo_assets::AsepriteData, i: usize) -> (u32, u32, Vec<u8>) {
    let f = &data.frames[i];
    (f.width(), f.height(), f.as_raw().clone())
}

/// Farben einer Kachel und der größte Anteil einer Farbe.
fn colour_stats((w, h, raw): &(u32, u32, Vec<u8>)) -> (usize, f32) {
    let mut counts: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for p in raw.chunks(4) {
        *counts.entry(p).or_default() += 1;
    }
    let max = counts.values().copied().max().unwrap_or(0) as f32;
    (counts.len(), max / (*w * *h) as f32)
}

/// Anteil dunkler Pixel unter den deckenden Randpixeln (deckend, mit
/// durchsichtigem oder fehlendem Nachbarn) und die Zahl der Farben.
fn outline_stats((w, h, raw): &(u32, u32, Vec<u8>)) -> (f32, usize) {
    let (w, h) = (*w as i32, *h as i32);
    let px = |x: i32, y: i32| &raw[((y * w + x) * 4) as usize..((y * w + x) * 4 + 4) as usize];
    let opaque = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && px(x, y)[3] >= 200;
    let (mut edge, mut dark) = (0, 0);
    let mut colours = std::collections::HashSet::new();
    for y in 0..h {
        for x in 0..w {
            if !opaque(x, y) {
                continue;
            }
            colours.insert(px(x, y));
            if !(opaque(x - 1, y) && opaque(x + 1, y) && opaque(x, y - 1) && opaque(x, y + 1)) {
                edge += 1;
                if luminance(px(x, y)) < 0.3 {
                    dark += 1;
                }
            }
        }
    }
    (dark as f32 / edge.max(1) as f32, colours.len())
}

const NEW_SPRITES: [(&str, u32, u32, usize); 13] = [
    ("glaszeit/tiles", 32, 32, 11),
    ("glaszeit/samen", 32, 32, 1),
    ("glaszeit/kristall_kind", 32, 48, 1),
    ("glaszeit/kristall_klang", 32, 48, 1),
    ("archiv/tiles", 32, 32, 5),
    ("archiv/schatten", 32, 48, 1),
    ("archiv/schatten_gold", 32, 48, 1),
    ("archiv/kern", 48, 48, 1),
    ("archiv/splitter", 32, 32, 1),
    ("archiv/datenkugel", 16, 16, 1),
    ("archiv/knoten", 32, 32, 1),
    ("archiv/ausgang", 32, 32, 1),
    ("archiv/vela", 96, 96, 1),
];

/// sprites-glaszeit-archiv AC-01: Namen, Bildgröße und Bildzahl bleiben.
#[test]
fn renewed_sprites_keep_their_size_and_frame_count() {
    for (name, w, h, frames) in NEW_SPRITES {
        let data = sprite_frames(name);
        assert_eq!((data.width, data.height), (w, h), "{name}");
        assert_eq!(data.frames.len(), frames, "{name}");
    }
}

/// sprites-glaszeit-archiv AC-02: Bodenkacheln haben Struktur.
#[test]
fn floor_tiles_have_texture() {
    for (name, frames) in [
        ("glaszeit/tiles", &[0, 1, 2][..]),
        ("archiv/tiles", &[0, 2, 3, 4][..]),
    ] {
        let data = sprite_frames(name);
        for &i in frames {
            let (colours, share) = colour_stats(&frame_raw(&data, i));
            assert!(colours >= 8, "{name} Bild {i}: nur {colours} Farben");
            assert!(
                share <= 0.6,
                "{name} Bild {i}: eine Farbe deckt {:.0} %",
                share * 100.0
            );
        }
    }
}

/// sprites-glaszeit-archiv AC-03: Figuren und Objekte haben Umriss und Schattierung.
#[test]
fn figures_have_a_dark_outline_and_shading() {
    for name in [
        "archiv/schatten",
        "archiv/schatten_gold",
        "archiv/kern",
        "archiv/splitter",
        "archiv/datenkugel",
        "archiv/knoten",
        "archiv/ausgang",
        "archiv/vela",
        "glaszeit/samen",
        "glaszeit/kristall_kind",
        "glaszeit/kristall_klang",
    ] {
        let data = sprite_frames(name);
        let (dark, colours) = outline_stats(&frame_raw(&data, 0));
        assert!(
            dark >= 0.85,
            "{name}: nur {:.0} % dunkler Rand",
            dark * 100.0
        );
        assert!(colours >= 6, "{name}: nur {colours} Farben");
    }
}

/// sprites-glaszeit-archiv AC-04: Hindernisse der Glaszeit unterscheiden sich.
#[test]
fn glaszeit_obstacles_look_different() {
    let data = sprite_frames("glaszeit/tiles");
    for a in 3..=10 {
        for b in (a + 1)..=10 {
            let (fa, fb) = (frame_raw(&data, a).2, frame_raw(&data, b).2);
            let same = fa
                .chunks(4)
                .zip(fb.chunks(4))
                .filter(|(p, q)| p == q)
                .count();
            let share = same as f32 / (32.0 * 32.0);
            assert!(
                share <= 0.7,
                "Bilder {a} und {b} zu {:.0} % gleich",
                share * 100.0
            );
        }
    }
}

// --- Spec sprites-kippfels-frequenz -----------------------------------------

/// Mittlere Helligkeit der deckenden Pixel.
fn mean_luminance((_, _, raw): &(u32, u32, Vec<u8>)) -> f32 {
    let px: Vec<&[u8]> = raw.chunks(4).filter(|p| p[3] >= 200).collect();
    px.iter().map(|p| luminance(p)).sum::<f32>() / px.len().max(1) as f32
}

fn same_share(a: &(u32, u32, Vec<u8>), b: &(u32, u32, Vec<u8>)) -> f32 {
    let same =
        a.2.chunks(4)
            .zip(b.2.chunks(4))
            .filter(|(p, q)| p == q)
            .count();
    same as f32 / (a.0 * a.1) as f32
}

/// sprites-kippfels-frequenz AC-01: Namen, Bildgröße und Bildzahl bleiben.
#[test]
fn kippfels_and_frequenz_sprites_keep_their_size() {
    for (name, w, h, frames) in [
        ("kippfels/tiles", 32, 32, 4),
        ("kippfels/hintergrund", 640, 360, 1),
        ("kippfels/wegpunkt", 32, 32, 1),
        ("kippfels/kristall", 32, 32, 1),
        ("kippfels/anker", 16, 16, 1),
        ("kippfels/anker_nah", 16, 16, 1),
        ("frequenz/hintergrund", 640, 360, 1),
        ("frequenz/licht", 24, 24, 1),
        ("frequenz/dissonanz", 24, 24, 2),
        ("frequenz/static", 48, 40, 3),
        ("frequenz/schuss_stark", 8, 16, 1),
        ("frequenz/schuss_schwach", 4, 10, 1),
    ] {
        let data = sprite_frames(name);
        assert_eq!(
            (data.width, data.height, data.frames.len()),
            (w, h, frames),
            "{name}"
        );
    }
}

/// sprites-kippfels-frequenz AC-02: Felskacheln mit Struktur.
#[test]
fn kippfels_rock_tiles_have_texture() {
    let data = sprite_frames("kippfels/tiles");
    for i in 0..3 {
        let (colours, share) = colour_stats(&frame_raw(&data, i));
        assert!(
            colours >= 8 && share <= 0.6,
            "Bild {i}: {colours} Farben, {:.0} %",
            share * 100.0
        );
    }
}

/// sprites-kippfels-frequenz AC-03: Umriss und Schattierung.
#[test]
fn kippfels_and_frequenz_figures_have_outlines() {
    for (name, frames) in [
        ("kippfels/wegpunkt", 1),
        ("kippfels/kristall", 1),
        ("kippfels/anker", 1),
        ("kippfels/anker_nah", 1),
        ("frequenz/dissonanz", 2),
        ("frequenz/static", 3),
    ] {
        let data = sprite_frames(name);
        for i in 0..frames {
            let (dark, colours) = outline_stats(&frame_raw(&data, i));
            assert!(
                dark >= 0.85,
                "{name} Bild {i}: {:.0} % dunkler Rand",
                dark * 100.0
            );
            assert!(colours >= 6, "{name} Bild {i}: {colours} Farben");
        }
    }
}

/// sprites-kippfels-frequenz AC-04: Hintergründe mit Tiefe, dunkel.
#[test]
fn kippfels_and_frequenz_backgrounds_have_depth() {
    for name in ["kippfels/hintergrund", "frequenz/hintergrund"] {
        let f = frame_raw(&sprite_frames(name), 0);
        let (colours, share) = colour_stats(&f);
        assert!(colours >= 24, "{name}: {colours} Farben");
        assert!(
            share <= 0.35,
            "{name}: eine Farbe deckt {:.0} %",
            share * 100.0
        );
        assert!(mean_luminance(&f) < 0.3, "{name}: zu hell");
    }
}

/// sprites-kippfels-frequenz AC-05: Anker in Reichweite heller.
#[test]
fn the_near_anchor_is_brighter() {
    let far = mean_luminance(&frame_raw(&sprite_frames("kippfels/anker"), 0));
    let near = mean_luminance(&frame_raw(&sprite_frames("kippfels/anker_nah"), 0));
    assert!(near >= far + 0.1, "nah {near:.2}, fern {far:.2}");
}

/// sprites-kippfels-frequenz AC-06: Flackerbilder unterscheiden sich.
#[test]
fn static_and_dissonance_frames_differ() {
    let st = sprite_frames("frequenz/static");
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        let s = same_share(&frame_raw(&st, a), &frame_raw(&st, b));
        assert!(s <= 0.7, "Static {a}/{b}: {:.0} % gleich", s * 100.0);
    }
    let di = sprite_frames("frequenz/dissonanz");
    let s = same_share(&frame_raw(&di, 0), &frame_raw(&di, 1));
    assert!(s <= 0.7, "Dissonanz: {:.0} % gleich", s * 100.0);
}

/// Mittlere Farbe (RGB 0–1) der deckenden Pixel.
fn mean_colour((_, _, raw): &(u32, u32, Vec<u8>)) -> [f32; 3] {
    let px: Vec<&[u8]> = raw.chunks(4).filter(|p| p[3] >= 200).collect();
    let n = px.len().max(1) as f32;
    let mut c = [0.0; 3];
    for p in &px {
        for (k, v) in c.iter_mut().enumerate() {
            *v += p[k] as f32 / 255.0 / n;
        }
    }
    c
}

/// sprites-kacheln-rostgarten-kabinett-meridian AC-01: Namen, Bildgröße und Bildzahl bleiben.
#[test]
fn world_tile_sheets_keep_their_size() {
    for (name, frames) in [
        ("rostgarten/tiles", 6),
        ("kabinett/tiles", 7),
        ("meridian/tiles", 6),
    ] {
        let data = sprite_frames(name);
        assert_eq!(data.frames.len(), frames, "{name}: Bildzahl");
        for (i, f) in data.frames.iter().enumerate() {
            assert_eq!((f.width(), f.height()), (32, 32), "{name} Bild {i}");
        }
    }
}

/// sprites-kacheln-rostgarten-kabinett-meridian AC-02: Böden haben Struktur.
#[test]
fn world_floor_tiles_have_texture() {
    for (name, range) in [
        ("rostgarten/tiles", 0..6),
        ("kabinett/tiles", 0..4),
        ("meridian/tiles", 0..3),
    ] {
        let data = sprite_frames(name);
        for i in range {
            let (colours, share) = colour_stats(&frame_raw(&data, i));
            assert!(
                colours >= 8 && share <= 0.6,
                "{name} Bild {i}: {colours} Farben, {:.0} %",
                share * 100.0
            );
        }
    }
}

/// sprites-kacheln-rostgarten-kabinett-meridian AC-03: Der Pfad ist dunkler als der Boden.
#[test]
fn rostgarten_path_stands_out() {
    let data = sprite_frames("rostgarten/tiles");
    let mean = |r: std::ops::Range<usize>| {
        let n = r.len() as f32;
        r.map(|i| mean_luminance(&frame_raw(&data, i))).sum::<f32>() / n
    };
    let (ground, path) = (mean(0..4), mean(4..6));
    assert!(path <= ground - 0.05, "Pfad {path:.2}, Boden {ground:.2}");
}

/// sprites-kacheln-rostgarten-kabinett-meridian AC-04: Der offene Ausgang leuchtet.
#[test]
fn kabinett_open_exit_is_brighter() {
    let data = sprite_frames("kabinett/tiles");
    let closed = mean_luminance(&frame_raw(&data, 5));
    let open = mean_luminance(&frame_raw(&data, 6));
    assert!(open >= closed + 0.1, "offen {open:.2}, zu {closed:.2}");
}

/// sprites-kacheln-rostgarten-kabinett-meridian AC-05: Mauern und Dach sind kein Pflaster.
#[test]
fn meridian_walls_and_roof_differ_from_cobbles() {
    let data = sprite_frames("meridian/tiles");
    let cobble_l = (0..3)
        .map(|i| mean_luminance(&frame_raw(&data, i)))
        .sum::<f32>()
        / 3.0;
    let mut cobble_c = [0.0f32; 3];
    for i in 0..3 {
        let c = mean_colour(&frame_raw(&data, i));
        for k in 0..3 {
            cobble_c[k] += c[k] / 3.0;
        }
    }
    for i in [3, 4, 5] {
        let f = frame_raw(&data, i);
        let dl = (mean_luminance(&f) - cobble_l).abs();
        let c = mean_colour(&f);
        let dc = ((0..3).map(|k| (c[k] - cobble_c[k]).powi(2)).sum::<f32>()).sqrt();
        assert!(
            dl >= 0.1 || dc >= 0.1,
            "Bild {i}: Helligkeit {dl:.2}, Farbe {dc:.2} vom Pflaster"
        );
    }
}

/// Die Objekte von Rostgarten und Kabinett mit Größe, Bildzahl und Animation.
const WORLD_OBJECTS: [(&str, u32, u32, usize, Option<&str>); 5] = [
    ("rostgarten/creep", 24, 24, 2, Some("lauf")),
    ("rostgarten/kern", 32, 48, 1, None),
    ("rostgarten/turm", 32, 40, 1, None),
    ("rostgarten/turm_verbunden", 32, 40, 1, None),
    ("kabinett/erinnerung", 32, 32, 2, Some("zucken")),
];

/// sprites-objekte-rostgarten-kabinett AC-01: Größe, Bildzahl, Animation bleiben.
#[test]
fn world_objects_keep_size_and_animation() {
    for (name, w, h, frames, tag) in WORLD_OBJECTS {
        let data = sprite_frames(name);
        assert_eq!(data.frames.len(), frames, "{name}: Bildzahl");
        for f in &data.frames {
            assert_eq!((f.width(), f.height()), (w, h), "{name}");
        }
        if let Some(tag) = tag {
            assert!(
                data.animations
                    .iter()
                    .any(|a| a.name.ends_with(&format!("/{tag}"))),
                "{name}: Animation {tag} fehlt"
            );
        }
    }
}

/// sprites-objekte-rostgarten-kabinett AC-02: Umriss und Schattierung.
#[test]
fn world_objects_have_outlines_and_shading() {
    for (name, _, _, frames, _) in WORLD_OBJECTS {
        let data = sprite_frames(name);
        for i in 0..frames {
            let (dark, colours) = outline_stats(&frame_raw(&data, i));
            assert!(
                dark >= 0.85 && colours >= 12,
                "{name} Bild {i}: {:.0} % Umriss, {colours} Farben",
                dark * 100.0
            );
        }
    }
}

/// sprites-objekte-rostgarten-kabinett AC-03: Der verbundene Turm leuchtet.
#[test]
fn linked_tower_is_brighter() {
    let free = mean_luminance(&frame_raw(&sprite_frames("rostgarten/turm"), 0));
    let linked = mean_luminance(&frame_raw(&sprite_frames("rostgarten/turm_verbunden"), 0));
    assert!(
        linked >= free + 0.03,
        "verbunden {linked:.3}, frei {free:.3}"
    );
}

/// sprites-objekte-rostgarten-kabinett AC-04: Laufen und Zucken sind zu sehen.
#[test]
fn creep_and_memory_frames_differ() {
    for name in ["rostgarten/creep", "kabinett/erinnerung"] {
        let data = sprite_frames(name);
        let s = same_share(&frame_raw(&data, 0), &frame_raw(&data, 1));
        assert!(s <= 0.9, "{name}: {:.0} % gleich", s * 100.0);
    }
}

/// FNV-1a über die Bilder `range` einer Sprite-Datei.
fn frames_checksum(name: &str, range: std::ops::Range<usize>) -> u64 {
    let data = sprite_frames(name);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for i in range {
        for b in data.frames[i].as_raw() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// sprites-sporenwolke-meer AC-01: Größe und Bildzahl bleiben.
#[test]
fn sporenwolke_and_meer_sprites_keep_their_size() {
    for (name, w, h, frames) in [
        ("sporenwolke/tiles", 32, 32, 8),
        ("meer/tiles", 32, 32, 10),
        ("sporenwolke/pilz_0", 32, 48, 1),
        ("sporenwolke/pilz_1", 32, 48, 1),
        ("sporenwolke/pilz_2", 32, 48, 1),
    ] {
        let data = sprite_frames(name);
        assert_eq!(data.frames.len(), frames, "{name}: Bildzahl");
        for f in &data.frames {
            assert_eq!((f.width(), f.height()), (w, h), "{name}");
        }
    }
}

/// sprites-sporenwolke-meer AC-02: Moos und Wasser haben Struktur.
#[test]
fn moss_and_water_have_texture() {
    for name in ["sporenwolke/tiles", "meer/tiles"] {
        let data = sprite_frames(name);
        for i in 0..4 {
            let (colours, share) = colour_stats(&frame_raw(&data, i));
            assert!(
                colours >= 8 && share <= 0.6,
                "{name} Bild {i}: {colours} Farben, {:.0} %",
                share * 100.0
            );
        }
    }
}

/// sprites-sporenwolke-meer AC-03: Dunkel bleibt dunkel, Licht hellt auf.
#[test]
fn sporenwolke_dark_and_lit_tiles() {
    let data = sprite_frames("sporenwolke/tiles");
    let moss = (0..4)
        .map(|i| mean_luminance(&frame_raw(&data, i)))
        .sum::<f32>()
        / 4.0;
    let dark = mean_luminance(&frame_raw(&data, 5));
    let lit = mean_luminance(&frame_raw(&data, 6));
    assert!(dark < 0.05, "dunkel {dark:.3}");
    assert!(lit >= moss + 0.05, "beleuchtet {lit:.3}, Moos {moss:.3}");
}

/// sprites-sporenwolke-meer AC-04: drei Pilze, drei Formen, mit Umriss.
#[test]
fn sporenwolke_mushrooms_differ_and_have_outlines() {
    let caps: Vec<_> = (0..3)
        .map(|i| frame_raw(&sprite_frames(&format!("sporenwolke/pilz_{i}")), 0))
        .collect();
    for (i, c) in caps.iter().enumerate() {
        let (dark, colours) = outline_stats(c);
        assert!(
            dark >= 0.85 && colours >= 10,
            "Pilz {i}: {:.0} % Umriss, {colours} Farben",
            dark * 100.0
        );
    }
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        let (pa, pb) = (&caps[a].2, &caps[b].2);
        let (mut both, mut any) = (0usize, 0usize);
        for (p, q) in pa.chunks(4).zip(pb.chunks(4)) {
            let (x, y) = (p[3] >= 200, q[3] >= 200);
            both += (x && y) as usize;
            any += (x || y) as usize;
        }
        let share = both as f32 / any.max(1) as f32;
        assert!(share <= 0.75, "Pilz {a}/{b}: {:.0} % gleich", share * 100.0);
    }
}

/// Mittlere Helligkeit der deckenden Pixel in den Zeilen `rows`.
fn rows_luminance((w, _, raw): &(u32, u32, Vec<u8>), rows: std::ops::Range<u32>) -> f32 {
    let row_bytes = (*w * 4) as usize;
    let px: Vec<&[u8]> = raw[rows.start as usize * row_bytes..rows.end as usize * row_bytes]
        .chunks(4)
        .filter(|p| p[3] >= 200)
        .collect();
    px.iter().map(|p| luminance(p)).sum::<f32>() / px.len().max(1) as f32
}

/// sprites-amboss AC-01: Größe und Bildzahl bleiben.
#[test]
fn amboss_sprites_keep_their_size() {
    for (name, w, h) in [
        ("amboss/hintergrund", 640, 360),
        ("amboss/amboss", 56, 46),
        ("amboss/schlot_an", 20, 96),
        ("amboss/schlot_aus", 20, 96),
    ] {
        let data = sprite_frames(name);
        assert_eq!(data.frames.len(), 1, "{name}: Bildzahl");
        assert_eq!((data.width, data.height), (w, h), "{name}");
    }
}

/// sprites-amboss AC-02 und AC-03: Tiefe, lesbare Decke, Boden vorn.
#[test]
fn amboss_background_has_depth_and_readable_ceiling() {
    let bg = frame_raw(&sprite_frames("amboss/hintergrund"), 0);
    let (colours, _) = colour_stats(&bg);
    let mut counts: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for p in bg.2.chunks(4) {
        *counts.entry(p).or_default() += 1;
    }
    let share = *counts.values().max().unwrap_or(&0) as f32 / (640.0 * 360.0);
    assert!(
        colours >= 24 && share <= 0.35,
        "{colours} Farben, {:.0} %",
        share * 100.0
    );
    let ceiling = rows_luminance(&bg, 0..68);
    let wall = rows_luminance(&bg, 68..247);
    let floor = rows_luminance(&bg, 247..360);
    assert!(ceiling < 0.2, "Decke {ceiling:.3}");
    assert!(wall < floor, "Wand {wall:.3}, Boden {floor:.3}");
}

/// sprites-amboss AC-04: Umriss und Schattierung.
#[test]
fn amboss_objects_have_outlines() {
    for name in ["amboss/amboss", "amboss/schlot_an", "amboss/schlot_aus"] {
        let (dark, colours) = outline_stats(&frame_raw(&sprite_frames(name), 0));
        assert!(
            dark >= 0.85 && colours >= 10,
            "{name}: {:.0} % Umriss, {colours} Farben",
            dark * 100.0
        );
    }
}

/// sprites-amboss AC-05: Der brennende Schlot glüht oben.
#[test]
fn burning_chimney_glows_on_top() {
    let on = rows_luminance(&frame_raw(&sprite_frames("amboss/schlot_an"), 0), 0..14);
    let off = rows_luminance(&frame_raw(&sprite_frames("amboss/schlot_aus"), 0), 0..14);
    assert!(on >= off + 0.1, "an {on:.3}, aus {off:.3}");
}

/// sprites-meridian AC-01: Größe und Bildzahl bleiben.
#[test]
fn meridian_sprites_keep_their_size() {
    for (name, w, h) in [
        ("meridian/orin", 64, 64),
        ("meridian/haendlerin", 64, 64),
        ("meridian/waechter", 64, 64),
        ("meridian/brunnen", 128, 96),
        ("meridian/portal", 96, 96),
    ] {
        let data = sprite_frames(name);
        assert_eq!(data.frames.len(), 1, "{name}: Bildzahl");
        assert_eq!((data.width, data.height), (w, h), "{name}");
    }
}

/// sprites-meridian AC-02: drei Figuren, drei Formen.
#[test]
fn meridian_figures_differ_in_shape() {
    let figs: Vec<_> = ["orin", "haendlerin", "waechter"]
        .iter()
        .map(|n| frame_raw(&sprite_frames(&format!("meridian/{n}")), 0))
        .collect();
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        let differ = figs[a]
            .2
            .chunks(4)
            .zip(figs[b].2.chunks(4))
            .filter(|(p, q)| (p[3] >= 200) != (q[3] >= 200))
            .count();
        assert!(differ >= 60, "Figur {a}/{b}: {differ} Pixel");
    }
}

/// sprites-meridian AC-04: Brunnen und Portal mit Umriss und Tiefe.
#[test]
fn meridian_fountain_and_portal_are_shaded() {
    for name in ["meridian/brunnen", "meridian/portal"] {
        let (dark, colours) = outline_stats(&frame_raw(&sprite_frames(name), 0));
        assert!(
            dark >= 0.85 && colours >= 24,
            "{name}: {:.0} % Umriss, {colours} Farben",
            dark * 100.0
        );
    }
}

/// sprites-gemini: übernommene Sprites mit Größe, Bildzahl und Animationen der Datei davor.
/// Tag mit erstem und letztem Bild.
type TagRange = (&'static str, usize, usize);

const GEMINI_SPRITES: [(&str, u32, u32, usize, &[TagRange]); 74] = [
    ("archiv/vela", 96, 96, 1, &[]),
    ("knochenhain/urbaum", 64, 96, 1, &[]),
    ("parlament/tiles", 32, 32, 3, &[]),
    ("sporenwolke/koeder_0", 16, 16, 1, &[]),
    ("sporenwolke/koeder_1", 16, 16, 1, &[]),
    ("sporenwolke/koeder_2", 16, 16, 1, &[]),
    ("sporenwolke/nest_0", 32, 32, 1, &[]),
    ("sporenwolke/nest_1", 32, 32, 1, &[]),
    ("sporenwolke/nest_2", 32, 32, 1, &[]),
    ("amboss/hintergrund", 640, 360, 1, &[]),
    ("amboss/werkstueck_0", 22, 5, 1, &[]),
    ("amboss/werkstueck_1", 22, 5, 1, &[]),
    ("amboss/werkstueck_2", 22, 5, 1, &[]),
    ("archiv/ausgang", 32, 32, 1, &[]),
    ("archiv/datenkugel", 16, 16, 1, &[]),
    ("archiv/kern", 48, 48, 1, &[]),
    ("archiv/knoten", 32, 32, 1, &[]),
    ("archiv/schatten", 32, 48, 1, &[]),
    ("archiv/schatten_gold", 32, 48, 1, &[]),
    ("archiv/splitter", 32, 32, 1, &[]),
    ("archiv/tiles", 32, 32, 5, &[]),
    ("frequenz/dissonanz", 24, 24, 2, &[]),
    ("frequenz/hintergrund", 640, 360, 1, &[]),
    ("frequenz/licht", 24, 24, 1, &[]),
    ("frequenz/schuss_schwach", 4, 10, 1, &[]),
    ("frequenz/schuss_stark", 8, 16, 1, &[]),
    ("frequenz/static", 48, 40, 3, &[]),
    ("glaszeit/kristall_kind", 32, 48, 1, &[]),
    ("glaszeit/kristall_klang", 32, 48, 1, &[]),
    ("inverse_meridian/bank", 32, 32, 1, &[]),
    ("inverse_meridian/truhe", 32, 32, 1, &[]),
    ("kabinett/erinnerung", 32, 32, 2, &[("zucken", 0, 1)]),
    ("kabinett/schnitt", 32, 32, 1, &[]),
    ("kabinett/tiles", 32, 32, 7, &[]),
    ("kippfels/anker", 16, 16, 1, &[]),
    ("kippfels/anker_nah", 16, 16, 1, &[]),
    ("kippfels/hintergrund", 640, 360, 1, &[]),
    ("kippfels/kristall", 32, 32, 1, &[]),
    ("kippfels/tiles", 32, 32, 4, &[]),
    ("kippfels/wegpunkt", 32, 32, 1, &[]),
    ("knochenhain/barrikade", 32, 32, 1, &[]),
    ("knochenhain/feuer", 32, 48, 2, &[("brennt", 0, 1)]),
    ("knochenhain/tiles", 32, 32, 6, &[]),
    ("knochenhain/wurzel", 32, 32, 2, &[("kriecht", 0, 1)]),
    ("meer/koralle", 32, 32, 1, &[]),
    ("meer/laterne_an", 32, 48, 1, &[]),
    ("meer/laterne_aus", 32, 48, 1, &[]),
    ("meer/steg_schatten", 32, 7, 1, &[]),
    ("meer/tiles", 32, 32, 10, &[]),
    ("meer/wache", 64, 64, 2, &[("stand", 0, 0), ("lauf", 0, 1)]),
    ("meridian/brunnen", 128, 96, 1, &[]),
    ("meridian/haendlerin", 64, 64, 1, &[]),
    ("meridian/orin", 64, 64, 1, &[]),
    ("meridian/portal", 96, 96, 1, &[]),
    ("meridian/tiles", 32, 32, 6, &[]),
    ("meridian/waechter", 64, 64, 1, &[]),
    ("parlament/bomber", 32, 32, 1, &[]),
    ("parlament/heiler", 32, 32, 1, &[]),
    ("parlament/schatten", 32, 32, 1, &[]),
    ("parlament/sevra", 32, 32, 1, &[]),
    ("parlament/spaeher", 32, 32, 1, &[]),
    ("parlament/sturm", 32, 32, 1, &[]),
    ("rostgarten/creep", 24, 24, 2, &[("lauf", 0, 1)]),
    ("rostgarten/kern", 32, 48, 1, &[]),
    ("rostgarten/tiles", 32, 32, 6, &[]),
    ("rostgarten/turm", 32, 40, 1, &[]),
    ("rostgarten/turm_verbunden", 32, 40, 1, &[]),
    ("sporenwolke/pilz_0", 32, 48, 1, &[]),
    ("sporenwolke/pilz_1", 32, 48, 1, &[]),
    ("sporenwolke/pilz_2", 32, 48, 1, &[]),
    ("sporenwolke/symbiont_0", 24, 24, 2, &[("huepf", 0, 1)]),
    ("sporenwolke/symbiont_1", 24, 24, 2, &[("huepf", 0, 1)]),
    ("sporenwolke/symbiont_2", 24, 24, 2, &[("huepf", 0, 1)]),
    ("sporenwolke/tiles", 32, 32, 8, &[]),
];

/// Gemini-Sprites, die Licht sind und keinen dunklen Rand brauchen.
const GEMINI_LIGHTS: [&str; 7] = [
    "frequenz/licht",
    "frequenz/schuss_stark",
    "frequenz/schuss_schwach",
    "kabinett/schnitt",
    "amboss/werkstueck_0",
    "amboss/werkstueck_1",
    "amboss/werkstueck_2",
];

fn is_sheet_or_background(name: &str) -> bool {
    name.ends_with("/tiles") || name.ends_with("/hintergrund")
}

/// sprites-gemini AC-01: Name, Größe, Bildzahl und Animationen bleiben.
#[test]
fn gemini_sprites_keep_size_frames_and_tags() {
    for (name, w, h, frames, tags) in GEMINI_SPRITES {
        let data = sprite_frames(name);
        assert_eq!((data.width, data.height), (w, h), "{name}: Größe");
        assert_eq!(data.frames.len(), frames, "{name}: Bildzahl");
        // Bildbereich jedes Tags wie vorher: das Spiel spielt die Animation über diese Bilder ab.
        for &(tag, first, last) in tags {
            let anim = data
                .animations
                .iter()
                .find(|a| a.name.ends_with(&format!("/{tag}")))
                .unwrap_or_else(|| panic!("{name}: Animation {tag} fehlt"));
            let shown: Vec<usize> = anim
                .frames
                .iter()
                .map(|f| (f.uv.x * frames as f32).round() as usize)
                .collect();
            assert_eq!(
                shown,
                (first..=last).collect::<Vec<_>>(),
                "{name}/{tag}: Bilder"
            );
        }
    }
}

/// sprites-gemini AC-02: kein Magenta übrig.
#[test]
fn gemini_sprites_have_no_magenta_left() {
    for (name, _, _, frames, _) in GEMINI_SPRITES {
        let data = sprite_frames(name);
        for i in 0..frames {
            let (_, _, raw) = frame_raw(&data, i);
            let pink = raw
                .chunks(4)
                .filter(|p| p[3] >= 200 && p[0] > 200 && p[2] > 200 && p[1] < 60)
                .count();
            assert_eq!(pink, 0, "{name} Bild {i}: {pink} Magenta-Pixel");
        }
    }
}

/// sprites-gemini AC-03: Kacheln und Hintergründe decken voll.
#[test]
fn gemini_sheets_and_backgrounds_are_opaque() {
    for (name, _, _, frames, _) in GEMINI_SPRITES {
        if !is_sheet_or_background(name) {
            continue;
        }
        let data = sprite_frames(name);
        for i in 0..frames {
            // Die Dornen des Kippfels sind oben frei (Spec sprites-kippfels-frequenz).
            if name == "kippfels/tiles" && i == 3 {
                continue;
            }
            let (_, _, raw) = frame_raw(&data, i);
            assert!(
                raw.chunks(4).all(|p| p[3] == 255),
                "{name} Bild {i}: nicht deckend"
            );
        }
    }
}

/// sprites-gemini AC-04: Figuren und Objekte mit dunklem Rand.
#[test]
fn gemini_figures_have_a_dark_edge() {
    for (name, _, _, frames, _) in GEMINI_SPRITES {
        if is_sheet_or_background(name) || GEMINI_LIGHTS.contains(&name) {
            continue;
        }
        let data = sprite_frames(name);
        for i in 0..frames {
            let (dark, colours) = outline_stats(&frame_raw(&data, i));
            assert!(
                dark >= 0.85 && colours >= 10,
                "{name} Bild {i}: {:.0} % dunkler Rand, {colours} Farben",
                dark * 100.0
            );
        }
    }
}

/// sprites-gemini AC-05: Was Gemini nicht passend geliefert hat, bleibt pixelgleich.
#[test]
fn sprites_not_taken_from_gemini_stay() {
    let expected: [(&str, std::ops::Range<usize>, u64); 7] = [
        ("amigo", 0..10, 8_079_173_262_440_430_188),
        ("amboss/amboss", 0..1, 15_438_621_712_410_229_510),
        ("amboss/grist", 0..1, 13_736_624_010_092_370_632),
        ("amboss/schlot_an", 0..1, 13_870_960_592_655_472_220),
        ("amboss/schlot_aus", 0..1, 17_961_522_914_311_854_014),
        ("glaszeit/samen", 0..1, 13_507_779_921_358_855_910),
        ("glaszeit/tiles", 0..11, 5_221_376_410_307_098_969),
    ];
    let mut wrong = Vec::new();
    for (name, range, sum) in expected {
        let got = frames_checksum(name, range.clone());
        if got != sum {
            wrong.push(format!("(\"{name}\", {range:?}, {got}),"));
        }
    }
    assert!(wrong.is_empty(), "geändert:\n{}", wrong.join("\n"));
}

/// sprites-gemini AC-06: Planken warm, Wasser kühl.
#[test]
fn meer_planks_are_warm_and_water_is_cool() {
    let data = sprite_frames("meer/tiles");
    for i in 0..4 {
        let c = mean_colour(&frame_raw(&data, i));
        assert!(c[2] > c[0], "Wasser {i}: {c:?}");
    }
    for i in 4..8 {
        let c = mean_colour(&frame_raw(&data, i));
        assert!(c[0] > c[2], "Planke {i}: {c:?}");
    }
}

/// sprites-gemini AC-07: Kein zweiter, gemalter Amboss hinter dem Amboss des Spiels.
#[test]
fn amboss_background_has_no_painted_anvil() {
    let (w, _, raw) = frame_raw(&sprite_frames("amboss/hintergrund"), 0);
    let lum = |x0: u32, x1: u32, y0: u32, y1: u32| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = ((y * w + x) * 4) as usize;
                sum += luminance(&raw[i..i + 4]);
                n += 1.0;
            }
        }
        sum / n
    };
    let anvil = lum(292, 348, 201, 247);
    let beside = (lum(200, 256, 201, 247) + lum(384, 440, 201, 247)) / 2.0;
    assert!(
        (anvil - beside).abs() <= beside * 0.25,
        "Amboss-Fleck {anvil:.3}, daneben {beside:.3}"
    );
}

/// sprites-gemini AC-10: Köder und Nester behalten Rot, Blau, Gelb.
#[test]
fn koeder_and_nests_keep_their_colours() {
    for kind in ["koeder", "nest"] {
        for i in 0..3 {
            let (_, _, raw) = frame_raw(&sprite_frames(&format!("sporenwolke/{kind}_{i}")), 0);
            let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
            for p in raw.chunks(4).filter(|p| p[3] >= 200) {
                let (mx, mn) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                if mx > 60 && (mx - mn) as f32 / mx as f32 >= 0.35 {
                    for c in 0..3 {
                        sum[c] += p[c] as f32;
                    }
                    n += 1.0;
                }
            }
            let [r, g, b] = sum.map(|v| v / n.max(1.0));
            let ok = match i {
                0 => r > g * 1.3 && r > b * 1.3,
                1 => b > r * 1.3 && b > g,
                _ => r > b * 1.3 && g > b * 1.3,
            };
            assert!(ok, "{kind}_{i}: Farbe {r:.0}/{g:.0}/{b:.0}");
        }
    }
}

/// Alle `.rs`-Dateien unter `dir`, mit Pfad relativ zu `game/src`.
fn rust_sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir)
        .expect("Quellordner lesbar")
        .flatten()
    {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("Quelldatei lesbar");
            out.push((path.to_string_lossy().replace('\\', "/"), text));
        }
    }
}

/// Spec eingabe-einstellungen AC-02: Außerhalb von `input.rs` und
/// `settings.rs` fragt kein Laufzeitpfad eine Taste direkt ab. Geprüft wird
/// der Teil jeder Datei vor ihrem Testmodul.
#[test]
fn eingabe_ac02_no_runtime_path_asks_for_a_key_directly() {
    let mut sources = Vec::new();
    rust_sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut sources,
    );
    assert!(sources.len() > 30, "die Quellen wurden gefunden");
    let needle = ["Key", "Code::"].concat();
    let mut offenders = Vec::new();
    for (path, text) in &sources {
        if path.ends_with("/src/input.rs") || path.ends_with("/src/settings.rs") {
            continue;
        }
        let runtime = text.split("#[cfg(test)]").next().unwrap_or("");
        for (n, line) in runtime.lines().enumerate() {
            if line.contains(&needle) || line.contains("ctx.input.") {
                offenders.push(format!("{path}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "direkte Tastenabfragen:\n{}",
        offenders.join("\n")
    );
}

/// Spec eingabe-einstellungen AC-11: Die Namen der umbelegbaren Aktionen
/// entstehen aus `action_<name>` und entgehen dem Locale-Scanner; sie und
/// die festen Texte des Menüs stehen in beiden Sprachen.
#[test]
fn eingabe_ac11_settings_texts_exist_in_both_languages() {
    let de = parse_locale(include_str!("../../assets/locale/de.ron"));
    let en = parse_locale(include_str!("../../assets/locale/en.ron"));
    let actions = threadwalker::settings::rebindable_actions();
    assert!(actions.len() >= 10, "es gibt umbelegbare Aktionen");
    let mut keys: Vec<String> = actions
        .iter()
        .map(|a| threadwalker::settings::action_label_key(a))
        .collect();
    for fixed in [
        "title_settings",
        "settings_title",
        "settings_language",
        "settings_master",
        "settings_music",
        "settings_sfx",
        "settings_reset",
        "settings_press_key",
        "settings_hint",
    ] {
        keys.push(fixed.to_string());
    }
    for key in keys {
        assert!(de.contains_key(&key), "de.ron fehlt {key}");
        assert!(en.contains_key(&key), "en.ron fehlt {key}");
    }
}
