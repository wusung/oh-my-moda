//! `AgenticLoop` 蒐集壓縮後要附回的即時狀態（lead 裁決 2、6～9）。
//! 僅從 `self.tools` 與進程註冊表讀取，不停止、不變更任何背景工作。

use super::AgenticLoop;
use crate::compact::carry;
use crate::history::HistoryRecorder;
use crate::subagent::SubAgentStatus;
use crate::tool::bash::tasks;
use crate::tool::task::task_store;
use crate::tool::{ExitPlanMode, ListSubagentsTool, TodoWrite};
use std::path::{Path, PathBuf};

impl AgenticLoop {
    /// 蒐集 `Live` 後呼叫 `carry::text` 組出附回文字；全部沒有時回 `None`。
    pub(crate) fn carried(&self, recorder: &HistoryRecorder, window: u64) -> Option<String> {
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from("."));
        let entries = recorder.full_snapshot();
        let live = self.collect_live();
        carry::text(&entries, &cwd, window, &live)
    }

    /// 從已註冊工具與任務註冊表蒐集即時狀態；工具未註冊時該段省略。
    /// 子代理不共用主對話的待辦、計畫與子代理清單（`list_subagents` 與主對話共用，
    /// 會把子代理自己列進去）；只收集由本子代理啟動的背景命令（REQ-310 FR-310-30）。
    fn collect_live(&self) -> carry::Live {
        if self.is_subagent {
            return carry::Live { todos: Vec::new(), tasks: Vec::new(), plan: None, commands: running_commands(), subagents: Vec::new() };
        }
        let todos = self
            .tools
            .get("todowrite")
            .and_then(|t| t.as_any().downcast_ref::<TodoWrite>())
            .and_then(|t| t.current())
            .unwrap_or_default();
        let plan = self
            .tools
            .get("ExitPlanMode")
            .and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>())
            .and_then(|t| t.plan_files())
            .and_then(|(dir, session_id)| latest_plan_file(&dir, &session_id));
        let tasks = if self.tools.contains_key("taskcreate") {
            task_store
                .env_list_dir()
                .ok()
                .and_then(|dir| task_store::list_tasks(&dir).ok())
                .unwrap_or_default()
                .into_iter()
                .map(|t| carry::Task {
                    id: t.id,
                    subject: t.subject,
                    status: t.status,
                    active_form: t.active_form,
                })
                .collect()
        } else {
            Vec::new()
        };
        let commands = running_commands();
        let subagents = self
            .tools
            .get("list_subagents")
            .and_then(|t| t.as_any().downcast_ref::<ListSubagentsTool>())
            .map(|t| {
                let manager = t.subagent_manager();
                manager
                    .list_subagents()
                    .into_iter()
                    .filter(|s| s.status == SubAgentStatus::Running)
                    .map(|s| carry::Subagent { id: s.id.to_string(), agent_type: s.agent_type })
                    .collect()
            })
            .unwrap_or_default();
        carry::Live { todos, tasks, plan, commands, subagents }
    }
}

/// 目錄中 seq 最大的 `<session-id>-<seq>.md`（seq 以數字比較）。
fn latest_plan_file(dir: &Path, session_id: &str) -> Option<PathBuf> {
    let seq = |path: &PathBuf| path.file_name()?.to_str()?.strip_prefix(session_id)?.strip_prefix('-')?.strip_suffix(".md")?.parse::<u64>().ok();
    let paths = std::fs::read_dir(dir).ok()?.flatten().map(|entry| entry.path());
    paths.filter_map(|path| Some((seq(&path)?, path))).max().map(|(_, path)| path)
}

/// `tasks::list()` 中啟動者等於目前啟動者、狀態為 Running 的背景命令。
fn running_commands() -> Vec<carry::Command> {
    let starter = tasks::current_starter();
    tasks::list()
        .into_iter()
        .filter(|e| e.starter == starter && e.status == tasks::Status::Running)
        .map(|e| {
            let description = e
                .description
                .clone()
                .unwrap_or_else(|| e.command.lines().next().unwrap_or("").to_string());
            carry::Command { task_id: e.task_id, description, output: e.output_file.clone() }
        })
        .collect()
}

#[cfg(test)]
mod tests;
