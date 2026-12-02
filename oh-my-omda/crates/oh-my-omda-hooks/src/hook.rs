use oh_my_omda_config::settings::Settings;
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::HashMap;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/// Hooks manager.
pub struct Hooks {
    settings: Settings,
}

impl Hooks {
    /// Create a new Hooks instance from the given settings.
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    /// Run all hooks of the given type (e.g., "preTool", "postTool") with the provided context.
    ///
    /// # Arguments
    ///
    /// * `hook_type` - The type of hook to run (must match a key in the settings.hooks map).
    /// * `context` - A JSON object that will be passed to the hook as input via stdin.
    ///
    /// # Returns
    ///
    /// The combined stdout of all hooks, or an error if any hook fails.
    pub async fn run(&self, hook_type: &str, context: Value) -> Result<String> {
        let hooks = match self.settings.hooks.hooks.get(hook_type) {
            Some(h) => h,
            None => &Vec::new(),
        };

        let mut output = String::new();
        for script in hooks {
            let mut child = Command::new("sh")
                .arg("-c")
                .arg(script)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .with_context(|| format!("Failed to spawn hook script: {}", script))?;

            // Write the context as JSON to the child's stdin.
            if let Some(mut stdin) = child.stdin.take() {
                let context_json = serde_json::to_string(&context)?;
                tokio::spawn(async move {
                    let _ = stdin.write_all(context_json.as_bytes()).await;
                });
            }

            let output_result = child.wait_with_output().await?;
            if !output_result.status.success() {
                let err = String::from_utf8_lossy(&output_result.stderr);
                anyhow::bail!("Hook script failed: {}: {}", script, err);
            }
            let out = String::from_utf8_lossy(&output_result.stdout);
            output.push_str(&out);
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_hooks_run() {
        // We'll test with a simple echo command.
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "preTool".to_string(),
            vec!["echo 'hello'".to_string()],
        );
        let hooks = Hooks::new(settings);
        let context = json!({ "tool": "test", "args": {} });
        let output = hooks.run("preTool", context).await.unwrap();
        assert_eq!(output.trim(), "hello");
    }
}
