//! 技能內嵌命令的 PreSkillShellCommand 接線（SA-122）：
//! 對全部命令跑完 hook，再執行未被擋者；擋下時把命令與 hook 名稱印到 stderr，
//! 並顯示非阻擋的 hook 失敗。

use crate::loop_::AgenticLoop;
use crate::skill_catalog::{SkillEntry, SkillSource};
use crate::tool::skill::launch::ShellCommand;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::terminal_output;
use oh_my_moda_hooks::{HookSource, PreSkillShellInput, PreSkillShellOutcome};
use serde_json::Value;

/// 對每條內嵌指令建立 payload 並跑全部 hook，回傳與命令一一對應的結果（SA-122 順序）。
pub(crate) async fn pre_skill_shell_all(
    loop_: &AgenticLoop,
    skill: &SkillEntry,
    commands: &[&ShellCommand],
    invoked_by: &str,
) -> Vec<PreSkillShellOutcome> {
    if !loop_.hooks.has_pre_skill_shell() {
        return commands.iter().map(|_| PreSkillShellOutcome::default()).collect();
    }

    let cwd = crate::exec_cwd::current()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let command_source = if matches!(skill.source, SkillSource::Plugin) {
        "plugin"
    } else {
        "projectSettings"
    };
    let permission_mode = permission_mode_str(&loop_.settings);
    let transcript_path = loop_
        .history_recorder
        .as_ref()
        .and_then(|r| r.transcript_path());

    let tool_use_prefix = uuid::Uuid::new_v4().to_string();
    // 先把全部 tool_use_id 算好，再建立輸入（輸入會借用這個向量，中途不能再 push）。
    let tool_use_ids: Vec<String> = (0..commands.len())
        .map(|index| {
            if invoked_by == "user" {
                // 使用者打 `/名`（slash command）才帶 `:inner:`。
                format!("{tool_use_prefix}:inner:preamble-{index}")
            } else {
                format!("{tool_use_prefix}:preamble-{index}")
            }
        })
        .collect();
    let mut inputs: Vec<PreSkillShellInput<'_>> = Vec::with_capacity(commands.len());
    for (index, command) in commands.iter().enumerate() {
        let agent = loop_.agent_type.as_deref().map(|kind| ("", kind));
        inputs.push(PreSkillShellInput {
            session_id: &loop_.session_id,
            cwd: &cwd,
            transcript_path: transcript_path.as_deref(),
            scratchpad_dir: loop_.scratchpad_dir.as_deref(),
            permission_mode: &permission_mode,
            command_name: &skill.name,
            command_source,
            invoked_by,
            tool_use_id: &tool_use_ids[index],
            command: &command.command,
            agent,
        });
    }

    let mut outcomes: Vec<PreSkillShellOutcome> = Vec::with_capacity(inputs.len());
    for input in inputs {
        outcomes.push(loop_.hooks.run_pre_skill_shell(input).await);
    }
    outcomes
}

/// 擋下命令時，在 stderr 印命令與 hook 名稱（AC-113-03）。
pub(crate) fn hook_block_notice(
    _skill: &SkillEntry,
    command: &ShellCommand,
    outcome: &PreSkillShellOutcome,
) {
    let source = match &outcome.source {
        HookSource::Settings => "設定檔".to_string(),
        HookSource::Plugin(name) => format!("外掛 {name}"),
    };
    terminal_output::print(|| {
        eprintln!(
            "PreSkillShellCommand: blocked command `{}` by hook ({source})",
            command.command
        );
    });
}

/// 顯示非阻擋的 hook 失敗（outcome.failures）。
pub(crate) fn hook_show_failures(
    _skill: &SkillEntry,
    command: &ShellCommand,
    outcome: &PreSkillShellOutcome,
) {
    for failure in &outcome.failures {
        terminal_output::print(|| {
            eprintln!(
                "PreSkillShellCommand: hook failed for `{}`: {failure}",
                command.command
            );
        });
    }
}

fn permission_mode_str(settings: &Settings) -> String {
    let mode = serde_json::to_value(&settings.permissions.mode).ok();
    mode.as_ref()
        .and_then(Value::as_str)
        .unwrap_or("default")
        .to_string()
}
