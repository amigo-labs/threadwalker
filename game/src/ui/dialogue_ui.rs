use amigo_engine::prelude::*;

use crate::input::{self, act};
use crate::player::PlayerData;
use crate::story::dialogue::{DialogueNode, DialogueRunner};
use crate::systems::localization::GameLocale;

/// Maximale Zeichen pro Dialogzeile (472-px-Panel, Builtin-Font ~6 px je Glyphe).
pub const DIALOG_LINE_CHARS: usize = 74;
/// Zeilenhöhe im Dialogtext.
const LINE_HEIGHT: f32 = 10.0;

/// Bricht Text an Wortgrenzen auf `max_chars` Zeichen um; Wörter, die länger
/// als eine Zeile sind, werden hart getrennt. Vorher lief ein langer Knoten-
/// text rechts aus dem Panel (z. B. `orin_arm`, 113 Zeichen).
pub fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let max = max_chars.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut len = 0usize;
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        if len > 0 && len + 1 + wlen > max {
            lines.push(std::mem::take(&mut current));
            len = 0;
        }
        if wlen > max {
            for ch in word.chars() {
                if len >= max {
                    lines.push(std::mem::take(&mut current));
                    len = 0;
                }
                current.push(ch);
                len += 1;
            }
            continue;
        }
        if len > 0 {
            current.push(' ');
            len += 1;
        }
        current.push_str(word);
        len += wlen;
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Text aus der Locale; fehlt der Key, der Text aus den Dialogdaten.
fn translated(locale: &GameLocale, key: &str, fallback: &str) -> String {
    let text = locale.get(key);
    if text == key {
        fallback.to_string()
    } else {
        text
    }
}

/// Der Text eines Knotens in der gewählten Sprache (Key `dlg_<id>`).
pub fn node_text(node: &DialogueNode, locale: &GameLocale) -> String {
    translated(locale, &format!("dlg_{}", node.id), &node.text)
}

/// Der Text der Auswahl `index` eines Knotens (Key `dlg_<id>_choice_<index>`).
pub fn choice_text(node: &DialogueNode, index: usize, locale: &GameLocale) -> String {
    let fallback = node.choices.get(index).map_or("", |c| c.text.as_str());
    translated(locale, &format!("dlg_{}_choice_{index}", node.id), fallback)
}

/// Wie viele Zeichen von `shown_len` sichtbar sind, wenn der Typewriter
/// `visible` von `source_len` Zeichen des Textes aus den Dialogdaten
/// freigelegt hat. Der Runner zählt am deutschen Text; eine Übersetzung
/// anderer Länge wird im selben Verhältnis aufgedeckt.
pub fn visible_len(visible: usize, source_len: usize, shown_len: usize) -> usize {
    if visible >= source_len {
        shown_len
    } else {
        (shown_len * visible).div_ceil(source_len.max(1))
    }
}

/// Zeichnet die Dialogue-Box am unteren Bildschirmrand.
pub fn draw_dialogue_box(
    ctx: &mut DrawContext,
    dialogue: &DialogueRunner,
    player: &PlayerData,
    locale: &GameLocale,
) {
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
        &locale.get(&node.speaker),
        12.0,
        panel_y + 4.0,
        Color::new(0.9, 0.8, 0.5, 1.0),
    );

    // Text mit Typewriter-Effekt, umgebrochen auf die Panelbreite.
    let text = node_text(node, locale);
    let source_len = node.text.chars().count();
    let shown = visible_len(dialogue.visible_chars, source_len, text.chars().count());
    let visible_text: String = text.chars().take(shown).collect();
    let lines = wrap_text(&visible_text, DIALOG_LINE_CHARS);
    for (i, line) in lines.iter().enumerate() {
        ctx.draw_text(
            line,
            12.0,
            panel_y + 16.0 + i as f32 * LINE_HEIGHT,
            Color::WHITE,
        );
    }
    // Choices beginnen unter dem (vollständig umgebrochenen) Text.
    let text_lines = wrap_text(&text, DIALOG_LINE_CHARS).len().max(1) as f32;
    let choices_y = panel_y + 16.0 + text_lines * LINE_HEIGHT + 8.0;

    // Choices oder Advance-Hinweis
    let choices = dialogue.visible_choices(&player.story_flags);
    let text_complete = dialogue.visible_chars >= source_len;
    if !choices.is_empty() && text_complete {
        let selected = dialogue.selected_choice.min(choices.len() - 1);
        for (i, (index, choice)) in choices.iter().enumerate() {
            let y = choices_y + i as f32 * 12.0;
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
            // die Kosten stehen bereits im Choice-Text.
            let prefix = if is_selected { "> " } else { "  " };
            let label = choice_text(node, *index, locale);
            ctx.draw_text(&format!("{prefix}{label}"), 16.0, y, color);
        }
    } else if text_complete && choices.is_empty() {
        ctx.draw_text(
            &locale.get("dialog_continue"),
            430.0,
            panel_y + 54.0,
            Color::new(0.4, 0.4, 0.4, 1.0),
        );
    }
}

