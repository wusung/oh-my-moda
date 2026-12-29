//! 占位符的辨識：`$ARGUMENTS`、`$N`、具名參數（FR-302-09）與變數（FR-302-08）。

use super::placeholder;

/// 占位符要換成的內容。
#[derive(Clone, Copy)]
pub(super) enum Slot<'a> {
    /// 完整的參數字串。
    All,
    /// 第 N 個參數。
    Index(usize),
    /// 變數的值；不算收到參數。
    Variable(&'a str),
}

/// 展開時可用的名稱。
#[derive(Clone, Copy, Default)]
pub(in crate::tool::skill) struct Names<'a> {
    /// frontmatter `arguments`，依序對應第 N 個參數。
    pub arguments: &'a [String],
    /// `${名稱}` 與它的值。
    pub variables: &'a [(&'static str, String)],
}

/// `s` 以 `$` 開頭；回傳占位符的長度與內容。
pub(super) fn find<'a>(s: &str, names: Names<'a>) -> Option<(usize, Slot<'a>)> {
    if let Some((len, index)) = placeholder(s) {
        return Some((len, index.map_or(Slot::All, Slot::Index)));
    }
    let rest = &s[1..];
    if let Some((name, _)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
        let (_, value) = names.variables.iter().find(|(known, _)| *known == name)?;
        return Some((name.len() + 3, Slot::Variable(value)));
    }
    let ends = |after: &str| !after.starts_with(|c: char| c.is_alphanumeric() || c == '_');
    let matches = |name: &str| !name.is_empty() && rest.strip_prefix(name).is_some_and(ends);
    // 名稱可以含 `-`；`$a-b` 同時符合 `a` 與 `a-b` 時取較長者。
    let (index, name) = names.arguments.iter().enumerate().filter(|(_, n)| matches(n)).max_by_key(|(_, n)| n.len())?;
    Some((1 + name.len(), Slot::Index(index)))
}
