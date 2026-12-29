//! 工具結果 `  ⎿  …`（REQ-200 FR-200-02；REQ-315 FR-315-09）。完整輸出只留在會話紀錄，這裡只印摘要。

use oh_my_moda_config::terminal_output;
use oh_my_moda_ui::theme::{Color, ColorDepth, Style};
use serde_json::{Map, Value};

use super::file_preview::FilePreview;
use super::text::{clean_line, wrap};
use super::{ELLIPSIS_ASCII, ELLIPSIS_UTF8, cached_utf8_locale, interactive_tty, marker, terminal_width};
use crate::terminal_text::strip_terminal_controls;

/// 後續列的縮排，也是內容開始的欄。
const INDENT: &str = "     ";
pub(super) const START: usize = INDENT.len();

/// 畫出結果需要的終端資訊。
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub width: usize,
    pub utf8: bool,
    pub depth: ColorDepth,
}

impl Look {
    pub fn current() -> Self {
        Self { width: terminal_width(), utf8: cached_utf8_locale(), depth: ColorDepth::for_stdout() }
    }

    pub fn ellipsis(self) -> &'static str {
        if self.utf8 { ELLIPSIS_UTF8 } else { ELLIPSIS_ASCII }
    }

    /// 次要色的文字。
    pub fn muted(self, text: &str) -> String {
        Style { foreground: Some(Color::Muted), ..Style::default() }.paint(text, self.depth)
    }

    /// 省略了 `hidden` 行；沒有省略時為 `None`。
    pub fn omitted(self, hidden: usize) -> Option<String> {
        (hidden > 0).then(|| self.muted(&format!("{} +{hidden} lines", self.ellipsis())))
    }

    /// 清理並折行的一行內容。
    pub fn line(self, line: &str) -> Vec<String> {
        wrap(&clean_line(line, self.ellipsis()), START, self.width)
    }

    /// 加上 `⎿` 與縮排。
    pub fn block(self, rows: &[String]) -> String {
        let tee = self.muted(if self.utf8 { "  ⎿  " } else { "  |  " });
        format!("{tee}{}", rows.join(&format!("\n{INDENT}")))
    }
}

/// The text to show for a tool result. Best-effort unwrap of well-known
/// shapes; falls back to the raw string.
pub(crate) fn display_text(raw: &str) -> String {
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(map)) => exec_text(&map).unwrap_or_else(|| object_text(map)),
        Ok(Value::String(s)) => s,
        _ => raw.to_string(),
    }
}

/// Exec-shaped object (bash tool): status must be an integer and at least one
/// of stdout/stderr a string, so other objects with a `status` keep their fields.
fn exec_text(map: &Map<String, Value>) -> Option<String> {
    let text = |key: &str| map.get(key).and_then(Value::as_str);
    let status = map.get("status").and_then(Value::as_i64)?;
    let (stdout, stderr) = (text("stdout"), text("stderr"));
    stdout.or(stderr)?;
    let mut parts = Vec::new();
    parts.extend(stdout.filter(|s| !s.is_empty()).map(|s| s.trim_end_matches('\n').to_string()));
    parts.extend(stderr.map(|s| s.trim_end_matches('\n')).filter(|s| !s.is_empty()).map(|s| format!("stderr: {s}")));
    if status != 0 {
        parts.push(format!("exit code: {status}"));
    }
    parts.extend(text("note").map(str::to_string)); // SA-093
    Some(parts.join("\n"))
}

/// 其他物件：有主要文字欄位就顯示它，否則逐欄列出，不印 JSON 外框。
fn object_text(mut map: Map<String, Value>) -> String {
    if let Some(text) = ["content", "error", "output", "result", "message"].iter().find_map(|key| map.get(*key)?.as_str()) {
        return text.to_string();
    }
    if map.get("success") == Some(&Value::Bool(true)) {
        map.remove("success");
        if map.is_empty() {
            return "Done".to_string();
        }
    }
    let single = map.len() == 1;
    let mut lines = Vec::new();
    for (key, value) in &map {
        match value {
            Value::Array(items) => {
                if !single {
                    lines.push(format!("{key}:"));
                }
                lines.extend(items.iter().map(plain));
            }
            value => lines.push(format!("{key}: {}", plain(value))),
        }
    }
    lines.join("\n")
}

fn plain(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_string)
}

/// FR-200-02 body（不含 `⎿` 與縮排）：前 3 行（錯誤 5 行），其餘以 `… +N lines` 標示。
pub(super) fn result_rows(text: &str, is_error: bool, look: Look) -> Vec<String> {
    let text = strip_terminal_controls(text);
    let lines: Vec<&str> = text.lines().collect();
    let filled = |line: &&str| !line.trim().is_empty();
    let (Some(first), Some(last)) = (lines.iter().position(filled), lines.iter().rposition(filled)) else {
        return vec!["(no output)".to_string()];
    };
    let lines = &lines[first..=last];
    let shown = lines.len().min(if is_error { 5 } else { 3 });
    let mut rows: Vec<String> = lines[..shown].iter().flat_map(|line| look.line(line)).collect();
    rows.extend(look.omitted(lines.len() - shown));
    rows
}

pub(super) fn print_rows(look: Look, rows: &[String]) {
    println!("{}", look.block(rows));
    terminal_output::note();
}

/// 工具執行完：更新標記並印出結果；非 TTY 不動作。`file` 是 `write`、`edit` 執行前的內容，成功時改印差異。
pub(crate) fn render_tool_result(raw: &str, is_error: bool, file: Option<FilePreview>) {
    if !interactive_tty() {
        return;
    }
    marker::settle(is_error);
    let look = Look::current();
    let rows = match file.filter(|_| !is_error) {
        Some(file) => file.rows(look),
        None => result_rows(&display_text(raw), is_error, look),
    };
    print_rows(look, &rows);
}

/// 沒有執行的呼叫：標記為失敗；`show` 時印出原因。
pub(crate) fn render_refusal(reason: &str, show: bool) {
    if show {
        render_tool_result(reason, true, None);
    } else if interactive_tty() {
        marker::settle(true);
    }
}

/// 工具執行前的提示（hook 失敗）；不代表工具的結果，不更新標記。
pub(crate) fn render_notice(text: &str) {
    if interactive_tty() {
        let look = Look::current();
        print_rows(look, &result_rows(text, true, look));
    }
}
