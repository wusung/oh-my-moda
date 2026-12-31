//! 核准提示的文字：使用者核准之前，看得到這次呼叫真正會做的事（REQ-307／D-184）。
//!
//! 有固定底部區時以選單詢問（`dialog`）；其他情況在這裡組成文字詢問（REQ-316 FR-316-27）。
//!
//! 縮排代表文字的來源，值因此無法冒充另一個參數、提示行或問題行：
//! - 行首：標題、提示行、問題行；
//! - 2 格：省略行；
//! - 4 格：`鍵: 值`、`About:`；
//! - 6 格：值、說明的續行（含折行）。
//!
//! `write`、`edit` 的內容從 4 格的行號開始，見 `file_change`。
//!
//! 只送到終端。拒絕訊息、stderr 與 log 使用 `classifier::tool_description`，不含參數值（FR-307-12）。

mod body;
pub(crate) mod dialog;
pub(crate) mod file_change;

use crate::tool::sandbox::unsandboxed;
use crate::classifier::tool_description;
use crate::prompt_text::{columns, fold_rows, width, INDENT};
use body::{Body, CONTINUATION};
use serde_json::Value;

pub(crate) use file_change::FileChange;

/// 提示超過這個行數時，開頭可能已離開終端的捲動紀錄（FR-307-15）。
const SCROLLBACK_LINES: usize = 1500;
const START_MAY_BE_GONE: &str = "The start of this prompt may have scrolled out of reach — deny if you cannot see it.";
const NOT_ALL_SHOWN: &str = "Not all content is shown — deny unless expected.";
const QUESTION: &str = "Allow this action? [y/n]: ";

/// 等待核准的呼叫。
pub(crate) struct Request<'a> {
    pub tool: &'a str,
    /// 實際會執行的參數。
    pub args: &'a Value,
    /// 工具說明；只有 MCP 工具會顯示。
    pub about: &'a str,
    pub reason: &'a str,
    /// `write`、`edit` 會做的改變；參數不完整時為 `None`，改為列出全部參數。
    pub change: Option<&'a FileChange>,
}

/// 終端大小。
#[derive(Clone, Copy)]
pub(crate) struct Screen {
    pub width: usize,
    pub height: usize,
}

impl Screen {
    /// 取不到高度時以 24 行計。
    pub fn current() -> Self {
        let size = console::Term::stdout().size_checked().or_else(|| console::Term::stderr().size_checked());
        Self { width: width(), height: size.map_or(24, |(rows, _)| usize::from(rows)) }
    }

    /// 程式自己的一行文字佔用的列數；過長時由終端換行。
    fn rows(&self, line: &str) -> usize {
        columns(line).div_ceil(self.width).max(1)
    }
}

/// 完整的詢問文字，以問題行結尾。`label` 是標題開頭的固定文字。
pub(crate) fn question(label: &str, request: &Request, screen: Screen) -> String {
    let summary = request.change.map_or_else(|| summary(request.tool, request.args), FileChange::summary);
    let mut body = Body::new(screen.width);
    // `bash` 的提示只有標題，折行沿用一般提示的縮排。
    let title_only = request.tool == "bash";
    let indent = if title_only { INDENT } else { CONTINUATION };
    body.push(fold_rows(label, &format!("{summary}: {}", request.reason), indent, screen.width));
    if let Some(change) = request.change {
        change.show(&mut body);
    } else if !title_only {
        body.parameters(request.tool, request.args);
        if request.tool.starts_with("mcp__") && !request.about.is_empty() {
            body.about(request.about);
        }
    }
    let scroll_to = if request.tool == "bash" { "Execute bash command" } else { &summary };
    finish(body, scroll_to, Some(QUESTION), screen)
}

/// `webfetch` 實際連往的主機（解析器與送出請求的相同）：不含帳號密碼與埠。
fn fetch_host(args: &Value) -> String {
    let url = args.get("url").and_then(Value::as_str).and_then(|url| reqwest::Url::parse(url).ok());
    url.as_ref().and_then(|url| url.host_str()).unwrap_or("(invalid URL)").to_string()
}

fn summary(tool: &str, args: &Value) -> String {
    match tool {
        "webfetch" => format!("Fetch from {}", fetch_host(args)),
        _ if tool.starts_with("mcp__") => format!("MCP tool: {tool}"),
        _ if unsandboxed::requested(tool, args) => format!("{} · unsandboxed", tool_description(tool, args)),
        _ => tool_description(tool, args),
    }
}

/// 在內容之後加上需要的提示行與問題行（FR-307-08、09、15）；選單的問題另外畫出，`question` 為 `None`。
fn finish(body: Body, scroll_to: &str, question: Option<&'static str>, screen: Screen) -> String {
    let mut notes = Vec::new();
    if body.lines.len() > SCROLLBACK_LINES {
        notes.push(START_MAY_BE_GONE);
    }
    if body.omitted {
        notes.push(NOT_ALL_SHOWN);
    }
    notes.extend(question);
    let total = body.lines.len() + notes.iter().map(|note| screen.rows(note)).sum::<usize>();
    let mut lines = body.lines;
    if total > screen.height {
        lines.extend(scroll_hint(total, scroll_to, screen));
    }
    lines.extend(notes.into_iter().map(str::to_string));
    format!("\n{}", lines.join("\n"))
}

/// `↑ N lines above…`；N 是停在問題行時已捲出畫面的行數，包含提示行自己造成的捲動。
fn scroll_hint(total: usize, scroll_to: &str, screen: Screen) -> Vec<String> {
    let mut above = total - screen.height;
    loop {
        let rows = fold_rows(&format!("↑ {above} lines above — scroll up to review "), scroll_to, CONTINUATION, screen.width);
        let needed = total + rows.len() - screen.height;
        if needed == above {
            return rows.into_iter().map(|row| row.text).collect();
        }
        above = needed;
    }
}

#[cfg(test)]
mod tests;
