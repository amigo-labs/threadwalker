//! Eingabe über Aktionen (Spec `eingabe-einstellungen`).
//!
//! `assets/input.ron` nennt je Aktion ihre Tasten und Gamepad-Knöpfe. Das
//! Spiel baut daraus die Belegung der Engine (`ctx.bindings`); die Engine
//! füllt vor jedem Tick `ctx.actions`. Welten und Menüs fragen nur noch
//! Aktionen ab ([`pressed`], [`held`]), nie eine Taste.

use amigo_engine::prelude::*;
use serde::Deserialize;

/// Die Namen der Aktionen, wie sie in `assets/input.ron` stehen.
pub mod act {
    pub const LEFT: &str = "left";
    pub const RIGHT: &str = "right";
    pub const UP: &str = "up";
    pub const DOWN: &str = "down";
    pub const CONFIRM: &str = "confirm";
    pub const CANCEL: &str = "cancel";
    pub const NEXT: &str = "next";
    pub const ACTION: &str = "action";
    pub const ATTACK: &str = "attack";
    pub const JUMP: &str = "jump";
    pub const GRIP: &str = "grip";
    pub const LINK: &str = "link";
    pub const BUILD: &str = "build";
    pub const SPECIAL: &str = "special";
    pub const RESPAWN: &str = "respawn";
    pub const BACK: &str = "back";
    pub const END_TURN: &str = "end_turn";
    pub const SLOT_1: &str = "slot_1";
    pub const SLOT_2: &str = "slot_2";
    pub const SLOT_3: &str = "slot_3";
    pub const REWIND: &str = "rewind";
    pub const PAUSE: &str = "pause";
    pub const JOURNAL: &str = "journal";
    pub const INVENTORY: &str = "inventory";
    pub const SETTINGS: &str = "settings";
    pub const LANGUAGE: &str = "language";
    pub const QUICKSAVE: &str = "quicksave";
    pub const QUICKLOAD: &str = "quickload";

    /// Alle Aktionen, die das Spiel abfragt.
    pub const ALL: [&str; 28] = [
        LEFT, RIGHT, UP, DOWN, CONFIRM, CANCEL, NEXT, ACTION, ATTACK, JUMP, GRIP, LINK, BUILD,
        SPECIAL, RESPAWN, BACK, END_TURN, SLOT_1, SLOT_2, SLOT_3, REWIND, PAUSE, JOURNAL,
        INVENTORY, SETTINGS, LANGUAGE, QUICKSAVE, QUICKLOAD,
    ];
}

/// Eine Aktion aus `assets/input.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ActionDef {
    pub name: String,
    pub keys: Vec<String>,
    #[serde(default)]
    pub gamepad: Vec<String>,
    /// Erscheint in den Einstellungen und lässt sich dort umbelegen.
    #[serde(default)]
    pub rebind: bool,
}

#[derive(Debug, Deserialize)]
struct InputFile {
    actions: Vec<ActionDef>,
}

const INPUT_SOURCE: &str = include_str!("../../assets/input.ron");

/// Mit dem Editor der Engine gehört F9 dem Editor; Schnellladen liegt dann
/// auf F8.
const EDITOR_QUICKLOAD: &str = "F8";

/// Die Aktionen aus der eingebetteten `assets/input.ron`. Die Datei wird
/// beim Bauen eingebettet und von Tests geprüft; sollte sie dennoch nicht
/// lesbar sein, bleibt die Liste leer und das Spiel meldet es.
pub fn action_defs() -> Vec<ActionDef> {
    let mut defs = match ron::from_str::<InputFile>(INPUT_SOURCE) {
        Ok(file) => file.actions,
        Err(e) => {
            eprintln!("input.ron unbrauchbar ({e}), keine Tastenbelegung");
            Vec::new()
        }
    };
    if cfg!(feature = "editor") {
        for def in defs.iter_mut().filter(|d| d.name == act::QUICKLOAD) {
            def.keys = vec![EDITOR_QUICKLOAD.to_string()];
        }
    }
    defs
}

/// Die Standardbelegung als Belegung der Engine.
pub fn default_bindings() -> ActionBindings {
    let mut bindings = ActionBindings::new();
    for def in action_defs() {
        for key in &def.keys {
            bindings.bind_key(&def.name, key);
        }
        for button in &def.gamepad {
            bindings.bind_gamepad(&def.name, button);
        }
    }
    bindings
}

