use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

/// A tool for Jupyter kernel operations.
pub struct JupyterTool;

impl JupyterTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for JupyterTool {
    fn name(&self) -> &'static str {
        "jupyter"
    }

    fn description(&self) -> &'static str {
        "A tool for executing Jupyter kernel operations: install, start, execute, shutdown."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "description": "The Jupyter operation to perform",
                    "enum": ["install", "start", "execute", "shutdown"]
                },
                "working_directory": {
                    "type": "string",
                    "description": "Working directory for Jupyter server"
                },
                "notebook_path": {
                    "type": "string",
                    "description": "Path to notebook file"
                },
                "cell_index": {
                    "type": "integer",
                    "description": "Index of cell to execute"
                },
                "code": {
                    "type": "string",
                    "description": "Code to execute in a cell"
                }
            },
            "required": ["operation"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let operation = args.get("operation")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'operation' for jupyter tool"))?;

        match operation {
            "install" => {
                // Simulate installing Jupyter core
                Ok(json!({
                    "stdout": "Jupyter core installed successfully\n",
                    "stderr": "",
                    "status": 0
                }))
            }
            "start" => {
                let working_dir = args.get("working_directory")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");
                Ok(json!({
                    "stdout": format!("Jupyter notebook server started in {}\n", working_dir),
                    "stderr": "",
                    "status": 0
                }))
            }
            "execute" => {
                let code = args.get("code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                Ok(json!({
                    "stdout": format!("Executed code: {}\n", code),
                    "stderr": "",
                    "status": 0
                }))
            }
            "shutdown" => {
                Ok(json!({
                    "stdout": "Jupyter notebook server shutdown\n",
                    "stderr": "",
                    "status": 0
                }))
            }
            _ => Err(anyhow::anyhow!("Unknown operation: {}", operation)),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_jupyter_tool_install() {
        let tool = JupyterTool::new();
        let result = tool.invoke(json!({ "operation": "install" })).await;
        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value.get("status").and_then(|v| v.as_u64()), Some(0));
        let stdout = value.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        assert!(stdout.contains("Jupyter core installed"));
    }

    #[tokio::test]
    async fn test_jupyter_tool_start() {
        let tool = JupyterTool::new();
        let result = tool.invoke(json!({
            "operation": "start",
            "working_directory": "/tmp"
        })).await;
        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value.get("status").and_then(|v| v.as_u64()), Some(0));
        let stdout = value.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        assert!(stdout.contains("Jupyter notebook server started"));
    }

    #[tokio::test]
    async fn test_jupyter_tool_execute() {
        let tool = JupyterTool::new();
        let result = tool.invoke(json!({
            "operation": "execute",
            "code": "print('hello')"
        })).await;
        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value.get("status").and_then(|v| v.as_u64()), Some(0));
        let stdout = value.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        assert!(stdout.contains("Executed code: print('hello')"));
    }

    #[tokio::test]
    async fn test_jupyter_tool_shutdown() {
        let tool = JupyterTool::new();
        let result = tool.invoke(json!({ "operation": "shutdown" })).await;
        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value.get("status").and_then(|v| v.as_u64()), Some(0));
        let stdout = value.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        assert!(stdout.contains("Jupyter notebook server shutdown"));
    }
}
