//! 提問的畫面；排版取自 Claude Code 2.1.357 實測。
//!
//! 題目、選項與自填文字都是不可信內容，一律經 `prompt_text` 轉換並折行；每一列都不超過 `width`。

use super::input::{Asked, Input};
use crate::prompt_text::{advance, columns, fold_rows, visible_inline};
use oh_my_moda_ui::question_card::Card;

const PLACEHOLDER: &str = "Type something else";
const NOT_ANSWERED: &str = "Not answered";
/// 審閱頁標題欄的上限；窄終端時另以寬度的三分之一為限。
const MAX_HEADER: usize = 24;
/// 留給提問以外內容（底部區）的列數，以及提問至少要有的列數。
const RESERVED: usize = 8;
const MIN_ROWS: usize = 6;

/// 畫面內容；`focus` 是游標所在項目的列（起、迄，不含迄）。
#[derive(Default)]
struct Body {
    rows: Vec<String>,
    focus: (usize, usize),
}

impl Body {
    fn item(&mut self, focused: bool, rows: impl IntoIterator<Item = String>) {
        let start = self.rows.len();
        self.rows.extend(rows);
        if focused {
            self.focus = (start, self.rows.len());
        }
    }
}

/// 整個提問，由上而下：標題、內容、按鍵提示。高度不足時內容只留游標附近的一段。
pub(super) fn rows(input: &Input, card: &Card, width: usize, height: usize) -> Vec<String> {
    let body = if card.on_review() { review(input, card, width) } else { question(&input.questions[card.tab], card, width) };
    let room = height.saturating_sub(RESERVED).max(MIN_ROWS) - 2;
    // 游標列之上保留越多越好，才看得到題目。
    let start = body.focus.1.saturating_sub(room).min(body.focus.0);
    let shown = body.rows.into_iter().skip(start).take(room);
    std::iter::once(title(input, card, width)).chain(shown).chain([clip(&hint(card), width)]).collect()
}

/// `Ask · 標題`；多題時列出全部分頁，目前的分頁反白。
fn title(input: &Input, card: &Card, width: usize) -> String {
    if !card.has_review() {
        return clip(&format!("  Ask · {}", inline(&input.questions[0].header)), width);
    }
    let tabs = input.questions.iter().enumerate().map(|(i, asked)| {
        let mark = if answer(asked, card, i).is_some() { " ✔" } else { "" };
        format!("{}{mark}", inline(&asked.header))
    });
    let mut out = "  Ask".to_string();
    let mut used = columns(&out);
    for (i, tab) in tabs.chain(["Submit".to_string()]).enumerate() {
        let gap = if i == 0 { "  " } else { "   " };
        let text = clip(&tab, width.saturating_sub(used + gap.len()));
        if text.is_empty() {
            break;
        }
        used += gap.len() + columns(&text);
        out += gap;
        out += &if i == card.tab { reverse(&text) } else { text };
    }
    out
}

fn question(asked: &Asked, card: &Card, width: usize) -> Body {
    let mut body = Body::default();
    body.rows.extend(asked_rows(&asked.question, width));
    let entry = &card.entries[card.tab];
    let chosen = card.chosen(card.tab);
    for (i, choice) in asked.options.iter().enumerate() {
        let focused = entry.cursor == i;
        let prefix = prefix(focused, i, asked.multi.then_some(entry.picked[i]));
        let indent = blank(&prefix);
        let mut rows = folded(&prefix, &one_line(&choice.label), &indent, width.saturating_sub(3));
        if !asked.multi && chosen.options.contains(&i) {
            rows.last_mut().into_iter().for_each(|row| row.push_str(" ✔"));
        }
        if !choice.description.trim().is_empty() {
            rows.extend(folded(&indent, &one_line(&choice.description), &indent, width));
        }
        body.item(focused, rows);
    }
    let other = asked.options.len();
    let focused = entry.cursor == other;
    let prefix = prefix(focused, other, asked.multi.then_some(entry.picked[other]));
    let mut rows = other_rows(&prefix, &entry.text, focused.then_some(entry.caret), width.saturating_sub(3));
    if !asked.multi && chosen.text.is_some() {
        rows.last_mut().into_iter().for_each(|row| row.push_str(" ✔"));
    }
    body.item(focused, rows);
    if asked.multi {
        let focused = entry.cursor > other;
        let label = if card.has_review() { "Next" } else { "Submit" };
        body.item(focused, [format!("{}   {label}", marker(focused))]);
    }
    body
}

/// 題目；超過一列時每列加上 `│ `，不會被誤認為選項或提示。
fn asked_rows(question: &str, width: usize) -> Vec<String> {
    let rows = folded("  ", question, "  ", width);
    if rows.len() == 1 {
        return rows;
    }
    let bar = "  │ ";
    folded("", question, "", width.saturating_sub(columns(bar))).into_iter().map(|row| format!("{bar}{row}")).collect()
}

