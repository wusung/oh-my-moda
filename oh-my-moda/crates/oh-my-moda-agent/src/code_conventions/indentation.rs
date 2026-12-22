//! 縮排樣式偵測（REQ-242）。

use super::votes::Votes;
use super::IndentationStyle;

/// 視為一層縮排的空白數範圍；範圍外的增加量是對齊，不是縮排。
const LEVEL_WIDTHS: std::ops::RangeInclusive<usize> = 2..=8;

/// 偵測 `content` 的縮排樣式。
///
/// 以「比前一個非空行多縮排多少」推算每層寬度，不看絕對前導空白數（巢狀
/// 第 2 層的 4 個空白在 2 空格專案中仍是每層 2 空格）。沒有縮排或增加量分歧
/// 時回傳 `Unknown`。
pub fn detect_indentation(content: &str) -> IndentationStyle {
    indentation_votes(content)
        .verdict(IndentationStyle::Unknown)
        .unwrap_or(IndentationStyle::Unknown)
}

/// 每次縮排加深投一票。
pub(super) fn indentation_votes(content: &str) -> Votes<IndentationStyle> {
    let mut votes = Votes::default();
    let mut previous = Leading::None;
    for line in content.lines() {
        let text = line.trim_start();
        // 區塊註解的續行（` * …`）多一格對齊，不代表縮排。
        if text.is_empty() || text.starts_with('*') {
            continue;
        }
        let current = leading(&line[..line.len() - text.len()]);
        match (previous, current) {
            (Leading::None, Leading::Tabs(_)) => votes.add(IndentationStyle::Tabs),
            (Leading::Tabs(before), Leading::Tabs(now)) if now > before => {
                votes.add(IndentationStyle::Tabs)
            }
            (Leading::None, Leading::Spaces(now)) => add_width(&mut votes, now),
            (Leading::Spaces(before), Leading::Spaces(now)) if now > before => {
                add_width(&mut votes, now - before)
            }
            _ => {}
        }
        previous = current;
    }
    votes
}

fn add_width(votes: &mut Votes<IndentationStyle>, width: usize) {
    if LEVEL_WIDTHS.contains(&width) {
        votes.add(IndentationStyle::Spaces(width));
    }
}

/// 一行的前導空白。
#[derive(Debug, Clone, Copy)]
enum Leading {
    None,
    Spaces(usize),
    /// 以 tab 開頭；其後的空白是對齊，不計。
    Tabs(usize),
}

fn leading(whitespace: &str) -> Leading {
    let tabs = whitespace.chars().take_while(|&c| c == '\t').count();
    let spaces = whitespace.chars().take_while(|&c| c == ' ').count();
    match (tabs, spaces) {
        (0, 0) => Leading::None,
        (0, spaces) => Leading::Spaces(spaces),
        (tabs, _) => Leading::Tabs(tabs),
    }
}
