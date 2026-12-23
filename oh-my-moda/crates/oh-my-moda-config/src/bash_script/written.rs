//! 命令中的寫法（D-219）：權限規則依文字比對，需要引號、展開與重新導向的原文。

use super::{ShellWord, Simple, UNKNOWN};

/// 一個簡單命令的寫法；開頭的保留字已去掉，與 [`Simple::words`] 同步。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    /// 與 [`Simple::words`] 一一對應。
    pub words: Vec<Token>,
    pub redirects: Vec<Redirect>,
    /// 不是一般命令時的種類。
    pub heading: Option<Heading>,
}

/// 沒有命令名稱、但須與一般命令分辨的部分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heading {
    /// `for` 之後的字詞：變數名稱、`in` 與各個值。
    For(Vec<Token>),
    Select(Vec<Token>),
    Case(Vec<Token>),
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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Token {
    /// 原文，含引號與反斜線。
    pub raw: String,
    /// 去掉引號與反斜線；展開的部分保留原文。
    pub plain: String,
    /// 各段展開的原文，例如 `$HOME`、`$(pwd)`。
    pub expansions: Vec<String>,
}

impl Token {
    pub(super) fn new(raw: String, word: &ShellWord, expansions: Vec<String>) -> Self {
        let mut plain = String::with_capacity(raw.len());
        let mut parts = expansions.iter();
        for ch in &word.0 {
            match ch.c {
                UNKNOWN => plain.push_str(parts.next().map_or("", String::as_str)),
                c => plain.push(c),
            }
        }
        Self { raw, plain, expansions }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