/// 自填列；`caret` 是文字游標（字元位置），以反白顯示。
fn other_rows(prefix: &str, text: &str, caret: Option<usize>, width: usize) -> Vec<String> {
    let indent = blank(prefix);
    let Some(caret) = caret else {
        return folded(prefix, if text.is_empty() { PLACEHOLDER } else { text }, &indent, width);
    };
    // 游標在結尾時落在多出來的空白上。
    let shown = if text.is_empty() { PLACEHOLDER.to_string() } else { format!("{text} ") };
    let mut before = 0;
    let mut out = Vec::new();
    for (i, row) in fold_rows(prefix, &shown, &indent, width).into_iter().enumerate() {
        let lead = if i == 0 { prefix } else { &indent }.chars().count();
        let end = before + row.chars;
        out.push(if (before..end).contains(&caret) {
            let left: String = shown.chars().skip(before).take(caret - before).collect();
            reverse_at(&row.text, lead + visible_inline(&left).chars().count())
        } else {
            row.text
        });
        before = end;
    }
    out
}

/// 審閱頁：每題的答案，以及送出與取消。
fn review(input: &Input, card: &Card, width: usize) -> Body {
    let headers: Vec<String> = input.questions.iter().map(|q| format!("{}:", clip(&inline(&q.header), MAX_HEADER.min(width / 3)))).collect();
    let widest = headers.iter().map(|h| columns(h)).max().unwrap_or(0);
    let mut body = Body::default();
    for (i, (asked, header)) in input.questions.iter().zip(&headers).enumerate() {
        let prefix = format!("  {header}{}", " ".repeat(widest - columns(header) + 2));
        let answer = answer(asked, card, i);
        body.rows.extend(folded(&prefix, answer.as_deref().unwrap_or(NOT_ANSWERED), "      ", width));
    }
    for (i, label) in ["Submit answers", "Cancel"].iter().enumerate() {
        let focused = card.review_cursor == i;
        body.item(focused, [clip(&format!("{}{label}", prefix(focused, i, None)), width)]);
    }
    body
}

/// 顯示用的答案；沒作答為 `None`。
fn answer(asked: &Asked, card: &Card, question: usize) -> Option<String> {
    let chosen = card.chosen(question);
    let labels = chosen.options.iter().map(|&i| asked.options[i].label.clone());
    let all: Vec<String> = labels.chain(chosen.text).collect();
    (!all.is_empty()).then(|| one_line(&all.join(", ")))
}

fn hint(card: &Card) -> String {
    let (mut switch, action) = if card.on_review() {
        (true, "enter to select")
    } else {
        let (question, entry) = (card.questions[card.tab], &card.entries[card.tab]);
        let on_other = entry.cursor == question.options;
        let action = match question.multi {
            true if entry.cursor < question.options => "space to toggle",
            true => "enter to confirm",
            false if on_other => "enter to submit",
            false => "enter to select",
        };
        // 自填列有文字時，左右鍵移動文字游標。
        (!(on_other && !entry.text.is_empty()), action)
    };
    switch &= card.has_review();
    format!("  ↑/↓ to navigate{} · {action} · esc to cancel", if switch { " · ←/→ to switch" } else { "" })
}

fn marker(focused: bool) -> &'static str {
    if focused { "  ❯ " } else { "    " }
}

/// 選項列的開頭；`picked` 只有多選有。
fn prefix(focused: bool, index: usize, picked: Option<bool>) -> String {
    let check = match picked {
        Some(true) => "[✔] ",
        Some(false) => "[ ] ",
        None => "",
    };
    format!("{}{}. {check}", marker(focused), index + 1)
}

/// 與 `prefix` 對齊的空白；其中的符號都佔一欄。
fn blank(prefix: &str) -> String {
    " ".repeat(prefix.chars().count())
}

fn folded(prefix: &str, text: &str, indent: &str, width: usize) -> Vec<String> {
    fold_rows(prefix, text, indent, width).into_iter().map(|row| row.text).collect()
}

/// 選項與答案的換行換成空格，不會多出看似另一個項目的列。
fn one_line(text: &str) -> String {
    text.replace('\n', " ")
}

fn inline(text: &str) -> String {
    visible_inline(&one_line(text))
}

/// 放不下時截斷並以 `...` 結尾；連 `...` 都放不下時為空的。`text` 須已轉換過。
fn clip(text: &str, width: usize) -> String {
    const MORE: &str = "...";
    if columns(text) <= width {
        return text.to_string();
    }
    let Some(room) = width.checked_sub(MORE.len()) else { return String::new() };
    let mut col = 0;
    let fits = |c: &char| {
        col = advance(col, *c);
        col <= room
    };
    text.chars().take_while(fits).collect::<String>() + MORE
}

fn reverse(text: &str) -> String {
    format!("\x1b[7m{text}\x1b[27m")
}

/// 把第 `at` 個字元反白。
fn reverse_at(row: &str, at: usize) -> String {
    row.chars().enumerate().map(|(i, c)| if i == at { reverse(&c.to_string()) } else { c.to_string() }).collect()
}

#[cfg(test)]
mod tests;
