//! SemVer 2.0.0 版本比較（FR-072-07）：預發布版低於正式版、忽略 build metadata、容許開頭一個 `v`。

use std::cmp::Ordering;

/// 解析後的版本。數字識別碼保留原字串（無前導零），比較時不受整數上限影響。
#[derive(Debug)]
struct Version<'a> {
    core: [&'a str; 3],
    pre: Vec<&'a str>,
}

/// `a < b` 依 SemVer 優先序；任一版號不合 SemVer 時回傳錯誤說明。
pub(super) fn version_lt(a: &str, b: &str) -> Result<bool, String> {
    Ok(compare(&parse(a)?, &parse(b)?) == Ordering::Less)
}

fn parse(input: &str) -> Result<Version<'_>, String> {
    parse_parts(input).ok_or_else(|| format!("「{input}」不是有效的 SemVer 版號"))
}

fn parse_parts(input: &str) -> Option<Version<'_>> {
    let (rest, build) = split_optional(input.strip_prefix('v').unwrap_or(input), '+');
    if let Some(build) = build {
        build.split('.').all(is_identifier).then_some(())?;
    }
    let (core, pre) = split_optional(rest, '-');
    let core: Vec<&str> = core.split('.').collect();
    let core: [&str; 3] = core.try_into().ok()?;
    core.iter().all(|s| is_numeric(s) && !has_leading_zero(s)).then_some(())?;
    let pre: Vec<&str> = pre.map(|p| p.split('.').collect()).unwrap_or_default();
    pre.iter().all(|s| is_identifier(s) && !(is_numeric(s) && has_leading_zero(s))).then_some(())?;
    Some(Version { core, pre })
}

fn split_optional(s: &str, sep: char) -> (&str, Option<&str>) {
    match s.split_once(sep) {
        Some((head, tail)) => (head, Some(tail)),
        None => (s, None),
    }
}

fn is_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn is_numeric(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn has_leading_zero(s: &str) -> bool {
    s.len() > 1 && s.starts_with('0')
}

fn compare(a: &Version, b: &Version) -> Ordering {
    let core = a.core.iter().zip(&b.core).map(|(x, y)| compare_numeric(x, y)).find(|o| o.is_ne());
    core.unwrap_or_else(|| match (a.pre.is_empty(), b.pre.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let pre = a.pre.iter().zip(&b.pre).map(|(x, y)| compare_identifier(x, y)).find(|o| o.is_ne());
            pre.unwrap_or_else(|| a.pre.len().cmp(&b.pre.len()))
        }
    })
}

/// 無前導零的十進位字串：位數多者大，位數相同時字典序即數值序。
fn compare_numeric(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// 數字識別碼按數值比較，且低於含字母的識別碼；其餘按 ASCII 順序。
fn compare_identifier(a: &str, b: &str) -> Ordering {
    match (is_numeric(a), is_numeric(b)) {
        (true, true) => compare_numeric(a, b),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

#[cfg(test)]
mod tests;
