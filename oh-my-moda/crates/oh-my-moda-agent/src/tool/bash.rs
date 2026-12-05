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

        if command.trim().is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
        }

        // Execute the command line through the system shell (`sh -c`), matching
        // Claude Code's Bash tool semantics: pipes, redirects, `&&`/`||`/`;`,
        // quoting, variable expansion and command substitution are all handled
        // by the shell. The permission gate (deny/ask/allow) runs upstream in
        // the agent loop on the raw command string *before* this tool is
        // invoked, so shell interpretation here does not widen permissions.
        // Note: the 30s timeout applies to the `sh` process; grandchildren in
        // the same process group are not killed on timeout (same practical
        // behavior as before, where only the direct child was awaited).
        // Execute command with 30 second timeout as per NFL-001.01
        let output = timeout(Duration::from_secs(30), async {
            Command::new("sh")
                .arg("-c")
                .arg(command)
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
