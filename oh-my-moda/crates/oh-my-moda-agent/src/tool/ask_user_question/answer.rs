//! `AskUserQuestion` 的結果文字；不碰終端。

use oh_my_moda_ui::question_card::{Card, Chosen};
use super::input::Input;

/// 組裝工具結果文字。
pub(super) fn text(input: &Input, card: &Card) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut any_fill = false;
    for (i, asked) in input.questions.iter().enumerate() {
        let chosen: Chosen = card.chosen(i);
        if chosen.options.is_empty() && chosen.text.is_none() {
            continue;
        }
        let mut labels: Vec<String> = chosen
            .options
            .iter()
            .map(|&idx| asked.options[idx].label.clone())
            .collect();
        if let Some(fill) = &chosen.text {
            any_fill = true;
            let fill = fill.trim();
            if !fill.is_empty() {
                labels.push(fill.to_string());
            }
        }
        parts.push(format!("\"{}\"=\"{}\"", asked.question, labels.join(", ")));
    }
    if parts.is_empty() {
        return "The user did not answer the questions.".to_string();
    }
    let joined = parts.join(", ");
    if any_fill {
        format!("The user answered: {joined}. Read the answers carefully — they may request clarification, changes, or that you not proceed — and follow what they actually say.")
    } else {
        format!("Your questions have been answered: {joined}. You can now continue with these answers in mind.")
    }
}

#[cfg(test)]
mod tests;
