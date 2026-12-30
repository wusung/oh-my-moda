//! `AgenticLoop` 蒐集壓縮後要附回的即時狀態（lead 裁決 2、6～9）。
//! 僅從 `self.tools` 與進程註冊表讀取，不停止、不變更任何背景工作。

use super::AgenticLoop;
use crate::compact::carry;
use crate::history::HistoryRecorder;
use crate::subagent::SubAgentStatus;
use crate::tool::bash::tasks;
use crate::tool::{ExitPlanMode, ListSubagentsTool, TodoWrite};
use std::path::PathBuf;

impl AgenticLoop {
    /// 蒐集 `Live` 後呼叫 `carry::text` 組出附回文字；全部沒有時回 `None`。
    pub(crate) fn carried(&self, recorder: &HistoryRecorder, window: u64) -> Option<String> {
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from("."));
        let entries = recorder.full_snapshot();
        let live = self.collect_live();
        carry::text(&entries, &cwd, window, &live)
    }

    /// 從已註冊工具與任務註冊表蒐集即時狀態；工具未註冊時該段省略。
    fn collect_live(&self) -> carry::Live {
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
            .and_then(|(dir, session_id)| latest_plan_file(dir.as_path(), session_id.as_str()));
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
        carry::Live { todos, plan, commands, subagents }
    }
}

/// 計畫檔目錄中 seq 最大的 `<session-id>-<seq>.md` 路徑（seq 以數字比較）。
fn latest_plan_file(dir: &std::path::Path, session_id: &str) -> Option<std::path::PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut best: Option<(u64, std::path::PathBuf)> = None;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix(session_id).and_then(|s| s.strip_prefix('-')) else { continue };
        let Some(seq_str) = rest.strip_suffix(".md") else { continue };
        let Ok(seq) = seq_str.parse::<u64>() else { continue };
        let path = e.path();
        match best {
            None => best = Some((seq, path)),
            Some((s, _)) if seq > s => best = Some((seq, path)),
            _ => {}
        }
    }
    best.map(|(_, p)| p)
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
