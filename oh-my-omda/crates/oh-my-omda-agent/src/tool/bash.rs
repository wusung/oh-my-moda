use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::process::Command;
use std::time::Duration;
use tokio::time::timeout;

/// A tool for executing bash commands.
pub struct BashTool;

impl BashTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn description(&self) -> &'static str {
        "A tool for executing bash commands."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The bash command to execute"
                }
            },
            "required": ["command"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let command = args.get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'command' for bash tool"))?;

        // We split the command by spaces to get the program and arguments.
        // Note: This is a simple implementation and does not handle quoted arguments well.
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
        }

        // Execute command with 30 second timeout as per NFL-001.01
        let output = timeout(Duration::from_secs(30), async {
            Command::new(parts[0])
                .args(&parts[1..])
                .output()
        }).await??;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        Ok(json!({
            "stdout": stdout,
            "stderr": stderr,
            "status": output.status.code()
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
