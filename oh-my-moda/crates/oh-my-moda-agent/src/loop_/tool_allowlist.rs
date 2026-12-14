//! REQ-070：--allowed-tools / --disallowed-tools 硬性拒絕。
//! 工具呼叫於執行前比對允許／禁用清單，違規則寫入 guard 與 tool_results
//! 並以 Err 回傳，供呼叫端以 `?` 中止迴路（非零退出）。

use crate::loop_::LoopGuard;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::ToolCall;

/// 比對 --disallowed-tools 與 --allowed-tools（語義與 SA-070 原實作相同：
/// 禁用清單命中即拒；允許清單非空且未命中即拒；皆為 None 則放行）。
/// 違規訊息：`Error: tool "<name>" is disallowed`（與 REQ-070 驗收條件一致）。
pub(super) fn enforce_tools_allowlist(
    tool_call: &ToolCall,
    settings: &Settings,
    guard: &mut LoopGuard,
    tool_results: &mut Vec<String>,
) -> Result<(), anyhow::Error> {
    let name = &tool_call.name;
    let denied = settings
        .disallowed_tools
        .as_ref()
        .map_or(false, |t| t.iter().any(|x| x.eq_ignore_ascii_case(name)))
        || settings
            .allowed_tools
            .as_ref()
            .map_or(false, |t| !t.iter().any(|x| x.eq_ignore_ascii_case(name)));

    if !denied {
        return Ok(());
    }

    let msg = format!(r#"Error: tool "{}" is disallowed"#, name);
    guard.record(&tool_call.name, &tool_call.args, &msg);
    tool_results.push(msg.clone());
    Err(anyhow::anyhow!(msg))
}
