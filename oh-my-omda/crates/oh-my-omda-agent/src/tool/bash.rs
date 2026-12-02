use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::process::Command;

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

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let command = args.get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'command' for bash tool"))?;

        // We split the command by spaces to get the program and arguments.
        // Note: This is a simple implementation and does not handle quoted arguments well.
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
        }

        let output = Command::new(parts[0])
            .args(&parts[1..])
            .output()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        Ok(json!({
            "stdout": stdout,
            "stderr": stderr,
            "status": output.status.code()
        }))
    }
}
