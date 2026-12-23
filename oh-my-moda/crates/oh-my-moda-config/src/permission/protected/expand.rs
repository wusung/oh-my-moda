//! 字詞在 shell 中會展開成哪些路徑：大括號、`~` 與萬用字元。

use std::path::{Path, PathBuf};

use super::wrapper::is_assignment;
use crate::bash_script::{Ch, ShellWord, UNKNOWN};

/// 一個字詞最多展開成幾個路徑；超過時由呼叫端從嚴處理。
const MAX_PATHS: usize = 20_000;
const MAX_WORDS: usize = 256;

/// 大括號展開（`sh` 為 bash 時有效）。`{a..z}` 或數量過多時整個字詞視為未知。
pub(crate) fn braces(word: &ShellWord) -> Vec<ShellWord> {
    known_braces(word).unwrap_or_else(|| vec![ShellWord(vec![Ch::new(UNKNOWN, true)])])
}

/// 同 [`braces`]；結果未知時回傳 `None`。順序與 shell 相反。
fn known_braces(word: &ShellWord) -> Option<Vec<ShellWord>> {
    let (mut todo, mut out) = (vec![word.clone()], Vec::new());
    while let Some(word) = todo.pop() {
        if todo.len() + out.len() > MAX_WORDS {
            return None;
        }
        match first_brace(&word.0) {
            None => out.push(word),
            Some((open, close, commas)) if commas.is_empty() => {
                let inner: String = word.0[open + 1..close].iter().map(|c| c.c).collect();
                if inner.contains("..") {
                    return None;
                }
                out.push(word); // `{x}` 是一般文字
            }
            Some((open, close, commas)) => {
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
        let known = if leading || out.words.len() >= MAX_WORDS { Some(vec![word.clone()]) } else { known_braces(word) };
        match known {
            Some(all) => out.words.extend(all.into_iter().rev().filter(|w| !w.0.is_empty())),
            None => {
                out.unknown.push(out.words.len());
                out.words.push(ShellWord(vec![Ch::new(UNKNOWN, true)]));
            }
        }
    }
    Some(out)
}

/// 第一組會展開的大括號：（`{` 位置, `}` 位置, 最外層逗號位置）；都不展開時回第一組序列寫法。
fn first_brace(chars: &[Ch]) -> Option<(usize, usize, Vec<usize>)> {
    for open in (0..chars.len()).filter(|i| chars[*i] == Ch::new('{', true)) {
        let (mut depth, mut commas) = (0, Vec::new());
        for (i, ch) in chars.iter().enumerate().skip(open).filter(|(_, ch)| ch.bare) {
            match ch.c {
                '{' => depth += 1,
                ',' if depth == 1 => commas.push(i),
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let sequence = chars[open..i].windows(2).any(|w| w[0].c == '.' && w[1].c == '.');
                        if !commas.is_empty() || sequence {
                            return Some((open, i, commas));
                        }
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    None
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
pub(super) fn globs(word: &ShellWord, dir: &Path) -> Option<Vec<PathBuf>> {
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
