//! 技能內嵌命令的權限判定與執行（SA-331；REQ-302 FR-302-03～07、10、12）。
//!
//! 與模型呼叫 Bash 用同一套判定、沙箱、逾時與輸出上限，差別只有：不詢問使用者（需要核准就中止）、
//! 不執行 PreToolUse hook、逾時直接停止而不移入背景。所有命令都放行後才開始執行。

use super::pre_tool_hook::HookGate;
use super::tool_permission::{GateCtx, SyncOutcome};
use super::{AgenticLoop, ToolPermission, safety_gate, tool_error};
use crate::session_rules::with_allow;
use crate::skill_catalog::{SkillEntry, SkillSource};
use crate::tool::Tool;
use crate::tool::bash::{BashTool, exit_is_valid};
use crate::tool::skill::SkillTool;
use crate::tool::skill::launch::{Launch, ShellCommand, allow_rules};
use oh_my_moda_config::permission_gate::apply_gate;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::trust::{TrustLevel, project_allow_applies, session_level};
use oh_my_moda_hooks::{PreSkillShellDecision, PreSkillShellInput};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Instant;

mod hook;
use hook::{hook_block_notice, hook_show_failures, pre_skill_shell_all};

const BASH: &str = "bash";
const DISABLED: &str = "[shell command execution disabled by policy]";
const UNTRUSTED: &str = "[shell command not run: this folder is not trusted]";
const NO_OUTPUT: &str = "(Bash completed with no output)";
const NEEDS_APPROVAL: &str = "this command requires approval";

impl AgenticLoop {
    /// `Skill` 工具的執行：內嵌命令需要本會話的權限設定，所以不由工具自己處理。
    pub(super) async fn load_skill(
        &self,
        tool: &Arc<dyn Tool>,
        args: &Value,
    ) -> anyhow::Result<Value> {
        let Some(skill_tool) = tool.as_any().downcast_ref::<SkillTool>() else {
            return tool.invoke(args.clone()).await;
        };
        let call = skill_tool.resolve_call(args).map_err(anyhow::Error::msg)?;
        // Skill 工具呼叫：主會話為 claude，子代理為 other（SA-122 payload）。
        let invoked_by = if self.agent_type.is_some() { "other" } else { "claude" };
        let content = self
            .skill_content(&call.skill, &call.args, invoked_by)
            .await
            .map_err(anyhow::Error::msg)?;
        Ok(call.loaded(content))
    }

    /// 送給模型的技能全文，內嵌命令已換成輸出；`Err` 為中止整個技能的原因。
    /// `invoked_by`：`claude`（Skill 工具）、`user`（`/名`）、子代理 `other`。
    pub(crate) async fn skill_content(
        &self,
        skill: &SkillEntry,
        args: &str,
        invoked_by: &str,
    ) -> Result<String, String> {
        let launch = Launch::new(skill, args);
        let commands = launch.commands();
        if commands.is_empty() {
            return Ok(launch.literal());
        }
        if let Some(note) = self.shell_not_run(skill) {
            commands.iter().for_each(|c| debug(skill, c, note, None));
            return Ok(launch.fill(|_| note.to_string()));
        }
        self.judge_shell(skill, &commands)?;

        // PreSkillShellCommand：全部命令的 hook 跑完，才執行未被擋者（SA-122 順序）。
        let outcomes = pre_skill_shell_all(self, skill, &commands, invoked_by).await;

        // 任何命令回 continue:false 時停整個回合，不執行任何命令。
        if let Some(outcome) = outcomes
            .iter()
            .find(|o| matches!(o.decision, PreSkillShellDecision::Stop(_)))
        {
            if let PreSkillShellDecision::Stop(reason) = &outcome.decision {
                return Err(format!("[not run: blocked by hook: {reason}]"));
            }
        }

        let mut outputs = Vec::with_capacity(commands.len());
        for (command, outcome) in commands.iter().zip(outcomes.iter()) {
            match &outcome.decision {
                PreSkillShellDecision::Deny(reason) => {
                    hook_block_notice(skill, command, outcome);
                    outputs.push(format!("[not run: blocked by hook: {reason}]"));
                }
                PreSkillShellDecision::None | PreSkillShellDecision::Allow => {
                    hook_show_failures(skill, command, outcome);
                    let started = Instant::now();
                    let output = self.run_shell(command).await;
                    debug(
                        skill,
                        command,
                        if output.is_ok() { "done" } else { "failed" },
                        Some(started),
                    );
                    outputs.push(output?);
                }
                PreSkillShellDecision::Stop(_) => unreachable!("已在上面處理 continue:false"),
            }
        }
        let mut outputs = outputs.into_iter();
        Ok(launch.fill(|_| outputs.next().unwrap_or_default()))
    }

