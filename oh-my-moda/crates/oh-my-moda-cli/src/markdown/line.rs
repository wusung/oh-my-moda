//! 單行的區塊語法判定（純函式）。

use std::borrow::Cow;

/// 開頭的空白佔幾欄。
pub(super) fn indent(line: &str) -> usize {
    let mut col = 0;
    for b in line.bytes() {
        match b {
            b' ' => col += 1,
            b'\t' => col = (col / 4 + 1) * 4,
            _ => break,
        }
    }
    col
}

/// 移除開頭最多 `cols` 欄的空白；Tab 只用掉一部分時，剩下的補成空白。
pub(super) fn strip_indent(line: &str, cols: usize) -> Cow<'_, str> {
    let mut col = 0;
    for (i, b) in line.bytes().enumerate() {
        if col == cols {
            return Cow::Borrowed(&line[i..]);
        }
        match b {
            b' ' => col += 1,
            b'\t' => {
                let next = (col / 4 + 1) * 4;
                if next > cols {
                    return Cow::Owned(" ".repeat(next - cols) + &line[i + 1..]);
                }
                col = next;
            }
            _ => return Cow::Borrowed(&line[i..]),
        }
    }
    Cow::Borrowed("")
}

/// 把開頭的空白與 Tab 換成同寬的空白；`line` 從第 `start` 欄開始。
pub(super) fn expand_indent(line: &str, start: usize) -> Cow<'_, str> {
    let text = trim_start(line);
    let blanks = &line.as_bytes()[..line.len() - text.len()];
    if !blanks.contains(&b'\t') {
        return Cow::Borrowed(line);
    }
    let col = blanks.iter().fold(start, |col, b| if *b == b'\t' { (col / 4 + 1) * 4 } else { col + 1 });
    Cow::Owned(" ".repeat(col - start) + text)
}

/// 去掉開頭的空白與 Tab。全形空白等其他空白是內容。
pub(super) fn trim_start(line: &str) -> &str {
    &line[line.bytes().position(|b| b != b' ' && b != b'\t').unwrap_or(line.len())..]
}

/// 去掉前後的空白與 Tab。
pub(super) fn trim(line: &str) -> &str {
    let line = trim_start(line);
    &line[..line.bytes().rposition(|b| b != b' ' && b != b'\t').map_or(0, |i| i + 1)]
}

/// 去掉結尾的空白與 Tab。
pub(super) fn trim_end(line: &str) -> &str {
    line.trim_end_matches([' ', '\t'])
}

pub(super) fn is_blank(line: &str) -> bool {
    line.bytes().all(|b| b == b' ' || b == b'\t')
}

/// `# 標題`：回傳層級與內容。沒有內容的標題不算（原樣顯示）。
pub(super) fn heading(text: &str) -> Option<(usize, &str)> {
    let body = text.trim_start_matches('#');
    let level = text.len() - body.len();
    if !(1..=6).contains(&level) || !body.starts_with([' ', '\t']) {
        return None;
    }
    let body = body.trim();
    let open = body.trim_end_matches('#');
    // 結尾的 `#` 前面要有空白才是標題的關閉符號。
    let body = if open.ends_with([' ', '\t']) { open.trim_end() } else { body };
    (!body.is_empty() && !open.is_empty()).then_some((level, body))
}

/// 段落下方的 `===`、`---`。
pub(super) fn setext(text: &str) -> Option<usize> {
    let text = text.trim_end();
    let all = |c: char| !text.is_empty() && text.chars().all(|x| x == c);
    if all('=') {
        Some(1)
    } else {
        all('-').then_some(2)
    }
}

pub(super) fn is_rule(text: &str) -> bool {
    let mut marks = text.chars().filter(|c| !matches!(c, ' ' | '\t'));
    let Some(first @ ('-' | '*' | '_')) = marks.next() else { return false };
    let mut count = 1;
    marks.all(|c| {
        count += 1;
        c == first
    }) && count >= 3
}

/// 程式碼區塊的圍欄。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fence {
    pub marker: char,
    pub len: usize,
    /// 圍欄後面有語言名稱。
    pub language: bool,
}

pub(super) fn fence(text: &str) -> Option<Fence> {
    let marker = text.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let info = text.trim_start_matches(marker);
    let len = text.len() - info.len();
    if len < 3 || (marker == '`' && info.contains('`')) {
        return None;
    }
    Some(Fence { marker, len, language: !info.trim().is_empty() })
}

pub(super) fn closes_fence(text: &str, open: &Fence) -> bool {
    fence(text).is_some_and(|f| f.marker == open.marker && f.len >= open.len && !f.language)
}

/// 清單項目的符號。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ListMarker {
    /// `-`、`*`、`+`、`.` 或 `)`；不同就是另一個清單。
    pub kind: char,
    /// 有編號的清單的號碼。
    pub number: Option<u64>,
    /// 符號本身的長度。
    pub len: usize,
}

pub(super) fn list_marker(text: &str) -> Option<ListMarker> {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let kind = text[digits..].chars().next()?;
    let number = match (digits, kind) {
        (0, '-' | '*' | '+') => None,
        (1..=9, '.' | ')') => Some(text[..digits].parse().ok()?),
        _ => return None,
    };
    let len = digits + 1;
    text[len..].chars().next().is_none_or(|c| c == ' ' || c == '\t').then_some(ListMarker { kind, number, len })
}

/// 開始 HTML 區塊的標籤；到空白行為止整段原樣顯示。
const HTML_BLOCKS: [&str; 36] = [
    "address", "article", "aside", "blockquote", "body", "center", "dd", "details", "dialog", "div", "dl", "dt",
    "fieldset", "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hr", "html",
    "li", "main", "nav", "ol", "p", "pre", "section", "summary", "table", "ul",
];

pub(super) fn starts_html(text: &str) -> bool {
    let Some(tag) = text.strip_prefix('<') else { return false };
    if tag.starts_with("!--") {
        return true;
    }
    let tag = tag.strip_prefix('/').unwrap_or(tag);
    let end = tag.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(tag.len());
    let closed = tag[end..].chars().next().is_none_or(|c| matches!(c, ' ' | '\t' | '>' | '/'));
    closed && HTML_BLOCKS.iter().any(|name| name.eq_ignore_ascii_case(&tag[..end]))
}
