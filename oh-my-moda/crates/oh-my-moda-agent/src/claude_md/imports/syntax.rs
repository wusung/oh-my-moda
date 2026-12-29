//! 找出指示檔中的 `@路徑`（REQ-312 FR-312-02）。
//!
//! 以 Markdown 語法樹取得一般文字，程式碼、HTML 與連結網址因此不會被當成匯入。
//! 比對用原文而不是解析後的文字，才看得到 `\@` 的反斜線。

use markdown::mdast::Node;
use markdown::{Constructs, ParseOptions};

/// 句尾標點，不算路徑的一部分。
const TRAILING: [char; 7] = ['.', ',', ';', ':', '!', '?', ')'];
/// 語法樹以遞迴走訪與釋放；專案的檔案可能有極深的巢狀，另開大堆疊的執行緒才不會溢位。
const STACK_BYTES: usize = 256 << 20;

/// 依出現順序列出匯入的路徑（已去掉跳脫的反斜線、`#` 之後與句尾標點）。檔案不一定存在。
pub fn find(source: &str) -> Vec<String> {
    if !source.contains('@') {
        return Vec::new();
    }
    std::thread::scope(|scope| {
        let parse = std::thread::Builder::new().stack_size(STACK_BYTES).spawn_scoped(scope, || parse(source));
        parse.ok().and_then(|thread| thread.join().ok()).unwrap_or_default()
    })
}

fn parse(source: &str) -> Vec<String> {
    let constructs = Constructs { frontmatter: true, gfm_table: true, ..Constructs::default() };
    let options = ParseOptions { constructs, ..ParseOptions::default() };
    let mut found = Vec::new();
    if let Ok(tree) = markdown::to_mdast(source, &options) {
        visit(&tree, source, &mut found);
    }
    found
}

fn visit(node: &Node, source: &str, found: &mut Vec<String>) {
    if let Node::Text(text) = node {
        let Some(span) = &text.position else { return };
        let (before, rest) = source.split_at(span.start.offset);
        // 節點從跳脫字元之後開始時，前面的反斜線在節點之外。
        scan(&rest[..span.end.offset - span.start.offset], !before.ends_with('\\'), found);
    }
    for child in node.children().into_iter().flatten() {
        visit(child, source, found);
    }
}

/// `boundary`：這段文字的開頭可以是匯入。其他位置的 `@` 前面必須是空白。
fn scan(text: &str, mut boundary: bool, found: &mut Vec<String>) {
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if boundary && c == '@' {
            let (path, after) = take(rest);
            found.extend(clean(&path));
            rest = after;
        }
        boundary = c.is_whitespace();
    }
}

/// 取到空白或反斜線為止；`\ ` 是路徑中的空白。
fn take(text: &str) -> (String, &str) {
    let mut path = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("\\ ") {
            path.push(' ');
            rest = after;
        } else if c.is_whitespace() || c == '\\' {
            break;
        } else {
            path.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    (path, rest)
}

fn clean(path: &str) -> Option<String> {
    let path = path.split('#').next().unwrap_or_default().trim_end_matches(TRAILING);
    (!path.is_empty() && !path.starts_with(['@', '"'])).then(|| path.to_string())
}

#[cfg(test)]
mod tests;
