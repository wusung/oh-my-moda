//! 壓縮後附回的即時狀態（REQ-310 FR-310-18～20、lead 裁決 4～10）。
//! 純函式，不碰檔案、不碰全域狀態；僅依紀錄與 live 狀態組文字。

use crate::history::{estimate_tokens, HistoryEntry};
use crate::system_reminder::wrap;
use crate::tool::skill::CONTENT_PREFIX;
use crate::tool::task::task_store;
use crate::todo::{TodoItem, TodoStatus};
use oh_my_moda_config::tool_names::path_key;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// 列出的檔案數。
const MAX_FILES: usize = 5;
/// 每個技能最多附回的 token，含截斷標記。
const SKILL_TOKENS: u64 = 5_000;
/// 全部技能最多附回的 token；視窗較小時改用視窗的五分之一。
const ALL_SKILLS_TOKENS: u64 = 25_000;
const TRUNCATED: &str = "\n[skill content truncated]";

/// 壓縮後要附回的即時狀態快照，由呼叫端（`AgenticLoop`）從工具與任務註冊表蒐集。
pub(crate) struct Live {
    pub todos: Vec<TodoItem>,
    pub tasks: Vec<Task>,
    pub plan: Option<PathBuf>,
    pub commands: Vec<Command>,
    pub subagents: Vec<Subagent>,
}

/// 壓縮後攜帶的單一 task 摘要（REQ-195 AC-195-06：task 清單不得隨壓縮遺失）。
#[derive(Debug, Clone)]
pub(crate) struct Task {
    pub id: String,
    pub subject: String,
    pub status: task_store::TaskStatus,
    pub active_form: Option<String>,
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
    let any_task_incomplete = live.tasks.iter().any(|t| t.status != task_store::TaskStatus::Completed);
    let has_data = !files.is_empty()
        || !skills.is_empty()
        || any_todo_incomplete
        || !live.tasks.is_empty()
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
    if any_task_incomplete {
        out.push_str("Current task list:\n");
        for t in &live.tasks {
            out.push_str(&format!("- [{}] {}: {}\n", task_status_str(&t.status), t.id, t.subject));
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
    Some(wrap(out.trim_end()))
}

fn status_str(s: &TodoStatus) -> &'static str {
    match s {
        TodoStatus::Pending => "pending",
        TodoStatus::InProgress => "in_progress",
        TodoStatus::Completed => "completed",
    }
}

fn task_status_str(s: &task_store::TaskStatus) -> &'static str {
    match s {
        task_store::TaskStatus::Pending => "pending",
        task_store::TaskStatus::InProgress => "in_progress",
        task_store::TaskStatus::Completed => "completed",
        task_store::TaskStatus::Deleted => "deleted",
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
                if !matches!(tc.name.as_str(), "read" | "edit" | "write" | "NotebookEdit") {
                    continue;
                }
                if !ok_results.contains(&tc.id) {
                    continue;
                }
                let path_key = path_key(&tc.name);
                let path = match tc.arguments.get(path_key).and_then(|v| v.as_str()) {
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
    order.into_iter().rev().take(MAX_FILES).map(PathBuf::from).collect()
}

fn resolve_path(cwd: &Path, path: &str) -> String {
    let p = Path::new(path);
    if p.is_absolute() {
        return path.to_string();
    }
    cwd.join(p).to_string_lossy().to_string()
}

/// 技能的（目錄, 內文），最近用過的在前。同一目錄只留最近一次；放不下的略過，繼續看下一個。
fn skill_entries(entries: &[HistoryEntry], window: u64) -> Vec<(String, String)> {
    let mut left = ALL_SKILLS_TOKENS.min(window / 5);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in entries.iter().rev() {
        let (HistoryEntry::Injected { text } | HistoryEntry::User { text }) = entry else { continue };
        let Some(content) = text.strip_prefix(CONTENT_PREFIX) else { continue };
        let (dir, body) = content.split_once('\n').unwrap_or((content, ""));
        if !seen.insert(dir) {
            continue;
        }
        let body = shorten(body.trim());
        let cost = estimate_tokens(&body);
        if cost <= left {
            left -= cost;
            out.push((dir.to_string(), body));
        }
    }
    out
}

/// 超過 `SKILL_TOKENS` 時只留開頭並加上標記，合計不超過上限。
fn shorten(body: &str) -> String {
    if estimate_tokens(body) <= SKILL_TOKENS {
        return body.to_string();
    }
    let keep = SKILL_TOKENS as usize * 4 - TRUNCATED.chars().count(); // `estimate_tokens` 以 4 個字元為 1 token
    body.chars().take(keep).collect::<String>() + TRUNCATED
}

#[cfg(test)]
mod tests;
