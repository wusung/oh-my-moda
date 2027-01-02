//! `TaskGet` 工具（REQ-195-01）：輸入 {taskId}，輸出完整 task。

use crate::tool::task::task_store;
use crate::tool::{Tool, validate_args};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

pub struct TaskGet;

impl TaskGet {
    pub fn new() -> Self {
        TaskGet
    }
}

#[async_trait]
impl Tool for TaskGet {
    fn name(&self) -> String {
        "taskget".to_string()
    }

    fn description(&self) -> String {
        "查詢單一 task 的完整內容。".to_string()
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
                }
            },
            "required": ["taskId"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        validate_args(&args, &self.input_schema())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let id = args
            .get("taskId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("taskget: 缺少 taskId 參數"))?;
        let dir = task_store::env_list_dir().map_err(|e| anyhow::anyhow!("{e}"))?;
        match task_store::read_task(&dir, id).map_err(|e| anyhow::anyhow!("{e}"))? {
            Some(t) => Ok(json!({ "task": t })),
            None => Err(anyhow::anyhow!("taskget: 找不到 id 為 {id} 的 task")),
        }
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
