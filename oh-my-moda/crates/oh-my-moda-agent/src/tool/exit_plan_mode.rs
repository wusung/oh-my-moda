use crate::loop_helpers::{show_question, wait_if_escaped};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_ui::stdin_gate;
use std::sync::Arc;
use std::fs;
use std::io::{self, Write};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use crate::plan_files;
use crate::plan_mode::{PlanModeState, PlanSeq};
use crate::prompt_text::{prompt_text, INDENT};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

/// Keep-planning tool_result text (AC-203-03：「使用者要求繼續規劃：<回饋>」).
pub fn keep_planning_message(feedback: &str) -> String {
    if feedback.is_empty() {
        "User chose to keep planning. Continue refining the plan and call ExitPlanMode again when ready.".to_string()
    } else {
        format!("User chose to keep planning: {feedback}. Continue refining the plan and call ExitPlanMode again when ready.")
    }
}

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

    /// 同一個工具改用這個會話 ID 命名計畫檔；序號沿用（REQ-203 FR-203-03）。
    pub(crate) fn bound(&self, session_id: &str) -> Self {
        Self::new(self.settings.clone(), self.plan_mode.clone(), session_id.to_string(), self.seq.clone())
    }

    /// 本 session 計畫檔的目錄與檔名開頭（D-135：不算受保護路徑）。
    pub(crate) fn plan_files(&self) -> Option<(PathBuf, String)> {
        let dir = resolve_plans_dir(&self.settings.permissions.plans_directory).ok()?;
        Some((dir, self.session_id.clone()))
    }

    /// Create the plans directory (0700) only when it does not exist yet.
    /// An existing directory is never chmod-ed (PM 2026-12-20 疑點 5): if the user's
    /// directory is not writable, the plan-file write below fails and the error
    /// reaches the tool_result while the mode stays unchanged (AC-203-04).
    fn ensure_plans_dir(&self, plans_dir: &str) -> anyhow::Result<()> {
        if Path::new(plans_dir).is_dir() {
            return Ok(());
        }
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(plans_dir)?;
        Ok(())
    }

    /// Write the plan file as `<session-id>-<seq>.md`, created with mode 0600 (FR-203-03, NFR-203-01).
    /// 只建立新檔：已存在的檔名（含符號連結、硬連結）換下一個序號。
    fn write_plan_file(&self, plans_dir: &str, plan: &str) -> anyhow::Result<String> {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        loop {
            let filepath = format!("{}/{}-{}.md", plans_dir, self.session_id, self.seq.next());
            match options.open(&filepath) {
                Ok(mut file) => {
                    file.write_all(plan.as_bytes())?;
                    return Ok(filepath);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Menu labels in display order; the bypass variant only when bypass is the session's base mode.
    fn approval_options(&self) -> Vec<(String, Option<PermissionMode>)> {
        let mut options = vec![
            ("accept-auto    - Approve and switch to AcceptEdits mode".to_string(), Some(PermissionMode::AcceptEdits)),
            ("accept-manual  - Approve and switch to Manual mode (approve each edit)".to_string(), Some(PermissionMode::Manual)),
        ];
        if self.settings.permissions.mode == PermissionMode::BypassPermissions {
            options.push(("accept-bypass  - Approve and switch to BypassPermissions mode".to_string(), Some(PermissionMode::BypassPermissions)));
        }
        options.push(("keep-planning  - Keep planning, do not approve (return feedback to model)".to_string(), None));
        options
    }

    /// Interactive approval UI on a TTY (FR-203-03, OQ-2: arrow keys + Enter); skipped
    /// entirely on non-TTY (NFR-203-03). Returns the selected mode (`None` = keep-planning)
    /// and the user's keep-planning feedback.
    fn prompt_approval(
        plan: &str,
        options: &[(String, Option<PermissionMode>)],
    ) -> io::Result<(Option<PermissionMode>, String)> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Ok((None, String::new()));
        }
        let shown = prompt_text(INDENT, plan); // 第一行也縮排，不能冒充分隔線或提示（D-180）
        let intro = format!(
            "\nPlan submitted for approval:\n============================\n{shown}\n============================\n\n\
             Would you like to proceed? (↑/↓ to move, Enter to select)\n"
        );
        let labels: Vec<String> = options.iter().map(|(l, _)| l.clone()).collect();
        match oh_my_moda_ui::select_menu::select(|| show_question(&intro), &labels)? {
            Some(i) => {
                let m = options[i].1;
                if let Some(mode) = m {
                    println!("Plan approved. Switching to {:?} mode.", mode);
                    return Ok((Some(mode), String::new()));
                }
                // keep-planning：詢問使用者要如何修改
                let mut feedback = String::new();
                stdin_gate::ask_line(
                    || show_question("Tell the model what to change (Enter to skip): "),
                    &mut feedback,
                )?;
                // D-176：回饋不得含控制字元。先移除貼上標記（\x1b[200~/\x1b[201~），否則
                // 只移除控制字元會殘留「[200~」；再移除所有控制字元，避免 Esc／方向鍵混入
                // 送給模型的意見。
                feedback = feedback.replace("\x1b[200~", "").replace("\x1b[201~", "");
                feedback.retain(|c| !c.is_control());
                println!("Plan mode continues.");
                Ok((None, feedback.trim().to_string()))
            }
            None => {
                // 選單被取消（Esc）：中斷回合，不得詢問意見也不當成 keep-planning。
                stdin_gate::report_esc();
                Err(io::Error::other("prompt cancelled"))
            }
        }
    }
}

#[async_trait]
impl super::Tool for ExitPlanMode {
    fn name(&self) -> String {
        "ExitPlanMode".to_string()
    }

    fn description(&self) -> String {
        "Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode. Submitting the plan already asks the user for approval; do not ask separately.".to_string()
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

        // Plans directory: shared resolver with session retention (D-059); empty = ~/.moda/plans.
        let dir = plan_files::plans_dir(&self.settings.permissions.plans_directory)?;
        plan_files::check_contained(&dir)?; // 建立目錄之前先擋，避免經由連結建到工作目錄外
        let plans_dir = dir.to_string_lossy().into_owned();

        // Create directory (0700) before writing the plan file (FR-203-03).
        self.ensure_plans_dir(&plans_dir)?;
        plan_files::check_contained(&dir)?;

        // Hook matcher `ExitPlanMode` runs before the plan file write (OQ-3).
        // The loop invokes hooks prior to tool.invoke; here we proceed to write.

        // Write plan file: <session-id>-<seq>.md, mode 0600 (FR-203-03, NFR-203-01).
        let filepath = self.write_plan_file(&plans_dir, plan)?;

        // Interactive approval UI (FR-203-03, OQ-2). On non-TTY this returns
        // None and the plan content is returned as output (FR-203-07). 詢問跑在
        // spawn_blocking 內，不阻塞 turn 中斷監看（D-176）。
        let options = self.approval_options();
        let plan_owned = plan.to_string();
        let (selected, feedback) = match tokio::task::spawn_blocking(move || {
            ExitPlanMode::prompt_approval(&plan_owned, &options)
        }).await {
            Ok(Ok(result)) => result,
            Ok(Err(e)) => {
                // 詢問被中斷（Ctrl+C / Esc）：等回合中斷確認後回傳錯誤，不得當成 keep-planning。
                wait_if_escaped().await;
                return Err(anyhow::anyhow!("{e}"));
            }
            Err(join_err) => {
                return Err(anyhow::anyhow!("prompt task failed: {join_err}"));
            }
        };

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
                    "message": keep_planning_message(&feedback),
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

#[cfg(test)]
mod tests;
