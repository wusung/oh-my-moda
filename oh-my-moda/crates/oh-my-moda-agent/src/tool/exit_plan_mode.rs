use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use std::sync::Arc;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::io::IsTerminal;
use crate::plan_mode::{PlanModeState, PlanSeq};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// ExitPlanMode tool: submits a plan for approval (FR-203-03).
pub struct ExitPlanMode {
    settings: Arc<Settings>,
    plan_mode: PlanModeState,
    session_id: String,
    seq: PlanSeq,
}

impl ExitPlanMode {
    pub fn new(settings: Arc<Settings>, plan_mode: PlanModeState, session_id: String, seq: PlanSeq) -> Self {
        Self { settings, plan_mode, session_id, seq }
    }

    /// Expand `~` to `$HOME` in a directory path, mirroring existing behaviour.
    fn expand_plans_dir(&self, plans_dir: &str) -> String {
        if plans_dir.starts_with("~/") {
            if let Some(home) = env::var_os("HOME") {
                let mut path = PathBuf::from(home);
                path.push(&plans_dir[2..]);
                return path.to_string_lossy().to_string();
            }
        }
        plans_dir.to_string()
    }

    /// Ensure plans directory exists with mode 0700.
    fn ensure_plans_dir(&self, plans_dir: &str) -> anyhow::Result<()> {
        fs::create_dir_all(plans_dir)?;
        #[cfg(unix)]
        {
            let metadata = fs::metadata(plans_dir)?;
            let mut perms = metadata.permissions();
            perms.set_mode(0o700);
            fs::set_permissions(plans_dir, perms)?;
        }
        Ok(())
    }

    /// Write the plan file as `<session-id>-<seq>.md` with mode 0600 (FR-203-03, NFR-203-01).
    fn write_plan_file(&self, plans_dir: &str, plan: &str) -> anyhow::Result<String> {
        let seq = self.seq.next();
        let filename = format!("{}-{}.md", self.session_id, seq);
        let filepath = format!("{}/{}", plans_dir, filename);
        fs::write(&filepath, plan)?;
        #[cfg(unix)]
        {
            let metadata = fs::metadata(&filepath)?;
            let mut perms = metadata.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&filepath, perms)?;
        }
        Ok(filepath)
    }

    /// Interactive approval UI on a TTY; skipped entirely on non-TTY (NFR-203-03, FR-203-07).
    /// Returns the selected permission mode, or `None` if the user chose keep-planning.
    fn prompt_approval(&self, plan: &str) -> io::Result<Option<PermissionMode>> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            // Non-interactive (e.g. --print): do not block, return plan content only.
            return Ok(None);
        }

        println!();
        println!("Plan submitted for approval:");
        println!("============================");
        println!("{}", plan);
        println!("============================");
        println!();
        println!("Approval options:");
        println!("  1. accept-auto    - Approve and switch to AcceptEdits mode");
        println!("  2. accept-manual  - Approve and switch to Manual mode");
        if self.settings.permissions.mode == PermissionMode::BypassPermissions {
            println!("  3. accept-bypass  - Approve and switch to BypassPermissions mode");
        }
        println!("  k. keep-planning  - Keep planning, do not approve (return feedback to model)");
        print!("\nSelect option: ");
        io::stdout().flush()?;

        let mut input = String::new();
        oh_my_moda_ui::stdin_gate::read_line(&mut input)?;
        let choice = input.trim();

        let mode = match choice {
            "1" | "accept-auto" => Some(PermissionMode::AcceptEdits),
            "2" | "accept-manual" => Some(PermissionMode::Manual),
            "3" | "accept-bypass" => Some(PermissionMode::BypassPermissions),
            "k" | "keep-planning" => None,
            _ => {
                println!("Invalid choice; keeping plan mode.");
                None
            }
        };

        if let Some(m) = &mode {
            println!("Plan approved. Switching to {:?} mode.", m);
        } else {
            println!("Plan mode continues. Use ExitPlanMode again when ready.");
        }

        Ok(mode)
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

        // Get plans directory from settings or use default (~/.moda/plans).
        let plans_dir = if self.settings.permissions.plans_directory.is_empty() {
            "~/.moda/plans".to_string()
        } else {
            self.expand_plans_dir(&self.settings.permissions.plans_directory)
        };

        // Create directory (0700) before writing the plan file (FR-203-03).
        self.ensure_plans_dir(&plans_dir)?;

        // Hook matcher `ExitPlanMode` runs before the plan file write (OQ-3).
        // The loop invokes hooks prior to tool.invoke; here we proceed to write.

        // Write plan file: <session-id>-<seq>.md, mode 0600 (FR-203-03, NFR-203-01).
        let filepath = self.write_plan_file(&plans_dir, plan)?;

        // Interactive approval UI (FR-203-03, OQ-2). On non-TTY this returns
        // None and the plan content is returned as output (FR-203-07).
        let selected = self.prompt_approval(plan)?;

        match selected {
            Some(mode) => {
                // Approval = switch permission mode (FR-203-04).
                self.plan_mode.set(mode);
                Ok(json!({
                    "status": "plan_approved",
                    "message": format!("Plan approved. Session switched to {:?} mode.", mode),
                    "plan_file": filepath,
                    "plan_content": plan,
                    "permission_mode": format!("{:?}", mode),
                }))
            }
            None => {
                // Keep-planning: return feedback to model (FR-203-03).
                self.plan_mode.set(PermissionMode::Plan);
                Ok(json!({
                    "status": "keep_planning",
                    "message": "User chose to keep planning. Continue refining the plan and call ExitPlanMode again when ready.",
                    "plan_file": filepath,
                    "plan_content": plan,
                    "permission_mode": "plan",
                }))
            }
        }
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
