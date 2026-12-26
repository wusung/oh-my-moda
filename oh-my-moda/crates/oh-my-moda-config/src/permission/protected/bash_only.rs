//! 只有 bash 才有的寫法（D-194）：`${ 命令; }`、`$'…'`、指令名稱的大括號展開。
//!
//! 解析器把後兩者當成看不出內容的展開或一般文字；這裡從 [`Token`] 的原文取得內容。

use std::borrow::Cow;

use super::expand::{listed, MAX_ADDED};
use super::wrapper::{unwrap, Unwrapped};
use crate::bash_script::{ansi, is_brace_substitution, is_mark, Ch, Heading, ShellWord, Simple, Token, UNKNOWN};

/// 是否含 `${ 命令; }`：其中的命令在目前的 shell 執行，會改變目錄與變數。
pub(super) fn substitutes_in_place(cmd: &Simple) -> bool {
    let heading = match &cmd.written.heading {
        Some(Heading::For(words) | Heading::Select(words) | Heading::Case(words)) => words.as_slice(),
        _ => &[],
    };
    let mut tokens = cmd.written.words.iter().chain(heading).chain(cmd.written.redirects.iter().map(|r| &r.target));
    tokens.any(|token| token.raw.match_indices("${").any(|(at, _)| is_brace_substitution(&token.raw[at..])))
}

/// 找指令名稱用的字詞：名稱是 `$'rm'` 或 `{rm,-rf,/}` 時展開。引數維持原樣，由判定端處理。
/// 展開後太長時回 `None`。
pub(super) fn command_words(cmd: &Simple) -> Option<Cow<'_, [ShellWord]>> {
    let Unwrapped::Command { name, args, .. } = unwrap(&cmd.words) else { return Some(Cow::Borrowed(&cmd.words)) };
    if !name.contains(['}', UNKNOWN]) {
        return Some(Cow::Borrowed(&cmd.words));
    }
    let at = cmd.words.len() - args.len() - 1;
    let mut words = cmd.words.clone();
    if let Some(token) = cmd.written.words.get(at) {
        words[at] = decoded(&words[at], token);
    }
    in_order(&words).map(Cow::Owned)
}

/// 找腳本用的字詞：每個 `$'…'` 與大括號都展開（`sh -c $'…'`、`{sh,-c,'…'}`）。
/// 展開後太長時回 `None`。
pub(super) fn script_words(cmd: &Simple) -> Option<Vec<ShellWord>> {
    in_order(&decoded_words(cmd))
}

/// 每個 `$'…'` 都換成實際字元；不展開大括號。
pub(super) fn decoded_words(cmd: &Simple) -> Vec<ShellWord> {
    cmd.words.iter().enumerate().map(|(i, word)| cmd.written.words.get(i).map_or_else(|| word.clone(), |token| decoded(word, token))).collect()
}

/// 大括號展開後的字詞，依 shell 的順序；整個命令增加的長度超過 [`MAX_ADDED`] 時回 `None`。
fn in_order(words: &[ShellWord]) -> Option<Vec<ShellWord>> {
    let (mut out, mut left) = (Vec::with_capacity(words.len()), MAX_ADDED);
    for word in words {
        let items = listed(word)?;
        let len: usize = items.iter().map(|item| item.0.len() + 1).sum();
        left = left.checked_sub(len.saturating_sub(word.0.len() + 1))?;
        out.extend(items.into_iter().rev()); // `listed` 從最後一個開始列出
    }
    Some(out)
}

/// 把 `$'…'` 換成實際字元。
pub(super) fn decoded(word: &ShellWord, token: &Token) -> ShellWord {
    if !word.0.iter().any(|ch| ch.c == UNKNOWN && ch.source.is_none()) {
        return word.clone();
    }
    // 第 n 個看不出內容的字元對應第 n 段展開
    let mut parts = token.expansions.iter();
    let chars = word.0.iter().flat_map(|ch| {
        let part = if ch.c == UNKNOWN { parts.next() } else { None };
        match part.filter(|_| ch.source.is_none()).and_then(|part| ansi(part)) {
            // 原文中外層看不出內容的部分仍是代號（見 `inline`）
            Some(text) => text.chars().map(|c| Ch::new(if is_mark(c) { UNKNOWN } else { c }, false)).collect(),
            None => vec![ch.clone()],
        }
    });
    ShellWord(chars.collect())
}
