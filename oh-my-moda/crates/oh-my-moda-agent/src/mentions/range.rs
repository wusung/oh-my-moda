//! 引用結尾的行範圍：`#L2` 與 `#L2-3`。

/// 行號從 1 起算，頭尾都包含。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lines {
    pub first: usize,
    pub last: usize,
}

/// 分開路徑與行範圍。範圍無效時整段都是路徑。
pub(super) fn split(name: &str) -> (&str, Option<Lines>) {
    let parts = name.rsplit_once("#L").filter(|(path, _)| !path.is_empty());
    match parts.and_then(|(path, range)| Some((path, parse(range)?))) {
        Some((path, lines)) => (path, Some(lines)),
        None => (name, None),
    }
}

fn parse(range: &str) -> Option<Lines> {
    let (first, last) = range.split_once('-').unwrap_or((range, range));
    let lines = Lines { first: number(first)?, last: number(last)? };
    (lines.first <= lines.last).then_some(lines)
}

fn number(text: &str) -> Option<usize> {
    let digits = text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|n| digits && *n > 0)
}
