//! `${VAR}`、`${VAR:-default}` 的語法（FR-299-02）。
//!
//! 變數名稱為 `[A-Za-z_][A-Za-z0-9_]*`；預設值到第一個 `}` 為止。不符合語法的文字原樣保留。

/// 一個變數引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Reference<'a> {
    /// 含 `${` 與 `}` 的原文。
    pub raw: &'a str,
    pub name: &'a str,
    pub default: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Segment<'a> {
    Text(&'a str),
    Var(Reference<'a>),
}

pub(super) fn parse(s: &str) -> Vec<Segment<'_>> {
    let mut out = Vec::new();
    let (mut text, mut at) = (0, 0);
    while let Some(found) = s[at..].find("${") {
        let start = at + found;
        let Some(var) = reference(&s[start..]) else {
            at = start + 2;
            continue;
        };
        if start > text {
            out.push(Segment::Text(&s[text..start]));
        }
        at = start + var.raw.len();
        text = at;
        out.push(Segment::Var(var));
    }
    if text < s.len() {
        out.push(Segment::Text(&s[text..]));
    }
    out
}

/// 解析開頭的引用；`s` 以 `${` 開頭。
fn reference(s: &str) -> Option<Reference<'_>> {
    let end = s.find('}')?;
    let inner = &s[2..end];
    let (name, default) = match inner.split_once(":-") {
        Some((name, default)) => (name, Some(default)),
        None => (inner, None),
    };
    is_name(name).then_some(Reference { raw: &s[..=end], name, default })
}

fn is_name(name: &str) -> bool {
    !name.starts_with(|c: char| c.is_ascii_digit())
        && !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// 顯示用：`${VAR:-default}` 只留 `${VAR}`，預設值可能含機密（FR-299-08）。
pub fn without_defaults(s: &str) -> String {
    parse(s)
        .into_iter()
        .map(|segment| match segment {
            Segment::Text(text) => text.to_string(),
            Segment::Var(var) => format!("${{{}}}", var.name),
        })
        .collect()
}
