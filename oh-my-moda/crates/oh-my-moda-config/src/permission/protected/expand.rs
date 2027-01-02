//! 字詞在 shell 中會展開成哪些路徑：大括號、`~` 與萬用字元。

use std::path::{Path, PathBuf};

use super::wrapper::is_assignment;
use crate::bash_script::{Ch, ShellWord, UNKNOWN};

/// 一個字詞最多展開成幾個路徑；超過時由呼叫端從嚴處理。
const MAX_PATHS: usize = 20_000;
const MAX_WORDS: usize = 256;
/// 大括號展開後增加的總長度上限。
pub(super) const MAX_ADDED: usize = 100_000;

/// 大括號展開（`sh` 為 bash 時有效）。`{a..z}` 或內容過多時整個字詞視為未知。
pub(in crate::permission) fn braces(word: &ShellWord) -> Vec<ShellWord> {
    listed(word).unwrap_or_else(unknown)
}

fn unknown() -> Vec<ShellWord> {
    vec![ShellWord(vec![Ch::new(UNKNOWN, true)])]
}

/// 同 [`braces`]；項目太多或總長度太長時回 `None`。
pub(crate) fn listed(word: &ShellWord) -> Option<Vec<ShellWord>> {
    let limit = MAX_ADDED + word.0.len();
    let (mut todo, mut out, mut held) = (vec![word.clone()], Vec::new(), word.0.len());
    while let Some(word) = todo.pop() {
        match first_brace(&word.0) {
            None => out.push(word),
            Some((open, close, commas)) if commas.is_empty() => {
                let inner: String = word.0[open + 1..close].iter().map(|c| c.c).collect();
                if inner.contains("..") {
                    return Some(unknown());
                }
                out.push(word); // `{x}` 是一般文字
            }
            Some((open, close, commas)) => {
                // 複製之前先確認放得下
                let (items, around) = (commas.len() + 1, word.0.len() - (close + 1 - open));
                held = held - word.0.len() + items * around + (close - open - items);
                if todo.len() + out.len() + items > MAX_WORDS + 1 || held > limit {
                    return None;
                }
                let mut start = open + 1;
                for end in commas.into_iter().chain([close]) {
                    todo.push(ShellWord([&word.0[..open], &word.0[start..end], &word.0[close + 1..]].concat()));
                    start = end + 1;
                }
            }
        }
    }
    Some(out)
}

/// 展開整個命令的大括號；shell 會去掉變成空白的字詞。
#[derive(Debug, Default)]
pub(crate) struct Expanded {
    pub words: Vec<ShellWord>,
    /// `words` 中結果未知的位置。
    pub unknown: Vec<usize>,
}

/// bash 展開大括號之後的字詞：`{touch,x}` 會執行 `touch x`。沒有大括號展開時回傳 `None`。
pub(crate) fn expanded(words: &[ShellWord]) -> Option<Expanded> {
    const MAX_WORDS: usize = 1_000;
    if !words.iter().any(|w| first_brace(&w.0).is_some()) {
        return None;
    }
    let mut out = Expanded::default();
    let mut leading = true;
    for word in words {
        leading &= is_assignment(word);
        // 變數指定不展開；太多時後面的字詞也不再展開，命令名稱在最前面
        let known = if leading || out.words.len() >= MAX_WORDS { Some(vec![word.clone()]) } else { listed(word) };
        let sequence = |all: &Vec<ShellWord>| !word.is_unknown() && all.iter().any(ShellWord::is_unknown);
        match known.filter(|all| !sequence(all)) {
            Some(all) => out.words.extend(all.into_iter().rev().filter(|w| !w.0.is_empty())),
            None => {
                out.unknown.push(out.words.len());
                out.words.extend(unknown());
            }
        }
    }
    Some(out)
}

/// 第一組會展開的大括號：（`{` 位置, `}` 位置, 最外層逗號位置）；都不展開時回第一組序列寫法。
fn first_brace(chars: &[Ch]) -> Option<(usize, usize, Vec<usize>)> {
    let mut open: Vec<(usize, Vec<usize>)> = Vec::new();
    let (mut first, mut dots) = (None::<(usize, usize, Vec<usize>)>, 0);
    for (i, ch) in chars.iter().enumerate() {
        if ch.c == '.' && i > 0 && chars[i - 1].c == '.' {
            dots = i;
        }
        match ch.c {
            '{' if ch.bare => open.push((i, Vec::new())),
            ',' if ch.bare => {
                if let Some((_, commas)) = open.last_mut() {
                    commas.push(i);
                }
            }
            '}' if ch.bare => {
                let Some((at, commas)) = open.pop() else { continue };
                if (!commas.is_empty() || dots > at) && first.as_ref().is_none_or(|(before, ..)| at < *before) {
                    first = Some((at, i, commas));
                }
                // 更前面的 `{` 都已經成對
                if open.is_empty() && first.is_some() {
                    break;
                }
            }
            _ => {}
        }
    }
    first
}

