//! 工具標頭 `● <名稱>(<摘要>)`（REQ-200 FR-200-01；REQ-315 FR-315-08）。

use std::path::{Path, PathBuf};

use oh_my_moda_config::path_rules::normalize::absolute;
use oh_my_moda_config::permission::resolve::resolve_path;
use oh_my_moda_config::tool_names::path_key;
use oh_my_moda_ui::theme::{ColorDepth, Style};
use serde_json::Value;

use super::{ellipsis, interactive_tty, marker, terminal_width};
use crate::prompt_text::{columns, visible_inline};

/// 摘要與名稱的字元上限（含省略符號）。
const MAX_SUMMARY: usize = 80;
const MAX_NAME: usize = 65;

/// Truncate `s` to at most `max` chars, appending a single ellipsis when
/// truncated. Char-based (NFR-200-03).
pub(crate) fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let keep = max.saturating_sub(ellipsis().chars().count());
    s.chars().take(keep).collect::<String>() + ellipsis()
}

/// 截到最多 `max` 欄，截斷時以省略符號結尾。
pub(super) fn truncate_columns(s: &str, max: usize) -> String {
    if columns(s) <= max {
        return s.to_string();
    }
    let room = max.saturating_sub(columns(ellipsis()));
    let mut kept = String::new();
    let mut used = 0;
    for c in s.chars() {
        used += columns(c.encode_utf8(&mut [0; 4]));
        if used > room {
            break;
        }
        kept.push(c);
    }
    kept + ellipsis()
}

/// Display name for a tool: ASCII-cased like CC (`bash` → `Bash`),
/// with explicit special cases.
pub(crate) fn display_name(name: &str) -> String {
    match name {
        "edit" => "Update".to_string(),
        "webfetch" => "WebFetch".to_string(),
        "websearch" => "WebSearch".to_string(),
        _ => {
            let mut chars = name.chars();
            chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
        }
    }
}

/// First non-empty, trimmed line of a (possibly multi-line) shell command.
pub(super) fn first_command_line(command: &str) -> String {
    command.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string()
}

/// FR-200-01 summary extraction: bash → first line of the command;
/// file tools → their path as shown by [`shown_path`]; everything else → first
/// path/query/url/pattern/command-ish string argument, else None.
/// Never does shell semantic parsing.
pub(crate) fn tool_summary(tool_name: &str, args: &Value) -> Option<String> {
    let str_arg = |key: &str| {
        args.get(key).and_then(Value::as_str).map(str::to_string).filter(|s| !s.trim().is_empty())
    };
    let summary = match tool_name {
        "bash" => args.get("command").and_then(Value::as_str).map(first_command_line),
        // `fs` 已移除（D-182），舊會話仍可能含它的呼叫。
        "write" | "edit" | "read" | "fs" | "NotebookEdit" => {
            return str_arg(path_key(tool_name)).map(|path| shown_path(&path))
        }
        "grep" | "glob" => str_arg("pattern").or_else(|| str_arg("query")),
        "webfetch" => str_arg("url"),
        "Skill" => str_arg("skill"),
        "EnterWorktreeTool" => str_arg("name").or_else(|| str_arg("path")),
        "ExitWorktreeTool" => str_arg("action"),
        _ => ["path", "query", "pattern", "url", "command", "id"].into_iter().find_map(str_arg),
    };
    // 只取第一行（SA-200）。
    summary.map(|s| s.lines().next().unwrap_or("").trim().replace(['\r', '\u{2028}', '\u{2029}'], " "))
}

/// 檔案路徑的顯示方式：實際位置在工作目錄內為相對路徑，否則為絕對路徑。
pub(super) fn shown_path(raw: &str) -> String {
    let cwd = crate::exec_cwd::current().unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    path_from(raw, &cwd, home.as_deref())
}

pub(super) fn path_from(raw: &str, cwd: &Path, home: Option<&Path>) -> String {
    let path = absolute(raw, cwd, home);
    let real_cwd = resolve_path(cwd, cwd).unwrap_or_else(|| cwd.to_path_buf());
    // 連結無法解析時不知道它指向哪裡，顯示絕對路徑。
    let Some(real) = resolve_path(&path, cwd) else { return path.display().to_string() };
    let Ok(inside) = real.strip_prefix(&real_cwd) else { return real.display().to_string() };
    let shown = path.strip_prefix(cwd).unwrap_or(inside);
    if shown.as_os_str().is_empty() { ".".to_string() } else { shown.display().to_string() }
}

/// 標頭的名稱與括號部分；加上標記後不超過 `width` 欄，因此一定只佔一列。
/// 名稱與參數來自模型：控制與隱形字元的顯示與核准提示一致（D-181）。
pub(super) fn header_text(tool_name: &str, args: &Value, width: usize) -> (String, String) {
    let room = width.saturating_sub(3);
    let name = truncate_columns(&truncate_chars(&visible_inline(&display_name(tool_name)), MAX_NAME), room);
    let room = room.saturating_sub(columns(&name) + 2);
    let summary = tool_summary(tool_name, args).filter(|_| room > columns(ellipsis()));
    let summary = summary.map(|s| truncate_columns(&truncate_chars(&visible_inline(&s), MAX_SUMMARY), room));
    (name, summary.map_or_else(String::new, |s| format!("({s})")))
}

/// 印出標頭（非 TTY 不動作）；標記為執行中的顏色，結果出來時由 [`marker::settle`] 更新。
pub(crate) fn render_tool_call(tool_name: &str, args: &Value) {
    if !interactive_tty() {
        return;
    }
    marker::print_header(&header_line(tool_name, args), !prints_by_itself(tool_name, args));
}

/// 標記之後的一列文字，含樣式。
pub(super) fn header_line(tool_name: &str, args: &Value) -> String {
    let (name, summary) = header_text(tool_name, args, terminal_width());
    let bold = Style { bold: true, ..Style::default() };
    format!("{}{summary}", bold.paint(&name, ColorDepth::for_stdout()))
}

/// 執行時可能自己寫終端、而且無從得知的呼叫：子代理的警告，以及直接開啟終端的命令。
fn prints_by_itself(tool_name: &str, args: &Value) -> bool {
    match tool_name {
        "Agent" => true,
        "bash" => args.get("command").and_then(Value::as_str).is_some_and(|c| c.contains("/dev/tty")),
        _ => false,
    }
}
