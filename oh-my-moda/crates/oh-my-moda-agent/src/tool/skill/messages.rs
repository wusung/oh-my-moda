//! `Skill` 工具送給模型的文字；逐字依 REQ-291「呼叫結果」表（Claude Code 實測）。

use std::path::Path;

pub(crate) const BLOCKED_BY_RULES: &str = "Skill execution blocked by permission rules";

/// 技能內文的開頭，其後是技能目錄。
pub(crate) const CONTENT_PREFIX: &str = "Base directory for this skill: ";

pub(super) fn launching(name: &str) -> String {
    format!("Launching skill: {name}")
}

pub(super) fn skill_content(dir: &Path, body: &str) -> String {
    format!("{CONTENT_PREFIX}{}\n\n{body}", dir.display())
}

pub(crate) fn already_loaded(name: &str, args: &str) -> String {
    let suffix = if args.is_empty() { String::new() } else { format!(" Arguments: {args}") };
    format!("Skill /{name} is already loaded above; instructions unchanged.{suffix}")
}

pub(super) fn unknown(name: &str) -> String {
    format!("Unknown skill: {name}")
}

pub(super) fn builtin_command(name: &str) -> String {
    format!("{name} is a built-in CLI command, not a skill. Ask the user to run /{name} themselves — it cannot be invoked via the Skill tool.")
}

pub(super) fn model_invocation_disabled(name: &str) -> String {
    format!("Skill {name} cannot be used with Skill tool due to disable-model-invocation. Ask the user to run /{name} themselves — it cannot be invoked via the Skill tool. Do not replicate this skill's workflow by other means — it is reserved for explicit user invocation.")
}

pub(super) fn disabled_by_override(name: &str) -> String {
    format!("Skill {name} is disabled for model invocation in skillOverrides settings")
}

pub(crate) fn needs_approval(name: &str) -> String {
    format!("Execute skill: {name}. The user can add the allow rule Skill({name}) to .claude/settings.local.json to let it run without asking.")
}
