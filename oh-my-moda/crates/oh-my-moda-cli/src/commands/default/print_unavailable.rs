//! `-p` 不可用的斜線指令：印出說明，不執行，也不送給模型（REQ-296 FR-296-03、06；REQ-027 FR-027-04）。

use crate::args::Args;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::{is_user_defined, skill_refusal};
use oh_my_moda_agent::slash_commands::registry::{self, unsupported, PrintKind};
use serde_json::Value;
use std::io::Write;

/// prompt 是不可用的指令時回傳說明；否則回傳 `None`。
/// `disabled`：`--disable-slash-commands`。`safe_mode` 時不看使用者的技能與命令。
pub(super) fn answer(prompt: &str, disabled: bool, safe_mode: bool, agent: &Agent) -> Option<String> {
    let name = registry::prompt_name(prompt)?;
    let unavailable = match registry::find(name) {
        // 審查指令在 Claude Code 屬於技能，停用時原文送給模型。
        Some(command) if disabled => command.print != PrintKind::ForegroundReview,
        Some(command) => command.print == PrintKind::Unavailable,
        None if disabled => unsupported::COMMANDS.contains(&name),
        None => {
            let listed = unsupported::COMMANDS.contains(&name) || unsupported::SKILLS.contains(&name);
            // 使用者有同名的技能或自訂命令時，以使用者的為準。
            listed && (safe_mode || !is_user_defined(agent, name.trim_start_matches('/')))
        }
    };
    if unavailable {
        return Some(format!("{name} isn't available in this environment."));
    }
    // `user-invocable: false`：只有模型能使用（FR-296-04）。
    (!disabled && !safe_mode).then(|| skill_refusal(agent, prompt)).flatten()
}

/// prompt 是不可用的指令時輸出說明並結束行程（結束碼 0）；否則直接返回。
pub(super) fn handle(prompt: &str, args: &Args, agent: &Agent, make_result: &dyn Fn(bool, &str, &str) -> Value) {
    let Some(text) = answer(prompt, args.disable_slash_commands, args.safe_mode, agent) else { return };
    match args.output_format.as_str() {
        "json" | "stream-json" => println!("{}", make_result(false, "success", &text)),
        _ => println!("{text}"),
    }
    let _ = std::io::stdout().flush();
    std::process::exit(0)
}
