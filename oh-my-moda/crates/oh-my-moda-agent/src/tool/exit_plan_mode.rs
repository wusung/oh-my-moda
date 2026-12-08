use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;
use std::env;
use std::fs;
use std::time::SystemTime;
use uuid::Uuid;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// ExitPlanMode tool: submits a plan for approval
pub struct ExitPlanMode {
    settings: Arc<Settings>,
}

impl ExitPlanMode {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings }
    }
}

#[async_trait]
impl super::Tool for ExitPlanMode {
    fn name(&self) -> &'static str {
        "ExitPlanMode"
    }

    fn description(&self) -> &'static str {
        "Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "plan": {
                    "type": "string",
                    "description": "The plan to submit for approval"
                }
            },
            "required": ["plan"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let plan = args.get("plan")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'plan' argument"))?;
        eprintln!("ExitPlanMode invoke called with plan: {}", plan);

        // Get plans directory from settings or use default
        let plans_dir = &self.settings.permissions.plans_directory;

        // Expand ~ to home directory
        let plans_dir = if plans_dir.starts_with("~/") {
            if let Some(home) = env::var_os("HOME") {
                let mut path = std::path::PathBuf::from(home);
                path.push(&plans_dir[2..]);
                path.to_string_lossy().to_string()
            } else {
                plans_dir.clone()
            }
        } else {
            plans_dir.clone()
        };

        // Create directory if it doesn't exist
        let _ = fs::create_dir_all(&plans_dir);

        // Generate a unique filename using session ID and timestamp
        let session_id = Uuid::new_v4();
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis();
        let filename = format!("{}-{}.md", session_id, timestamp);
        let filepath = format!("{}/{}", plans_dir, filename);

        // Write the plan to file
        let _ = fs::write(&filepath, plan);

        // Set file permissions to 0600 (owner read/write only)
        #[cfg(unix)]
        let _ = fs::metadata(&filepath)
            .and_then(|metadata| {
                let mut perms = metadata.permissions();
                perms.set_mode(0o600);
                fs::set_permissions(&filepath, perms)
            });

        // Return the plan file info for the model to present to user
        Ok(json!({
            "status": "plan_submitted",
            "message": "Plan submitted for approval. Please review and choose an option:",
            "plan_file": filepath,
            "plan_content": plan,
            "approval_options": [
                "accept-auto", // Use AcceptEdits mode
                "accept-manual", // Use Manual mode with per-item approval
                "keep-planning" // Continue planning
            ]
        }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}