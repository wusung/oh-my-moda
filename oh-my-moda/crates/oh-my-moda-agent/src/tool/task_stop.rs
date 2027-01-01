//! `TaskStop` 工具（SA-420 步驟 4）：停止指定的背景項目。
//!
//! - 參數 `task_id`（必填）。不需要權限詢問。
//! - 只能停止同一個啟動者的項目；子代理不能停止主對話或其他子代理的項目，回報與「找不到」相同的錯誤。
//! - 成功時回 `{"message":"Successfully stopped task: <id> (<描述>)"}`。

use crate::background;
use crate::tool::bash::tasks;
use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

pub struct TaskStopTool;

impl TaskStopTool {
    pub fn new() -> Self {
        TaskStopTool
    }
}

#[async_trait]
impl Tool for TaskStopTool {
    fn name(&self) -> String {
        "TaskStop".to_string()
    }

    fn description(&self) -> String {
        "Stop a background task".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "task_id": {
                    "type": "string",
                    "description": "The task ID to stop"
                }
            },
            "required": ["task_id"],
            "additionalProperties": false
        })
    }

    /// 停止指定的背景項目。先查 `tasks`（背景命令，local_bash），再查 `jobs`（MCP／子代理）。
    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let task_id = args["task_id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing required argument: task_id"))?;

        // 先查兩個註冊表，取得種類與描述（停止後註冊表項目可能已被移除，需先讀）。
        // 已結束（Completed／Failed／Stopped）的項目不接受停止，回「找不到」。
        let (task_type, description, command) = if let Some(entry) = tasks::entry(task_id) {
            if !matches!(entry.status, tasks::Status::Running) {
                return Ok(json!({
                    "type": "error",
                    "message": "找不到該背景項目。",
                    "task_id": task_id,
                }));
            }
            (
                "local_bash".to_string(),
                entry.description.clone().unwrap_or_default(),
                entry.command.clone(),
            )
        } else if let Some(job) = background::jobs::entry(task_id) {
            if !matches!(job.state, crate::background::jobs::State::Running) {
                return Ok(json!({
                    "type": "error",
                    "message": "找不到該背景項目。",
                    "task_id": task_id,
                }));
            }
            match &job.kind {
                crate::background::jobs::Kind::Mcp { server, tool } => (
                    "mcp".to_string(),
                    format!("{server}/{tool}"),
                    format!("MCP {server}/{tool}"),
                ),
                crate::background::jobs::Kind::Agent { description, .. } => (
                    "local_agent".to_string(),
                    description.clone(),
                    description.clone(),
                ),
            }
        } else {
            return Ok(json!({
                "type": "error",
                "message": "找不到該背景項目。",
                "task_id": task_id,
            }));
        };

        background::stop(task_id, tasks::StopReason::User).await.map_err(|e| {
            anyhow::anyhow!("停止背景項目失敗：{e:?}")
        })?;

        Ok(json!({
            "message": format!("Successfully stopped task: {task_id} ({description})"),
            "task_id": task_id,
            "task_type": task_type,
            "command": command,
        }))
    }

    fn requires_permission(&self) -> bool {
        false
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests;
