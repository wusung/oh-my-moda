//! `TaskUpdate` 工具（REQ-195-01／10）：輸入 {taskId, status?, subject?, description?, activeForm?}。
//! 容錯修復：id↔taskId、active_form↔activeForm；status ∈ pending\|in_progress\|completed\|deleted。

use crate::tool::task::task_store::{self, TaskStatus};
use crate::tool::{Tool, validate_args};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

pub struct TaskUpdate;

impl TaskUpdate {
    pub fn new() -> Self {
        TaskUpdate
    }
}

/// 容錯修復 taskId 與 id。
fn resolve_task_id(args: &Value) -> Option<&str> {
    args.get("taskId")
        .and_then(Value::as_str)
        .or_else(|| args.get("id").and_then(Value::as_str))
}

/// 容錯修復 activeForm 與 active_form。
fn resolve_active_form(args: &Value) -> Option<String> {
    args.get("activeForm")
        .and_then(Value::as_str)
        .or_else(|| args.get("active_form").and_then(Value::as_str))
        .map(|s| s.to_string())
}

fn parse_status(s: &str) -> TaskStatus {
    match s {
        "pending" => TaskStatus::Pending,
        "in_progress" => TaskStatus::InProgress,
        "completed" => TaskStatus::Completed,
        "deleted" | _ => TaskStatus::Deleted,
    }
}

#[async_trait]
impl Tool for TaskUpdate {
    fn name(&self) -> String {
        "taskupdate".to_string()
    }

    fn description(&self) -> String {
        "更新 task 的狀態／內容。".to_string()
    }

    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "taskId": {
                    "type": "string",
                    "description": "系統指派的 task id。"
                },
                "id": {
                    "type": "string",
                    "description": "taskId 的別名（容錯修復）。"
                },
                "status": {
                    "type": "string",
                    "enum": ["pending", "in_progress", "completed", "deleted"],
                    "description": "新狀態。"
                },
                "subject": {
                    "type": "string",
                    "description": "新標題。"
                },
                "description": {
                    "type": "string",
                    "description": "新細節；傳 null 可清除。"
                },
                "activeForm": {
                    "type": "string",
                    "description": "新 active form。"
                },
                "active_form": {
                    "type": "string",
                    "description": "activeForm 的別名（容錯修復）。"
                }
            },
            "required": ["taskId"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        validate_args(&args, &self.input_schema())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let id = resolve_task_id(&args)
            .ok_or_else(|| anyhow::anyhow!("taskupdate: 缺少 taskId 參數"))?;
        let status = args
            .get("status")
            .and_then(Value::as_str)
            .map(|s| parse_status(s));
        let subject = args.get("subject").and_then(Value::as_str).map(|s| s.to_string());
        let description_present = args.get("description").is_some();
        let description = args
            .get("description")
            .and_then(Value::as_str)
            .map(|s| s.to_string());
        let active_form = resolve_active_form(&args);
        let dir = task_store::env_list_dir().map_err(|e| anyhow::anyhow!("{e}"))?;
        match task_store::update_task(
            &dir,
            id,
            subject,
            if description_present { Some(description) } else { None },
            active_form.map(|a| Some(a)),
            status,
        )
        .map_err(|e| anyhow::anyhow!("{e}"))? {
            Some(t) => Ok(json!({ "task": t })),
            None => Err(anyhow::anyhow!("taskupdate: 找不到 id 為 {id} 的 task")),
        }
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
