use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

/// EnterPlanMode tool: puts the session into plan mode
pub struct EnterPlanMode;

impl EnterPlanMode {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl super::Tool for EnterPlanMode {
    fn name(&self) -> &'static str {
        "EnterPlanMode"
    }

    fn description(&self) -> &'static str {
        "Enter plan mode: allows model to explore and create plans without making changes"
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        Ok(json!({
            "status": "info",
            "message": "Use /plan slash command to enter plan mode. This tool is kept for compatibility."
        }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}