//! 一個字詞的組成：固定文字與展開，以及各自有沒有加引號。

use crate::bash_script::{ansi, is_mark, Token};

/// 字詞的一段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Piece {
    /// 去掉引號後的文字；有加引號時可能是空的，此時字詞仍然存在。
    Text { text: String, quoted: bool },
    /// 展開的原文，例如 `$x`、`$(pwd)`。
    Expansion { text: String, quoted: bool },
}

#[derive(Default)]
struct Builder(Vec<Piece>);

impl Builder {
    fn text(&mut self, added: &str, quoted: bool) {
        match self.0.last_mut() {
            Some(Piece::Text { text, quoted: before }) if *before == quoted => text.push_str(added),
            _ => self.0.push(Piece::Text { text: added.to_string(), quoted }),
        }
    }
}

/// 從原文依序取出各段。
pub(super) fn pieces(token: &Token) -> Vec<Piece> {
    let mut out = Builder::default();
    let mut expansions = token.expansions.iter().filter(|e| !e.is_empty()).peekable();
    let (mut rest, mut double) = (token.raw.as_str(), false);
    // 目前的雙引號內有清單類展開；清單為空時不會留下空字串
    let mut listed = false;
    while let Some(c) = rest.chars().next() {
        let next = expansions.next_if(|e| rest.starts_with(e.as_str())).cloned();
        if let Some(text) = next.or_else(|| is_mark(c).then(|| c.to_string())) {
            rest = &rest[text.len()..];
            listed |= double && is_list(&text);
            out.0.push(Piece::Expansion { text, quoted: double });
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match c {
            '"' => {
                if double && !listed {
                    out.text("", true);
                }
                (double, listed) = (!double, false);
            }
            '\'' if !double => {
                let end = rest.find('\'').unwrap_or(rest.len());
                out.text(&rest[..end], true);
                rest = rest[end..].strip_prefix('\'').unwrap_or_default();
            }
            '$' if !double && rest.starts_with('"') => {}
            '\\' => {
                let (text, left) = rest.split_at(rest.chars().next().map_or(0, char::len_utf8));
                if double && !matches!(text, "$" | "`" | "\"" | "\\" | "\n") {
                    out.text("\\", true);
                }
                out.text(if text == "\n" { "" } else { text }, true);
                rest = left;
            }
            _ => out.text(c.encode_utf8(&mut [0; 4]), double),
        }
    }
    out.0
}

/// 加了雙引號也可能展開成零個字詞：`$@`、`${@:1}`、`${a[@]}`、`${!p@}`。
pub(super) fn is_list(expansion: &str) -> bool {
    let braced = expansion.starts_with("${");
    expansion == "$@"
        || (braced && (expansion.starts_with("${@") || expansion.contains("[@]") || expansion.contains("$@")))
        || (expansion.starts_with("${!") && expansion.ends_with("@}"))
}

/// 一定有內容，或執行的不是變數：算術、`$'…'`、行程替換、`$#`、`$?`、`$$`。
pub(super) fn is_never_empty(expansion: &str) -> bool {
    ["$((", "$'", "<(", ">(", "$#", "$?", "$$", "${#"].iter().any(|start| expansion.starts_with(start))
}

/// 展開後可能整個消失的字詞（FR-153-37）：shell 會丟掉它，執行後面的命令。
pub(super) fn may_vanish(token: &Token) -> bool {
    // 多數字詞以一般文字開頭，不必拆開
    if token.raw.is_empty() || token.raw.starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '/' | '.' | '_')) {
        return false;
    }
    let mut braces = String::new();
    for piece in pieces(token) {
        match piece {
            Piece::Expansion { text, .. } if is_never_empty(&text) => return false,
            Piece::Expansion { .. } => {}
            Piece::Text { quoted: true, .. } => return false,
            Piece::Text { text, .. } => braces.push_str(&text),
        }
    }
    has_only_empty_items(&braces)
}

/// 只由 `{,}` 組成；空字串也算。
fn has_only_empty_items(text: &str) -> bool {
    let mut open: Vec<bool> = Vec::new();
    let valid = text.chars().all(|c| match c {
        '{' => {
            open.push(false);
            true
        }
        ',' => open.last_mut().is_some_and(|split| {
            *split = true;
            true
        }),
        '}' => open.pop() == Some(true),
        _ => false,
    });
    valid && open.is_empty()
}

/// `$x`、`${x}` 的名稱。
pub(super) fn variable(expansion: &str) -> Option<&str> {
    let name = expansion.strip_prefix('$')?;
    let name = name.strip_prefix('{').and_then(|n| n.strip_suffix('}')).unwrap_or(name);
    (is_name(name) || matches!(name, "@" | "*") || (!name.is_empty() && name.chars().all(|c| c.is_ascii_digit()))).then_some(name)
}

pub(crate) fn is_name(text: &str) -> bool {
    !text.starts_with(|c: char| c.is_ascii_digit()) && !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// 去掉引號後的文字，以及是否含看不出內容的展開（保留原文）；`$'…'` 換成實際字元。
pub(in crate::permission_rules::bash) fn contents(token: &Token) -> (String, bool) {
    let (mut out, mut unknown) = (String::new(), false);
    for piece in pieces(token) {
        match piece {
            Piece::Text { text, .. } => out.push_str(&text),
            Piece::Expansion { text, .. } => match ansi(&text) {
                Some(fixed) => out.push_str(&fixed),
                None => {
                    unknown = true;
                    out.push_str(&text);
                }
            },
        }
    }
    (out, unknown)
}
