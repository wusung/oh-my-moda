use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use crate::plan_mode::PlanModeState;
use oh_my_moda_config::settings::PermissionMode;

/// EnterPlanMode tool: puts the session into plan mode (FR-203-02).
pub struct EnterPlanMode {
    plan_mode: PlanModeState,
}

impl EnterPlanMode {
    pub fn new(plan_mode: PlanModeState) -> Self {
        Self { plan_mode }
    }
}

#[async_trait]
impl super::Tool for EnterPlanMode {
    fn name(&self) -> String {
        "EnterPlanMode".to_string()
    }

    fn description(&self) -> String {
        "Enter plan mode: explore and create a plan without making changes. Use it only when the right approach is genuinely unclear. If the approach is clear, start the work. Do not use it for research or for reading code.".to_string()
    }

    /// 模式切換工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code；ExitPlanMode 維持既存 plan 審批流程）。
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

    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        // Idempotent no-op if already in plan mode (FR-203-02).
        self.plan_mode.set(PermissionMode::Plan);
        Ok(json!({
            "status": "plan_mode_entered",
            "message": "Plan mode enabled. Read-only tools and read-only Bash commands run normally. Write, Edit and other tools that can change state are blocked, except writes to this session's plan file and scratchpad directory. Other Bash commands follow the normal permission rules. Present your plan via ExitPlanMode for approval before making changes."
        }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
