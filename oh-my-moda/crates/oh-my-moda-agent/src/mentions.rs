//! SA-329（REQ-301 FR-301-01、02、08、13）：找出訊息中的 `@路徑` 引用。
//! 這裡只解析文字；讀檔、權限與附上內容由呼叫端負責。

pub mod access;
pub mod collect;
pub mod content;
pub mod memory;
mod range;

pub use range::Lines;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// 一則訊息最多處理的引用數。
pub const MAX_MENTIONS: usize = 100;

const QUOTE: char = 34u8 as char;
/// 句子的標點，寫在路徑結尾時不算路徑。
const TRAILING: [char; 6] = [',', '.', ';', ':', '!', '?'];

/// 一個引用：絕對路徑，以及要附上的行範圍。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mention {
    pub path: PathBuf,
    pub lines: Option<Lines>,
}

/// `kept` 依出現順序，最多 `MAX_MENTIONS` 個；`total` 是去重後的總數。
#[derive(Debug)]
pub struct Mentions {
    pub kept: Vec<Mention>,
    pub total: usize,
}

/// 相對路徑與 `~/` 的起點。
pub struct Places<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
}

/// 找出 `text` 中的引用。不存在的檔案也會列出，並計入上限。
pub fn find(text: &str, places: &Places) -> Mentions {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for written in scan(text) {
        let room = kept.len() < MAX_MENTIONS;
        let Some(mention) = places.mention(&written, room) else { continue };
        if seen.insert(mention.clone()) && room {
            kept.push(mention);
        }
    }
    Mentions { kept, total: seen.len() }
}

/// 訊息中 `@` 之後的文字，不含引號。
struct Written<'a> {
    name: &'a str,
    quoted: bool,
}

/// `@` 在開頭或空白之後才算引用。
fn scan(text: &str) -> Vec<Written<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    let mut boundary = true;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if boundary && c == '@' {
            let (written, next) = take(rest);
            found.extend(written);
            rest = next;
        }
        boundary = c.is_whitespace();
    }
    found
}

/// 取出 `@` 之後的路徑，以及還沒處理的文字。引號要在同一行內結束。
fn take(after: &str) -> (Option<Written<'_>>, &str) {
    if let Some(inner) = after.strip_prefix(QUOTE) {
        return match inner.split_once(QUOTE) {
            Some((name, next)) if !name.contains(char::is_control) => (Some(Written { name, quoted: true }), next),
            _ => (None, after),
        };
    }
    let end = after.find(char::is_whitespace).unwrap_or(after.len());
    let (name, next) = after.split_at(end);
    (Some(Written { name, quoted: false }), next)
}

/// 截到最後一個 ASCII 英數字元或 `_` 為止；沒有時傳回空字串。
fn ascii_end(name: &str) -> &str {
    name.char_indices()
        .rev()
        .find(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
        .map_or("", |(i, c)| &name[..i + c.len_utf8()])
}

impl Places<'_> {
    /// 未加引號時依序試三種寫法，採用第一個存在的：完整名稱、去掉結尾半形標點、截到最後一個 ASCII 英數或 `_`。
    /// 都不存在時用第二種。`look` 為否時不查檔案系統，直接用第二種。引號內的名稱不改。
    fn mention(&self, written: &Written, look: bool) -> Option<Mention> {
        let name = written.name;
        let trimmed = name.trim_end_matches(TRAILING);
        let chosen = if written.quoted {
            name
        } else {
            [name, trimmed, ascii_end(name)]
                .into_iter()
                .find(|candidate| look && self.exists(candidate))
                .unwrap_or(trimmed)
        };
        let (path, lines) = range::split(chosen);
        (!path.is_empty()).then(|| Mention { path: self.resolve(path), lines })
    }

    /// 候選名稱（去掉 `#L` 行範圍後）指向的路徑存在。
    fn exists(&self, candidate: &str) -> bool {
        let (path, _) = range::split(candidate);
        !path.is_empty() && self.resolve(path).exists()
    }

    /// 轉成絕對路徑，並去掉多餘的 `./` 與結尾的 `/`；`..` 保留，因為上一層可能是連結。
    fn resolve(&self, name: &str) -> PathBuf {
        let full = match (self.home, name.strip_prefix('~')) {
            (Some(home), Some("")) => home.to_path_buf(),
            (Some(home), Some(tail)) if tail.starts_with('/') => home.join(tail.trim_start_matches('/')),
            _ => self.cwd.join(name),
        };
        full.components().collect()
    }
}

#[cfg(test)]
mod tests;
