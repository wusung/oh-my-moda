//! 規則檔 `paths` 的比對（REQ-182 FR-182-05）：gitignore 寫法，與權限規則共用同一套線性時間比對。

use super::matcher::{names, Anchor, PathPattern};
use std::borrow::Cow;
use std::path::Path;

/// 一組樣式；較後面的優先，`!` 開頭表示排除。
#[derive(Debug, Clone, Default)]
pub struct Globs(Vec<(bool, PathPattern)>);

impl Globs {
    /// 無法解析的樣式不匹配任何檔案，其他樣式照常。
    pub fn new<'a>(patterns: impl IntoIterator<Item = &'a str>) -> Self {
        Self(patterns.into_iter().filter_map(parse).collect())
    }

    /// `relative` 是檔案相對於起點的路徑。
    pub fn matches(&self, relative: &Path) -> bool {
        let names = names(relative);
        // 上層目錄符合後，`!` 不能再單獨排除其中的檔案（gitignore 規則）。
        (1..names.len()).any(|depth| self.last_match(&names[..depth], true)) || self.last_match(&names, false)
    }

    fn last_match(&self, names: &[Cow<str>], is_dir: bool) -> bool {
        let last = self.0.iter().rev().find(|(_, pattern)| pattern.matches_relative(names, is_dir));
        !names.is_empty() && last.is_some_and(|(included, _)| *included)
    }
}

fn parse(pattern: &str) -> Option<(bool, PathPattern)> {
    let (included, pattern) = match pattern.strip_prefix('!') {
        Some(rest) => (false, rest),
        None => (true, pattern),
    };
    // Claude Code 中含 `.`、`..` 的樣式不匹配任何檔案。
    if pattern.trim_matches('/').is_empty() || pattern.split('/').any(|name| matches!(name, "." | "..")) {
        return None;
    }
    let anchor = if pattern.starts_with('/') { Anchor::Filesystem } else { Anchor::Roots };
    Some((included, PathPattern::new(anchor, pattern)?))
}

#[cfg(test)]
mod tests;