/// 展開開頭的 `~`、`~/`；家目錄未知或 `~user` 等寫法變成未知內容。
pub(in crate::permission) fn tilde(word: &ShellWord, home: Option<&Path>) -> ShellWord {
    if word.0.first() != Some(&Ch::new('~', true)) {
        return word.clone();
    }
    let end = word.0.iter().position(|c| c.c == '/').unwrap_or(word.0.len());
    let home = home.filter(|_| end == 1).and_then(Path::to_str);
    let prefix = home.map_or(vec![UNKNOWN], |h| h.trim_end_matches('/').chars().collect());
    let mut out: Vec<Ch> = prefix.into_iter().map(|c| Ch::new(c, false)).collect();
    out.extend_from_slice(&word.0[end..]);
    if out.is_empty() {
        out.push(Ch::new('/', false)); // HOME=/
    }
    ShellWord(out)
}

/// 以 `/` 切開的各層；連續的斜線視為一個。
pub(super) fn components(word: &ShellWord) -> Vec<ShellWord> {
    word.0.split(|c| c.c == '/').filter(|p| !p.is_empty()).map(|p| ShellWord(p.to_vec())).collect()
}

/// 萬用字元展開後的路徑（相對路徑接在 `dir` 後）。沒有符合的項目時 shell 保留原文，
/// 所以也保留原文。數量過多時回 `None`。
pub(in crate::permission) fn globs(word: &ShellWord, dir: &Path) -> Option<Vec<PathBuf>> {
    let literal = dir.join(word.text());
    if !word.is_wild() {
        return Some(vec![literal]);
    }
    let root = if word.0[0].c == '/' { PathBuf::from("/") } else { dir.to_path_buf() };
    let mut paths = vec![root];
    for part in components(word) {
        if !part.is_wild() {
            paths.iter_mut().for_each(|p| p.push(part.text()));
            continue;
        }
        let mut next = Vec::new();
        for base in &paths {
            let names = std::fs::read_dir(base).into_iter().flatten().flatten().map(|e| e.file_name());
            for name in names.chain(["..".into()]) {
                if name.to_str().is_none_or(|n| matches(&part.0, n)) {
                    next.push(base.join(name));
                }
            }
            if next.len() > MAX_PATHS {
                return None;
            }
        }
        paths = next;
    }
    if paths.is_empty() {
        paths.push(literal);
    }
    Some(paths)
}

/// 一層名稱的萬用字元比對。`[…]` 視為任意一個字元（從嚴）；`.` 開頭的名稱要明寫 `.`。
pub(super) fn matches(pattern: &[Ch], name: &str) -> bool {
    if name.starts_with('.') && pattern.first().map(|c| c.c) != Some('.') {
        return false;
    }
    let name: Vec<char> = name.chars().collect();
    // reach[i]：目前的樣式可以比對到 name 的前 i 個字元
    let mut reach = vec![false; name.len() + 1];
    reach[0] = true;
    let mut rest = pattern;
    while let Some((first, tail)) = rest.split_first() {
        rest = tail;
        if first.bare && first.c == '*' {
            let from = reach.iter().position(|r| *r).unwrap_or(reach.len());
            reach.iter_mut().skip(from).for_each(|r| *r = true);
            continue;
        }
        let mut any = first.bare && first.c == '?';
        if first.bare && first.c == '[' {
            // `[]x]`、`[!]x]` 的第一個 `]` 是一般字元
            let skip = 1 + usize::from(matches!(tail.first(), Some(Ch { c: '!' | '^', .. })));
            if let Some(end) = tail.iter().skip(skip).position(|c| c.c == ']') {
                rest = &tail[skip + end + 1..];
                any = true;
            }
        }
        for i in (0..name.len()).rev() {
            reach[i + 1] = reach[i] && (any || name[i].eq_ignore_ascii_case(&first.c));
        }
        reach[0] = false;
    }
    reach[name.len()]
}

/// 除了 `.` 與萬用字元外沒有固定文字，例如 `*`、`.*`、`.??*`、`.[!.]*`。
pub(super) fn matches_everything(part: &ShellWord) -> bool {
    let mut in_set = false;
    part.is_wild()
        && part.0.iter().all(|ch| {
            let fixed = !in_set && !(ch.bare && matches!(ch.c, '*' | '?' | '[')) && ch.c != '.';
            in_set = if in_set { ch.c != ']' } else { ch.bare && ch.c == '[' };
            !fixed
        })
}
