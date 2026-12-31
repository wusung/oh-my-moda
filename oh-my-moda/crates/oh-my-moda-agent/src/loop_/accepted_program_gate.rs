//! SA-117 / REQ-108 AC-108-01：`ommd accept-program` 允許清單接上 Bash 權限閘門。
//!
//! 於 `loop_::permission_gate` 規則評估後套用，把允許清單判定併入 [`RuleDecision`]：
//! - 已受理程式自受理後變更（大小或 SHA-256 不符）→ `Deny`（任何模式皆拒，含 bypass），
//!   請使用者以 `ommd accept-program <path>` 重新受理。
//! - 規則未命中且命令中每個程式皆已受理且相符 → 視同 allow 規則（`decide()` 照 allow 規則處理，
//!   fail-closed 仍鉗制）。
//! - 其餘（已命中 deny／ask／allow 規則、未受理、非 Bash）→ 原規則判定不變。

use oh_my_moda_config::accepted_programs::{self, Verdict};
use oh_my_moda_config::permission_rules::RuleDecision;
use serde_json::Value;
use std::path::Path;

/// 依允許清單調整 Bash 呼叫的規則判定（讀 `accepted_programs::data_file()` 與目前 PATH）。
pub(super) fn apply(tool_name: &str, tool_args: &Value, cwd: &Path, rule: RuleDecision) -> RuleDecision {
    let path_env = std::env::var_os("PATH");
    let judged = apply_with(tool_name, tool_args, cwd, path_env.as_deref(), &accepted_programs::data_file(), rule.clone());
    // `--restricted`：使用者的受理清單不放行任何呼叫，只保留「受理後已變更」的拒絕（SA-050）。
    if oh_my_moda_config::restricted::active() && !matches!(judged, RuleDecision::Deny(_)) {
        return rule;
    }
    judged
}

/// [`apply`] 的可測版本：允許清單檔與 PATH 由呼叫端提供。
pub(super) fn apply_with(
    tool_name: &str,
    tool_args: &Value,
    cwd: &Path,
    path_env: Option<&std::ffi::OsStr>,
    data_file: &Path,
    rule: RuleDecision,
) -> RuleDecision {
    if tool_name != "bash" || matches!(rule, RuleDecision::Deny(_)) {
        return rule;
    }
    let Some(command) = tool_args.get("command").and_then(Value::as_str) else {
        return rule;
    };
    let list = accepted_programs::load(data_file);
    match accepted_programs::check_command(command, cwd, path_env, &list) {
        Verdict::Changed(path) => RuleDecision::Deny(format!(
            "accept-program：{path} 自受理後已變更（大小或 SHA-256 不符），請執行 `ommd accept-program {path}` 重新受理"
        )),
        Verdict::Accepted(paths) if matches!(rule, RuleDecision::Unmatched) => {
            RuleDecision::Allow(format!("accept-program：{}", paths.join(", ")))
        }
        _ => rule,
    }
}

#[cfg(test)]
mod tests;
