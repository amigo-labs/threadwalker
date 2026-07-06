use amigo_engine::prelude::*;

use crate::player::PlayerData;
use crate::story::dialogue::DialogueRunner;

/// Zeichnet die Dialogue-Box am unteren Bildschirmrand.
pub fn draw_dialogue_box(ctx: &mut DrawContext, dialogue: &DialogueRunner, player: &PlayerData) {
    let node = match dialogue.current_node() {
        Some(n) => n,
        None => return,
    };

    // Hintergrund-Panel
    let panel_y = 198.0;
    let panel_h = 68.0;
    ctx.draw_rect(
        Rect::new(4.0, panel_y, 472.0, panel_h),
        Color::new(0.03, 0.03, 0.08, 0.95),
    );
    // Rand
    ctx.draw_rect(
        Rect::new(4.0, panel_y, 472.0, 1.0),
        Color::new(0.3, 0.4, 0.6, 0.8),
    );

    // Speaker-Name
    ctx.draw_text(
        &node.speaker,
        12.0,
        panel_y + 4.0,
        Color::new(0.9, 0.8, 0.5, 1.0),
    );

    // Text mit Typewriter-Effekt
    let visible_text: String = node.text.chars().take(dialogue.visible_chars).collect();
    ctx.draw_text(&visible_text, 12.0, panel_y + 16.0, Color::WHITE);

    // Choices oder Advance-Hinweis
    let choices = dialogue.visible_choices(&player.story_flags);
    let text_complete = dialogue.visible_chars >= node.text.chars().count();
    if !choices.is_empty() && text_complete {
        let selected = dialogue.selected_choice.min(choices.len() - 1);
        for (i, (_, choice)) in choices.iter().enumerate() {
            let y = panel_y + 34.0 + i as f32 * 12.0;
            let is_selected = i == selected;
            let affordable = player.gold >= choice.cost;
            let color = if !affordable {
                Color::new(0.4, 0.35, 0.35, 1.0)
            } else if is_selected {
                Color::new(1.0, 0.9, 0.4, 1.0)
            } else {
                Color::new(0.6, 0.6, 0.6, 1.0)
            };
            // Unbezahlbar wird nur über die ausgegraute Farbe signalisiert –
            // die Kosten stehen bereits im Choice-Text, ein Text-Suffix wäre
            // hier nicht lokalisierbar (Welten haben keinen Locale-Zugriff).
            let prefix = if is_selected { "> " } else { "  " };
            ctx.draw_text(&format!("{}{}", prefix, choice.text), 16.0, y, color);
        }
    } else if text_complete && choices.is_empty() {
        ctx.draw_text(
            "[ENTER]",
            430.0,
            panel_y + 54.0,
            Color::new(0.4, 0.4, 0.4, 1.0),
        );
    }
}

/// Verarbeitet Input für den Dialog. Gibt true zurück wenn der Dialog weitergeht.
pub fn handle_dialogue_input(
    input: &InputState,
    dialogue: &mut DialogueRunner,
    player: &PlayerData,
) -> bool {
    if !dialogue.is_active() {
        return false;
    }

    let node = match dialogue.current_node() {
        Some(n) => n.clone(),
        None => return false,
    };

    // Text noch nicht komplett → Enter zeigt alles
    if dialogue.visible_chars < node.text.chars().count() {
        if input.pressed(KeyCode::Enter) || input.pressed(KeyCode::Space) {
            dialogue.reveal_all();
        }
        return true;
    }

    // Choices-Info extrahieren um Borrow-Konflikte zu vermeiden
    let choices_info: Vec<(usize, u32)> = dialogue
        .visible_choices(&player.story_flags)
        .iter()
        .map(|(idx, c)| (*idx, c.cost))
        .collect();
    let num_choices = choices_info.len();

    if num_choices == 0 {
        // Linearer Dialog: Enter = advance
        if input.pressed(KeyCode::Enter) || input.pressed(KeyCode::Space) {
            dialogue.advance();
        }
    } else {
        // Falls die sichtbare Liste geschrumpft ist (Flag im selben Node
        // geändert): Auswahl in den gültigen Bereich zurückholen.
        dialogue.selected_choice = dialogue.selected_choice.min(num_choices - 1);

        // Choices navigieren
        if input.pressed(KeyCode::ArrowUp) && dialogue.selected_choice > 0 {
            dialogue.selected_choice -= 1;
        }
        if input.pressed(KeyCode::ArrowDown) && dialogue.selected_choice + 1 < num_choices {
            dialogue.selected_choice += 1;
        }
        if input.pressed(KeyCode::Enter) || input.pressed(KeyCode::Space) {
            if let Some(&(real_index, cost)) = choices_info.get(dialogue.selected_choice) {
                // Unbezahlbare Choices sind sichtbar, aber nicht wählbar.
                if player.gold >= cost {
                    dialogue.choose(real_index);
                }
            }
        }
    }

    true
}
