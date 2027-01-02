//! `TaskCreate` 工具（REQ-195-01）：輸入 {subject, description?, activeForm?}，輸出 {task:{id, subject}}。
//! task id 由系統指派且不重複；不觸發權限提示（FR-195-09）。

use crate::tool::task::task_store;
use crate::tool::{Tool, validate_args};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

pub struct TaskCreate;

impl TaskCreate {
    pub fn new() -> Self {
        TaskCreate
    }
}

#[async_trait]
impl Tool for TaskCreate {
    fn name(&self) -> String {
        "taskcreate".to_string()
    }

    fn description(&self) -> String {
        "Create a new task and return its system-assigned id. Use it for multi-step work; each step should be its own task."
            .to_string()
    }

    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "subject": {
                    "type": "string",
                    "description": "Task title."
                },
                "description": {
                    "type": "string",
                    "description": "Task details."
                },
                "activeForm": {
                    "type": "string",
                    "description": "Active form of the subject."
                }
            },
            "required": ["subject"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        validate_args(&args, &self.input_schema())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let subject = args
            .get("subject")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("taskcreate: 缺少 subject 參數"))?
            .to_string();
        let description = args
            .get("description")
            .and_then(Value::as_str)
            .map(|s| s.to_string());
        let active_form = args
            .get("activeForm")
            .and_then(Value::as_str)
            .map(|s| s.to_string());
        let dir = task_store::env_list_dir().map_err(|e| anyhow::anyhow!("{e}"))?;
        let task = task_store::create_task(&dir, subject, description, active_form)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(json!({ "task": { "id": task.id, "subject": task.subject } }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