    /// 不執行時代入的文字。`-p` 沒有信任詢問，照權限判定執行（FR-302-10）。
    fn shell_not_run(&self, skill: &SkillEntry) -> Option<&'static str> {
        if skill.source == SkillSource::Builtin {
            return None;
        }
        if self.settings.skill_shell_disabled {
            return Some(DISABLED);
        }
        let interactive = !self.settings.permissions.headless;
        if !(skill.from_project && interactive && session_level() == TrustLevel::Untrusted) {
            return None;
        }
        oh_my_moda_config::terminal_output::print(|| {
            eprintln!(
                "Skill {}: shell commands were not run because this folder is not trusted.",
                skill.name
            )
        });
        Some(UNTRUSTED)
    }

    /// 判定所有命令；任何一個沒有放行就回傳中止的訊息。
    fn judge_shell(&self, skill: &SkillEntry, commands: &[&ShellCommand]) -> Result<(), String> {
        let applied = self.session_rules.applied_to(&self.settings);
        let rules = if skill_allow_applies(skill) {
            allow_rules(skill)
        } else {
            let why =
                "its allowed-tools were not applied because this folder itself is not trusted";
            oh_my_moda_config::debug::log("skill", format!("skill {}: {why}", skill.name));
            Vec::new()
        };
        let settings = with_allow(applied.as_ref().unwrap_or(&self.settings), &rules);
        for command in commands {
            let refused = self.shell_refusal(&settings, &command.command);
            debug(
                skill,
                command,
                if refused.is_none() {
                    "allowed"
                } else {
                    "refused"
                },
                None,
            );
            if let Some(reason) = refused {
                return Err(format!(
                    "Shell command permission check failed for pattern \"{}\": {reason}",
                    command.pattern
                ));
            }
        }
        Ok(())
    }

    /// 命令沒有放行時的原因。
    pub(super) fn shell_refusal(&self, settings: &Settings, command: &str) -> Option<String> {
        if self.local_approver.is_some() {
            return Some(NEEDS_APPROVAL.into()); // 內嵌命令不逐次詢問，不能略過本機核准者（REQ-047）
        }
        let Some(bash) = self.tools.get(BASH) else {
            return Some(tool_error::missing_tool_message("Bash"));
        };
        let args = json!({ "command": command });
        let mut hook = HookGate::default();
        hook.loss = bash.loss(&args);
        let ctx = GateCtx::new(BASH, &args, None, &hook);
        let (mode, prompts) = apply_gate(
            self.plan_mode.get(),
            settings.permissions.prompts,
            &settings.disable_bypass_gate,
            &settings.disable_auto_gate,
        );
        let denied = safety_gate::bash_pre_deny_checks(
            BASH,
            &ctx.tool_args,
            settings,
            &ctx.cwd,
            ctx.home.as_deref(),
        );
        let permission = denied.map_or_else(
            || self.gate_sync(&ctx, settings, mode, prompts),
            SyncOutcome::Ready,
        );
        match permission {
            SyncOutcome::Ready(ToolPermission::Allow) => {
                self.check_before_run(BASH, &args, &args, None).err()
            }
            SyncOutcome::Ready(
                ToolPermission::Deny(reason) | ToolPermission::NeedsPrompt(reason, _),
            ) => Some(reason),
            SyncOutcome::Ready(ToolPermission::AutoAsk(loss)) => Some(loss.text),
            SyncOutcome::Ready(
                ToolPermission::ClassifierFailed(_) | ToolPermission::HookAsk(_),
            ) => Some(NEEDS_APPROVAL.into()),
            // auto 模式不送分類器，一律中止（FR-302-12）。
            SyncOutcome::Classify(..) => Some(NEEDS_APPROVAL.into()),
        }
    }

    async fn run_shell(&self, command: &ShellCommand) -> Result<String, String> {
        let failed = |output: String| {
            format!(
                "Shell command failed for pattern \"{}\": {output}",
                command.pattern
            )
        };
        let Some(tool) = self.tools.get(BASH) else {
            return Err(failed(tool_error::missing_tool_message("Bash")));
        };
        let foreground = tool
            .as_any()
            .downcast_ref::<BashTool>()
            .map(|t| Arc::new(t.foreground_only()) as Arc<dyn Tool>);
        let tool = foreground.unwrap_or_else(|| tool.clone());
        let args = json!({ "command": command.command });
        let result = self.invoke_fenced(BASH, &args, tool.invoke(args.clone())).await;
        output_of(&command.command, &result.map_err(|e| failed(format!("{e:#}")))?)
            .map_err(failed)
    }
}

/// 技能自己的 `allowed-tools` 能不能放行命令：專案技能要資料夾本身受信任（D-383、FR-410-03）。
/// 只由上層資料夾取得信任不算。
pub(crate) fn skill_allow_applies(skill: &SkillEntry) -> bool {
    !skill.from_project || project_allow_applies()
}

/// 代入內文的輸出；命令失敗時 `Err` 為要顯示的輸出。
fn output_of(command: &str, result: &Value) -> Result<String, String> {
    let text = |keys: &[&str]| {
        let fields = keys
            .iter()
            .filter_map(|key| result[*key].as_str())
            .map(str::trim_end);
        fields
            .filter(|field| !field.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let status = result["status"]
        .as_i64()
        .and_then(|code| i32::try_from(code).ok());
    if !exit_is_valid(command, status) {
        let output = text(&["stdout", "stderr", "note"]);
        let code = || {
            status.map_or("terminated by a signal".to_string(), |code| {
                format!("exit code {code}")
            })
        };
        return Err(if output.is_empty() {
            code()
        } else {
            format!("[stderr]\n{output}")
        });
    }
    let output = text(&["stdout", "stderr"]);
    Ok(if output.is_empty() {
        NO_OUTPUT.to_string()
    } else {
        output
    })
}

/// `OMMD_DEBUG=1`：記錄命令與判定結果，不記錄輸出（NFR-302-02）。
fn debug(skill: &SkillEntry, command: &ShellCommand, outcome: &str, started: Option<Instant>) {
    if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
        let took = started
            .map(|at| format!(" ({} ms)", at.elapsed().as_millis()))
            .unwrap_or_default();
        oh_my_moda_config::terminal_output::print(|| {
            eprintln!(
                "[debug] skill shell: {}: {:?} → {outcome}{took}",
                skill.name, command.command
            )
        });
    }
}

#[cfg(test)]
mod tests;