/// Verarbeitet Input für den Dialog. Gibt true zurück wenn der Dialog weitergeht.
pub fn handle_dialogue_input(
    ctx: &GameContext,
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
        if input::pressed(ctx, act::CONFIRM) {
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
        if input::pressed(ctx, act::CONFIRM) {
            dialogue.advance();
        }
    } else {
        // Falls die sichtbare Liste geschrumpft ist (Flag im selben Node
        // geändert): Auswahl in den gültigen Bereich zurückholen.
        dialogue.selected_choice = dialogue.selected_choice.min(num_choices - 1);

        // Choices navigieren
        if input::pressed(ctx, act::UP) && dialogue.selected_choice > 0 {
            dialogue.selected_choice -= 1;
        }
        if input::pressed(ctx, act::DOWN) && dialogue.selected_choice + 1 < num_choices {
            dialogue.selected_choice += 1;
        }
        if input::pressed(ctx, act::CONFIRM) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_text_respects_width_and_keeps_words() {
        let text = "Amigo! Gut, dass du da bist. Die Fäden werden dünner, und das Loom zeigt dir jede Welt mit ihrem eigenen Rhythmus.";
        let lines = wrap_text(text, 40);
        assert!(
            lines.len() >= 3,
            "lang genug für mehrere Zeilen: {:?}",
            lines
        );
        for line in &lines {
            assert!(line.chars().count() <= 40, "Zeile zu lang: {line}");
            assert!(!line.starts_with(' ') && !line.ends_with(' '));
        }
        assert_eq!(lines.join(" "), text, "kein Wort darf verloren gehen");
    }

    #[test]
    fn wrap_text_edge_cases() {
        assert!(wrap_text("", 10).is_empty());
        assert_eq!(wrap_text("kurz", 10), vec!["kurz".to_string()]);
        // Überlanges Wort wird hart getrennt statt über den Rand zu laufen.
        let lines = wrap_text("abcdefghijklmnop", 5);
        assert_eq!(lines, vec!["abcde", "fghij", "klmno", "p"]);
        // max_chars 0 darf nicht endlos schleifen.
        assert_eq!(wrap_text("a b", 0), vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn a_translation_is_revealed_in_step_with_the_source_text() {
        assert_eq!(visible_len(0, 10, 20), 0);
        assert_eq!(visible_len(5, 10, 20), 10);
        assert_eq!(visible_len(1, 10, 5), 1, "das erste Zeichen kommt sofort");
        assert_eq!(visible_len(10, 10, 20), 20);
        assert_eq!(visible_len(99, 10, 20), 20);
        assert_eq!(visible_len(0, 0, 7), 7, "leerer Quelltext: alles sichtbar");
    }

    #[test]
    fn longest_meridian_text_fits_in_panel() {
        // 68 px Panelhöhe: Speaker (y+4), max. 2 Textzeilen (y+16, y+26), dann
        // bis zu zwei Choices ab y+44 – alles unter y+68.
        let mut runner = crate::story::dialogue::DialogueRunner::new();
        runner.load_from_str(crate::worlds::meridian::MERIDIAN_DIALOGUES);
        for node in runner.nodes.values() {
            let lines = wrap_text(&node.text, DIALOG_LINE_CHARS).len();
            assert!(
                lines <= 2,
                "Dialogknoten '{}' braucht {} Zeilen, Panel fasst 2",
                node.id,
                lines
            );
        }
    }
}
