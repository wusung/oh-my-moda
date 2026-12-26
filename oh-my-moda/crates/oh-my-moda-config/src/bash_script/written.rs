//! 命令中的寫法（D-219）：權限規則依文字比對，需要引號、展開與重新導向的原文。

use super::{ansi, is_mark, Ch, ShellWord, Simple, UNKNOWN};

/// 一個簡單命令的寫法；開頭的保留字已去掉，與 [`Simple::words`] 同步。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Written {
    /// 與 [`Simple::words`] 一一對應。
    pub words: Vec<Token>,
    pub redirects: Vec<Redirect>,
    /// 不是一般命令時的種類。
    pub heading: Option<Heading>,
}

/// 沒有命令名稱、但須與一般命令分辨的部分。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Heading {
    /// `for` 之後的字詞：變數名稱、`in` 與各個值。
    For(Vec<Token>),
    Select(Vec<Token>),
    Case(Vec<Token>),
    /// `[[ … ]]`；字詞包含其中的運算子。
    Condition,
    /// 會展開的 heredoc 內文；其中的命令在 [`Simple::subs`]。
    Heredoc,
}

impl Heading {
    pub(super) fn named(keyword: &str, words: &[Token]) -> Self {
        let words = words.to_vec();
        match keyword {
            "for" => Heading::For(words),
            "select" => Heading::Select(words),
            _ => Heading::Case(words),
        }
    }
}

/// 一個字詞的寫法。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Token {
    /// 原文，含引號與反斜線。
    pub raw: String,
    /// 去掉引號與反斜線；展開的部分保留原文，`$'…'` 則是換成實際字元後的內容。
    pub plain: String,
    /// 各段展開的原文，例如 `$HOME`、`$(pwd)`。
    pub expansions: Vec<String>,
}

impl Token {
    /// 展開的部分全部是 `$'…'` 時，換成實際字元的內容。
    pub fn decoded(&self) -> Option<ShellWord> {
        let known = !self.expansions.is_empty() && self.expansions.iter().all(|e| e.starts_with("$'"));
        known.then(|| {
            // 內嵌腳本中，外層看不出內容的部分是代號
            let chars = self.plain.chars().map(|c| Ch::new(if is_mark(c) { UNKNOWN } else { c }, false));
            ShellWord(chars.collect())
        })
    }

    pub(super) fn new(raw: String, word: &ShellWord, expansions: Vec<String>) -> Self {
        let mut plain = String::with_capacity(raw.len());
        let mut parts = expansions.iter();
        for ch in &word.0 {
            match ch.c {
                UNKNOWN => {
                    let part = parts.next().map_or("", String::as_str);
                    plain.push_str(ansi::ansi(part).as_deref().unwrap_or(part));
                }
                c => plain.push(c),
            }
        }
        Self { raw, plain, expansions }
    }
}

/// `NAME=value`、`NAME+=value`、`NAME[i]=value` 的名稱與值；名稱不可加引號，索引可以是任何文字。
pub fn assignment(raw: &str) -> Option<(&str, &str)> {
    let end = raw.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')?;
    if end == 0 || raw.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let equals = if raw[end..].starts_with('[') {
        let ends = ["]=", "]+="].iter().filter_map(|close| raw[end..].find(close).map(|at| end + at + close.len() - 1));
        ends.min()?
    } else {
        end + usize::from(raw[end..].starts_with('+'))
    };
    raw[equals..].strip_prefix('=').map(|value| (&raw[..equals], value))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Redirect {
    /// 前面有幾個字詞。
    pub at: usize,
    pub op: &'static str,
    /// 緊接在前的檔案描述子；沒有時是空的。
    pub fd: String,
    /// 整段原文，例如 `2>&1`。
    pub raw: String,
    pub target: Token,
}

impl Simple {
    /// 去掉開頭的 `n` 個字詞。
    pub(super) fn drop_words(&mut self, n: usize) {
        self.words.drain(..n);
        self.written.words.drain(..n);
        for redirect in &mut self.written.redirects {
            redirect.at = redirect.at.saturating_sub(n);
        }
    }
}

#[cfg(test)]
mod tests;
