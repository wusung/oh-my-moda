//! 只有 bash 才有的寫法（D-194）：`${ 命令; }`、`$'…'`、指令名稱的大括號展開。
//!
//! 解析器把這些當成看不出內容的展開；這裡從 [`Token`] 的原文取得內容。

use std::borrow::Cow;

use super::expand::{listed, MAX_ADDED};
use super::inline::is_mark;
use super::walk::MAX_DEPTH;
use super::wrapper::{unwrap, Unwrapped};
use crate::bash_script::{parse, Ch, Heading, Item, ShellWord, Simple, Token, UNKNOWN};

/// 一個命令中 `${ 命令; }` 內容的總長度上限；巢狀時同樣的內容會解析多次。
const MAX_CHARS: usize = 50_000;

/// 把 `${ 命令; }`、`${| 命令; }`（bash 5.3）的內容列入命令替換；回傳是否全部看得懂。
pub(super) fn substitute(items: &mut [Item]) -> bool {
    let mut left = MAX_CHARS;
    substitute_within(items, &mut left, 0)
}

/// `depth` 是 `items` 在整個解析結果中的層數。解析器不計 `${ … }` 內的群組，因此另外限制，
/// 走訪、複製與釋放解析結果時才不會用完堆疊。
fn substitute_within(items: &mut [Item], left: &mut usize, depth: usize) -> bool {
    let mut complete = true;
    for item in items {
        match item {
            Item::Command(cmd) => {
                for sub in &mut cmd.subs {
                    complete &= substitute_within(sub, left, depth + 1);
                }
                let found: Vec<String> = bodies(cmd).map(str::to_string).collect();
                if depth >= MAX_DEPTH && !found.is_empty() {
                    return false;
                }
                for body in found {
                    let Some(rest) = left.checked_sub(body.len()) else { return false };
                    *left = rest;
                    let (mut sub, parsed) = parse(&body);
                    complete &= parsed.is_ok() & substitute_within(&mut sub, left, depth + 1);
                    cmd.subs.push(sub);
                }
            }
            Item::Group(inner) => complete &= substitute_within(inner, left, depth + 1),
            Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
        }
    }
    complete
}

/// 是否含 `${ 命令; }`：其中的命令在目前的 shell 執行，會改變目錄與變數。
pub(super) fn substitutes_in_place(cmd: &Simple) -> bool {
    bodies(cmd).next().is_some()
}

/// 各個 `${ 命令; }` 的內容。
fn bodies(cmd: &Simple) -> impl Iterator<Item = &str> {
    let heading = match &cmd.written.heading {
        Some(Heading::For(words) | Heading::Select(words) | Heading::Case(words)) => words.as_slice(),
        _ => &[],
    };
    let tokens = cmd.written.words.iter().chain(heading).chain(cmd.written.redirects.iter().map(|r| &r.target));
    // `$(…)` 內的由解析器找出的命令再處理
    tokens.flat_map(|token| &token.expansions).filter(|e| e.starts_with("${") || e.starts_with("$((")).filter_map(|e| body(e))
}

/// 第一個 `${ 命令; }` 的內容；更內層的在解析內容後處理。
fn body(expansion: &str) -> Option<&str> {
    let starts = |rest: &str| rest.starts_with([' ', '\t', '\n', '|']);
    let at = expansion.match_indices("${").map(|(i, _)| i + 2).find(|i| starts(&expansion[*i..]))?;
    let rest = expansion[at..].trim_start_matches('|');
    Some(rest.rfind('}').map_or(rest, |end| &rest[..end]))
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
fn decoded(word: &ShellWord, token: &Token) -> ShellWord {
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

/// `$'…'` 的內容。
fn ansi(raw: &str) -> Option<String> {
    let mut chars = raw.strip_prefix("$'")?.strip_suffix('\'')?.chars().peekable();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escape = chars.next()?;
        let mut number = |first: Option<u32>, radix: u32, max: usize| {
            let mut value = first;
            for _ in 0..max {
                let Some(digit) = chars.peek().and_then(|c| c.to_digit(radix)) else { break };
                value = Some(value.unwrap_or(0) * radix + digit);
                chars.next();
            }
            value
        };
        let code = match escape {
            'n' => Some(10),
            't' => Some(9),
            'r' => Some(13),
            'a' | 'b' | 'e' | 'E' | 'f' | 'v' => Some(7), // 只要是控制字元，不影響找出命令
            '\\' | '\'' | '"' | '?' => Some(u32::from(escape)),
            'x' => number(None, 16, 2),
            'u' => number(None, 16, 4),
            'U' => number(None, 16, 7),
            '0'..='7' => number(escape.to_digit(8), 8, 2),
            _ => None,
        };
        match code {
            Some(0) => break, // bash 到 NUL 為止
            Some(code) => out.push(char::from_u32(code).unwrap_or('?')),
            None => out.extend(['\\', escape]), // 不認得的跳脫照原樣保留
        }
    }
    Some(out)
}
