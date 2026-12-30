//! 壓縮後附回的即時狀態（REQ-310 FR-310-18～20、lead 裁決 4～10）。
//! 純函式，不碰檔案、不碰全域狀態；僅依紀錄與 live 狀態組文字。

use crate::history::{estimate_tokens, HistoryEntry};
use crate::system_reminder::wrap;
use crate::tool::skill::CONTENT_PREFIX;
use crate::todo::{TodoItem, TodoStatus};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// 壓縮後要附回的即時狀態快照，由呼叫端（`AgenticLoop`）從工具與任務註冊表蒐集。
pub(crate) struct Live {
    pub todos: Vec<TodoItem>,
    pub plan: Option<PathBuf>,
    pub commands: Vec<Command>,
    pub subagents: Vec<Subagent>,
}

/// 執行中的背景命令。
#[derive(Debug, Clone)]
pub(crate) struct Command {
    pub task_id: String,
    pub description: String,
    pub output: PathBuf,
}

/// 還在執行的子代理。
#[derive(Debug, Clone)]
pub(crate) struct Subagent {
    pub id: String,
    pub agent_type: String,
}

/// 組出整則附回文字；全部沒有時回 `None`。
pub(crate) fn text(
    entries: &[HistoryEntry],
    cwd: &Path,
    window: u64,
    live: &Live,
) -> Option<String> {
    let files = file_entries(entries, cwd);
    let skills = skill_entries(entries, window);
    let any_todo_incomplete = live.todos.iter().any(|t| t.status != TodoStatus::Completed);
    let has_data = !files.is_empty()
        || !skills.is_empty()
        || any_todo_incomplete
        || live.plan.is_some()
        || !live.commands.is_empty()
        || !live.subagents.is_empty();
    if !has_data {
        return None;
    }
    let mut out = String::new();
    out.push_str("The conversation above was summarized. This is the state that was in use before the summary.\n\n");
    if !files.is_empty() {
        out.push_str("Files read or changed recently (contents not included; read them again if you need them):\n");
        for f in &files {
            out.push_str(&format!("- {}\n", f.display()));
        }
        out.push('\n');
    }
    if !skills.is_empty() {
        out.push_str("Skills already loaded in this session. Keep following their instructions, but do not run them again:\n");
        for (dir, content) in &skills {
            out.push_str(&format!("### {}\n{}\n", dir, content));
        }
        out.push('\n');
    }
    if any_todo_incomplete {
        out.push_str("Current todo list:\n");
        for t in &live.todos {
            out.push_str(&format!("- [{}] {}: {}\n", status_str(&t.status), t.id, t.content));
        }
        out.push('\n');
    }
    if let Some(p) = &live.plan {
        out.push_str(&format!("Latest plan file for this session: {}\n\n", p.display()));
    }
    if !live.commands.is_empty() {
        out.push_str("Background commands still running. Do not start them again:\n");
        for c in &live.commands {
            out.push_str(&format!("- {}: {} (output: {})\n", c.task_id, c.description, c.output.display()));
        }
        out.push('\n');
    }
    if !live.subagents.is_empty() {
        out.push_str("Subagents still running. Do not start them again:\n");
        for s in &live.subagents {
            out.push_str(&format!("- {}: {}\n", s.id, s.agent_type));
        }
        out.push('\n');
    }
    Some(wrap(&out))
}

fn status_str(s: &TodoStatus) -> &'static str {
    match s {
        TodoStatus::Pending => "pending",
        TodoStatus::InProgress => "in_progress",
        TodoStatus::Completed => "completed",
    }
}

/// 檔案：從 Assistant 的 read/edit/write 呼叫中取 path，對應 ToolResult 非錯誤才算；
/// 相對路徑補成絕對，同一路徑留最近一次，最近 5 個、最近的在前。
fn file_entries(entries: &[HistoryEntry], cwd: &Path) -> Vec<PathBuf> {
    let ok_results: HashSet<String> = entries
        .iter()
        .filter_map(|e| match e {
            HistoryEntry::ToolResult { tool_call_id, is_error, .. } if !is_error => {
                Some(tool_call_id.clone())
            }
            _ => None,
        })
        .collect();
    let mut order: Vec<String> = Vec::new();
    for entry in entries {
        if let HistoryEntry::Assistant { tool_calls, .. } = entry {
            for tc in tool_calls {
                if !matches!(tc.name.as_str(), "read" | "edit" | "write") {
                    continue;
                }
                if !ok_results.contains(&tc.id) {
                    continue;
                }
                let path = match tc.arguments.get("path").and_then(|v| v.as_str()) {
                    Some(p) => p,
                    None => continue,
                };
                let abs = resolve_path(cwd, path);
                if let Some(pos) = order.iter().position(|p| p == &abs) {
                    order.remove(pos);
                }
                order.push(abs);
            }
        }
    }
    order.into_iter().rev().take(5).map(PathBuf::from).collect()
}

fn resolve_path(cwd: &Path, path: &str) -> String {
    let p = Path::new(path);
    if p.is_absolute() {
        return path.to_string();
    }
    cwd.join(p).to_string_lossy().to_string()
}

/// 技能：Injected / User 且以 `CONTENT_PREFIX` 開頭者視為技能全文；
/// 以第一行（技能目錄）去重、留最近一次；每個最多 5,000 token，合計不超過 min(25,000, 視窗/5)。
fn skill_entries(entries: &[HistoryEntry], window: u64) -> Vec<(String, String)> {
    let mut order: Vec<(String, String)> = Vec::new();
    for entry in entries {
        let text = match entry {
            HistoryEntry::Injected { text } | HistoryEntry::User { text } => text,
            _ => continue,
        };
        if !text.starts_with(CONTENT_PREFIX) {
            continue;
        }
        let first_line = text.lines().next().unwrap_or("");
        let dir = first_line.strip_prefix(CONTENT_PREFIX).unwrap_or(first_line).to_string();
        if let Some(pos) = order.iter().position(|(d, _)| d == &dir) {
            order.remove(pos);
        }
        order.push((dir, text.to_string()));
    }
    order.reverse(); // 最近用過的優先
    let combined_limit = 25_000u64.min(window.saturating_div(5));
    let mut result: Vec<(String, String)> = Vec::new();
    let mut used = 0u64;
    for (dir, text) in order {
        let display = if estimate_tokens(&text) > 5_000 {
            let cut = truncate_to_tokens(&text, 5_000);
            format!("{cut}\n[skill content truncated]")
        } else {
            text
        };
        let cost = estimate_tokens(&display);
        if used + cost > combined_limit {
            continue;
        }
        used += cost;
        result.push((dir, display));
    }
    result
}

fn truncate_to_tokens(text: &str, max_tokens: u64) -> String {
    let max_chars = max_tokens.saturating_mul(4);
    text.chars().take(max_chars as usize).collect()
}
