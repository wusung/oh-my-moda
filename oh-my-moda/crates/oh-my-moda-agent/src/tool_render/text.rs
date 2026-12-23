//! 結果區塊中不可信文字的清理與折行：內容不得控制終端，也不得到達行首冒充其他列。

use crate::prompt_text::advance;
use crate::terminal_text::strip_terminal_controls;

/// 單行顯示的字元上限。
const MAX_LINE: usize = 500;

/// 移除控制字元（D-181）並截短過長的行。`line` 不含換行。
pub(super) fn clean_line(line: &str, ellipsis: &str) -> String {
    // 先截短再清理，超長的行不必整行處理；序列被切斷時清理會丟掉剩下的部分。
    let mut chars = line.char_indices();
    let (head, cut) = match chars.nth(MAX_LINE) {
        Some((at, _)) => (&line[..at], true),
        None => (line, false),
    };
    let mut text = strip_terminal_controls(head);
    if cut {
        text.push_str(ellipsis);
    }
    text
}

/// 折成多列；第一列從第 `start` 欄開始，之後各列由呼叫端縮排到同一欄。每列不超過第 `width` 欄。
pub(super) fn wrap(text: &str, start: usize, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut col = start;
    for c in text.chars() {
        let mut end = advance(col, c);
        if end > width && col > start {
            rows.push(String::new());
            end = advance(start, c);
        }
        rows.last_mut().expect("至少一列").push(c);
        col = end;
    }
    rows
}