/// Die Tasten (ohne Gamepad-Knöpfe), an denen `action` gerade hängt.
pub fn keys_of(bindings: &ActionBindings, action: &str) -> Vec<String> {
    bindings
        .get_bindings(action)
        .iter()
        .filter_map(|b| match b {
            InputBinding::Key(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

/// Legt `action` auf genau diese Tasten; ihre Gamepad-Knöpfe bleiben.
pub fn set_keys(bindings: &mut ActionBindings, action: &str, keys: &[String]) {
    let pads: Vec<InputBinding> = bindings
        .get_bindings(action)
        .iter()
        .filter(|b| !matches!(b, InputBinding::Key(_)))
        .cloned()
        .collect();
    let mut all: Vec<InputBinding> = keys.iter().cloned().map(InputBinding::Key).collect();
    all.extend(pads);
    bindings.bindings.insert(action.to_string(), all);
}

/// Ab dieser Auslenkung zählt der linke Stick als Richtung.
const STICK_THRESHOLD: f32 = 0.5;

/// Ob der linke Stick eines Gamepads in die Richtung von `action` zeigt.
///
/// Klebecode für eine Engine-Lücke: Die Aktions-Belegung der Engine kennt
/// nur Knöpfe, keine Achsen (`InputBinding` hat keinen Stick). Der Stick
/// steht deshalb nicht in `ctx.actions` und damit auch nicht in den
/// Replays der Engine.
fn stick_points(ctx: &GameContext, action: &str) -> bool {
    let (sx, sy) = match action {
        act::LEFT => (-1.0, 0.0),
        act::RIGHT => (1.0, 0.0),
        // gilrs: Stick nach oben ist positiv.
        act::UP => (0.0, 1.0),
        act::DOWN => (0.0, -1.0),
        _ => return false,
    };
    ctx.gamepad.connected_ids().any(|id| {
        let (x, y) = ctx.gamepad.left_stick(id);
        x * sx + y * sy > STICK_THRESHOLD
    })
}

/// Die Aktion wurde in diesem Tick ausgelöst.
pub fn pressed(ctx: &GameContext, action: &str) -> bool {
    ctx.actions.pressed(action)
}

/// Die Aktion ist gehalten (Taste, Knopf oder, für Richtungen, der Stick).
pub fn held(ctx: &GameContext, action: &str) -> bool {
    ctx.actions.held(action) || stick_points(ctx, action)
}

/// Gehaltene Richtung als (dx, dy), je −1, 0 oder +1; +y ist unten.
pub fn direction(ctx: &GameContext) -> (f32, f32) {
    let axis = |neg: &str, pos: &str| {
        let mut v = 0.0;
        if held(ctx, neg) {
            v -= 1.0;
        }
        if held(ctx, pos) {
            v += 1.0;
        }
        v
    };
    (axis(act::LEFT, act::RIGHT), axis(act::UP, act::DOWN))
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_engine::amigo_input::action_map::key_from_name;

    /// Spec eingabe-einstellungen AC-01: Jede Aktion des Codes steht in
    /// `input.ron` mit mindestens einer Taste, und die Datei nennt keine
    /// Aktion, die der Code nicht kennt.
    #[test]
    fn eingabe_ac01_every_action_of_the_code_has_a_key_in_input_ron() {
        let defs = action_defs();
        for action in act::ALL {
            let def = defs.iter().find(|d| d.name == action);
            assert!(
                def.is_some_and(|d| !d.keys.is_empty()),
                "Aktion {action} hat in input.ron keine Taste"
            );
        }
        for def in &defs {
            assert!(
                act::ALL.contains(&def.name.as_str()),
                "input.ron nennt die unbekannte Aktion {}",
                def.name
            );
        }
        assert_eq!(defs.len(), act::ALL.len(), "keine Aktion steht doppelt");
    }

    /// AC-01: Jeder Tasten- und Knopfname der Datei ist der Engine bekannt.
    #[test]
    fn eingabe_ac01_every_key_and_button_name_is_known_to_the_engine() {
        for def in action_defs() {
            for key in &def.keys {
                assert!(
                    key_from_name(key).is_some(),
                    "{}: unbekannte Taste {key}",
                    def.name
                );
            }
        }
        let bindings = default_bindings();
        assert_eq!(bindings.unknown_inputs(), Vec::new());
        // Ein unbekannter Knopfname wird von `bind_gamepad` verworfen oder
        // als unbekannt gemeldet; beides fiele hier auf.
        for def in action_defs() {
            let pads = bindings
                .get_bindings(&def.name)
                .iter()
                .filter(|b| !matches!(b, InputBinding::Key(_)))
                .count();
            assert_eq!(pads, def.gamepad.len(), "{}: Gamepad-Knöpfe", def.name);
        }
    }

    /// AC-07 (Baustein): `set_keys` ersetzt die Tasten und lässt die Knöpfe.
    #[test]
    fn eingabe_ac07_set_keys_replaces_keys_and_keeps_gamepad_buttons() {
        let mut bindings = default_bindings();
        set_keys(&mut bindings, act::GRIP, &["G".to_string()]);
        assert_eq!(keys_of(&bindings, act::GRIP), vec!["G".to_string()]);
        assert_eq!(bindings.get_bindings(act::GRIP).len(), 2);
    }
}
