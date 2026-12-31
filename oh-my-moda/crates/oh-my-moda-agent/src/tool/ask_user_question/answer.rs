//! `AskUserQuestion` 的結果文字；不碰終端。

use oh_my_moda_ui::question_card::{Card, Chosen};
use super::input::{Asked, Input};

/// 組裝工具結果文字。
pub(super) fn text(input: &Input, card: &Card) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut any_fill = false;
    for (i, asked) in input.questions.iter().enumerate() {
        let chosen: Chosen = card.chosen(i);
        let Some(answer) = self::chosen(asked, &chosen) else { continue };
        any_fill |= chosen.text.is_some();
        parts.push(format!("\"{}\"=\"{answer}\"", asked.question));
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

/// 一題的答案文字；沒有作答時為 `None`。
pub(super) fn chosen(asked: &Asked, chosen: &Chosen) -> Option<String> {
    if chosen.options.is_empty() && chosen.text.is_none() {
        return None;
    }
    let mut labels: Vec<&str> = chosen.options.iter().map(|&idx| asked.options[idx].label.as_str()).collect();
    labels.extend(chosen.text.as_deref().map(str::trim).filter(|fill| !fill.is_empty()));
    Some(labels.join(", "))
}

#[cfg(test)]
mod tests;
