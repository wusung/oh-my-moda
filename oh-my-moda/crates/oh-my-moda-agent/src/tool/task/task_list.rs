//! `TaskList` 工具（REQ-195-01）：無輸入，輸出全部未刪除 task 摘要。

use crate::tool::task::task_store;
use crate::tool::{Tool, validate_args};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

pub struct TaskList;

impl TaskList {
    pub fn new() -> Self {
        TaskList
    }
}

#[async_trait]
impl Tool for TaskList {
    fn name(&self) -> String {
        "tasklist".to_string()
    }

    fn description(&self) -> String {
        "列出全部未刪除 task 摘要。".to_string()
    }

    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        validate_args(&args, &self.input_schema())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let dir = task_store::env_list_dir().map_err(|e| anyhow::anyhow!("{e}"))?;
        let tasks = task_store::list_tasks(&dir).map_err(|e| anyhow::anyhow!("{e}"))?;
        let summaries: Vec<Value> = tasks
            .into_iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "subject": t.subject,
                    "status": t.status,
                    "activeForm": t.active_form
                })
            })
            .collect();
        Ok(json!({ "tasks": summaries }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
