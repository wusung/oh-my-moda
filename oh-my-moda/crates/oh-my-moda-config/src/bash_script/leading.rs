//! 命令開頭的 `名稱[…]`（D-225 修正輪 3）：bash 整段讀成一個字詞，其他位置則照常以空白與運算子切開。
//!
//! 判斷錯誤會漏看真正執行的命令，所以有兩道防線：
//! - [`Lead`] 依 bash 的規則判斷目前是不是命令開頭（以 bash 5.3.9 逐一實測）。
//! - [`has_index`] 為真時，`readings` 另外產生一律切開與一律視為一個字詞的讀法，由呼叫端全部比對。

use super::written::assignment;

/// 遇到 `名稱[` 時的讀法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Indexes {
    /// 依 bash 的規則，只有命令開頭才是一個字詞。
    Grammar,
    /// 一律照常切開。
    Split,
    /// 一律視為一個字詞。只看切開的讀法不夠：`a[ # ]; b` 切開後，`b` 會變成註解。
    Joined,
}

/// 解析 `text` 需要的讀法；沒有差別時只有一種。
pub(super) fn indexes(text: &str) -> &'static [Indexes] {
    if has_index(text) { &[Indexes::Grammar, Indexes::Split, Indexes::Joined] } else { &[Indexes::Grammar] }
}

/// 是否有 `名稱[…]`，而且兩種讀法的結果可能不同：括號內有空白、運算子、註解或引號。
/// 不理會外層的引號，只會多算。只掃描一次，巢狀的括號併入最外層。
fn has_index(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    let (mut depth, mut named) = (0usize, false);
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'\n') => {
                chars.next();
                continue; // 接續下一行，名稱可以跨行
            }
            '[' if depth > 0 || named => depth += 1,
            ']' if depth > 0 => depth -= 1,
            ' ' | '\t' | '\n' | ';' | '|' | '&' | '(' | ')' | '<' | '>' | '#' | '\'' | '"' | '\\' | '`' if depth > 0 => return true,
            _ => {}
        }
        named = c.is_ascii_alphanumeric() || c == '_';
    }
    depth > 0 // 沒有結尾：視為一個字詞時無法解析
}

/// 目前的簡單命令讀到哪裡，決定下一個字詞是否仍在命令開頭。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lead {
    /// 還可以接保留字。
    Start,
    /// `time` 之後，可以接 `-p`、`--`。
    Time,
    /// `time -p` 之後，可以接 `--`。
    TimePosix,
    /// `coproc` 之後：保留字，或任何一個字詞當作名稱。
    Coproc,
    /// `function` 之後的名稱。
    Function,
    /// `for`、`select` 之後的變數名稱。
    Loop,
    /// `for x` 之後：省略 `in` 時可以直接接 `do`。
    LoopName,
    /// 變數指定之後：保留字只是一般命令名稱。
    Assigned,
    /// 只有重新導向：同上，但後面還可以再接重新導向。
    Redirected,
    /// 已經有命令名稱，或變數指定之後又有重新導向。
    Closed,
}

impl Lead {
    /// 下一個 `名稱[…]` 是否為一個字詞。
    pub(super) fn joins(self) -> bool {
        !matches!(self, Lead::Function | Lead::Loop | Lead::LoopName | Lead::Closed)
    }

    /// 讀過一個字詞之後。`keyword` 是沒有引號時的文字，有引號時是空的；`raw` 是原文。
    pub(super) fn word(self, keyword: &str, raw: &str) -> Self {
        match (self, keyword) {
            (Lead::Function, _) => return Lead::Start,
            (Lead::Loop, _) => return Lead::LoopName,
            (Lead::LoopName, "do") => return Lead::Start,
            (Lead::LoopName | Lead::Closed, _) => return Lead::Closed,
            (Lead::Time, "-p") => return Lead::TimePosix,
            (Lead::Time | Lead::TimePosix, "--") => return Lead::Start,
            _ => {}
        }
        if !matches!(self, Lead::Assigned | Lead::Redirected) {
            match keyword {
                "!" | "{" | "}" | "if" | "then" | "elif" | "else" | "fi" | "while" | "until" | "do" | "done" | "esac" => return Lead::Start,
                "time" => return Lead::Time,
                "coproc" => return Lead::Coproc,
                "function" => return Lead::Function,
                "for" | "select" => return Lead::Loop,
                "case" => return Lead::Closed,
                _ => {}
            }
        }
        if assignment(raw).is_some() {
            Lead::Assigned
        } else if self == Lead::Coproc {
            Lead::Start
        } else {
            Lead::Closed
        }
    }

    /// 讀過一個重新導向之後。
    pub(super) fn redirect(self) -> Self {
        if self.joins() && self != Lead::Assigned { Lead::Redirected } else { Lead::Closed }
    }
}
