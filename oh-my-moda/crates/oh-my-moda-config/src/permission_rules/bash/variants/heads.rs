//! 找出命令名稱與前綴中，內容不固定的字詞。

use super::definitions::Definitions;
use super::{has_braces, may_change};
use super::pieces::{is_list, is_name, may_vanish, pieces, variable, Piece};
use crate::bash_script::{invocation, is_shell, Invocation, Token};
use crate::permission_rules::bash::prefix::{find_wrapper, skip_options, Skipped};
use crate::permission_rules::bash::segment::{assignment, base_name};

/// 字詞的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// 命令名稱；展開後可能是別的命令，或整個消失。
    Name,
    /// 前綴的選項與引數，或 shell 名稱與腳本之間的字詞。
    Option,
}

/// 呼叫端如何取得 `sh -c` 的腳本內容。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scripts {
    /// 只看原文；腳本中的變數要在這裡代換。
    Written,
    /// 與 `Written` 相同，但只找之後才執行的文字；代換的總量較少，超過時由呼叫端從嚴處理。
    Searched,
    /// 自己會展開腳本。這裡不能再代換：層層相接時，工作量會成倍增加。
    Expanded,
}

/// 相接的 `find -exec find -exec …` 最多看幾層；更深的由判定端從嚴處理。
const MAX_FIND: usize = 8;
const MAX_LAYERS: usize = 16;

/// 從 `from` 開始，第一個可能消失，或內容已知的字詞。
pub(super) fn next_open(words: &[Token], from: usize, defs: &Definitions, scripts: Scripts) -> Option<(usize, Role)> {
    next(words, from, (defs, scripts), 0)
}

fn is_open(word: &Token, defs: &Definitions) -> bool {
    may_vanish(word) || word.expansions.iter().filter_map(|e| variable(e)).any(|name| defs.knows(name))
}

/// 加了引號的 `名稱=值` 只會是一個字詞，不影響執行哪個命令：`env "x=$y" 命令`。
fn is_setting(word: &Token) -> bool {
    let fixed = |p: &Piece| !matches!(p, Piece::Expansion { text, quoted } if !quoted || is_list(text));
    let is_name = |p: &Piece| matches!(p, Piece::Text { text, .. } if text.split_once('=').is_some_and(|(name, _)| is_name(name)));
    word.plain.contains('=') && !has_braces(word) && pieces(word).first().is_some_and(is_name) && pieces(word).iter().all(fixed)
}

fn next(words: &[Token], from: usize, (defs, scripts): (&Definitions, Scripts), depth: usize) -> Option<(usize, Role)> {
    let among = |start: usize, end: usize| {
        (start.max(from)..end.min(words.len())).find(|i| (is_open(&words[*i], defs) || has_braces(&words[*i])) && !is_setting(&words[*i])).map(|i| (i, Role::Option))
    };
    let mut at = 0;
    for _ in 0..MAX_LAYERS {
        at += words[at.min(words.len())..].iter().take_while(|w| assignment(&w.raw).is_some()).count();
        let first = words.get(at)?;
        if at >= from && (is_open(first, defs) || may_change(first) || defs.renamed(&first.plain).next().is_some()) {
            return Some((at, Role::Name));
        }
        let name = base_name(&first.plain);
        let args = &words[at + 1..];
        if let Some(wrapper) = find_wrapper(name) {
            let Skipped::Words(n) = skip_options(wrapper, args) else { return None };
            if let Some(found) = among(at + 1, at + 1 + n) {
                return Some(found);
            }
            at += 1 + n;
            continue;
        }
        if is_shell(name) {
            let texts: Vec<&str> = args.iter().map(|w| w.plain.as_str()).collect();
            let end = match invocation(name, &texts) {
                Invocation::Script(k) if scripts == Scripts::Expanded && !may_vanish(&args[k]) => k,
                Invocation::Script(k) | Invocation::File(k) => k + 1,
                Invocation::Stdin | Invocation::Nothing => args.len(),
            };
            return among(at + 1, at + 1 + end);
        }
        if name != "find" || depth >= MAX_FIND {
            return None;
        }
        return exec_commands(args).into_iter().find_map(|(start, end)| {
            let (start, end) = (at + 1 + start, at + 1 + end);
            next(&words[start..end], from.saturating_sub(start), (defs, scripts), depth + 1).map(|(i, role)| (start + i, role))
        });
    }
    None
}

/// `find` 的引數中，`-exec`、`-execdir`、`-ok`、`-okdir` 執行的命令的範圍。
pub(in crate::permission_rules::bash) fn exec_commands(args: &[Token]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < args.len() {
        at += 1;
        if !matches!(args[at - 1].plain.as_str(), "-exec" | "-execdir" | "-ok" | "-okdir") {
            continue;
        }
        let ends = |i: &usize| args[*i].plain == ";" || (args[*i].plain == "+" && args[*i - 1].plain == "{}");
        let end = (at..args.len()).find(ends).unwrap_or(args.len());
        out.push((at, end));
        at = end;
    }
    out
}
