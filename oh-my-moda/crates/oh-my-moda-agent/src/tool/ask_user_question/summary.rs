//! 作答摘要的內容（SA-187）；不碰終端。

use oh_my_moda_ui::question_card::Card;
use super::input::Input;

/// 每個有作答的問題一列 `題目 → 答案`。
pub(super) fn answered(input: &Input, card: &Card, arrow: &str) -> Vec<String> {
    input
        .questions
        .iter()
        .enumerate()
        .filter_map(|(i, asked)| Some(format!("{} {arrow} {}", asked.question, super::answer::chosen(asked, &card.chosen(i))?)))
        .collect()
}

/// 取消時每個問題一列 `題目 (甲 / 乙)`。
pub(super) fn declined(input: &Input) -> Vec<String> {
    input
        .questions
        .iter()
        .map(|asked| {
            let labels: Vec<&str> = asked.options.iter().map(|option| option.label.as_str()).collect();
            format!("{} ({})", asked.question, labels.join(" / "))
        })
        .collect()
}
