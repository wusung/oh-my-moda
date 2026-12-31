//! `/permission-mode` 斜線命令（D-161，與 D-159 同一張 PR）。
//!
//! 可在會話中切換的模式：`default`（別名 `manual`）、`acceptEdits`、`plan`、`auto`，
//! 以及舊值 `accept`（等同 `acceptEdits`）。`bypassPermissions` 與 `dontAsk` 不能在會話中切換，
//! 必須用啟動旗標 `--permission-mode` 指定。`auto` 在 auto-mode 閘門啟用時也不切換。

use oh_my_moda_config::permission_mode::PermissionMode;
use crate::agent::Agent;
use anyhow::Result;

/// 可在會話中切換的模式名稱（不分大小寫）。
const SWITCHABLE: &[&str] = &["default", "manual", "acceptedits", "plan", "auto", "accept"];
/// 不可在會話中切換的模式（需用 `--permission-mode` 啟動旗標）。
const LOCKED: &[&str] = &["bypasspermissions", "dontask"];
/// 無效名稱時列出的合法值（Claude Code camelCase 形式，與舊值 accept）。
const VALID_SWITCHABLE: &str =
    "'default', 'manual', 'acceptEdits', 'plan', 'auto', 'accept'";

/// 處理 `/permission-mode [mode]`。
///
/// 無參數時回傳目前模式；帶參數時切換模式。不可切換的模式與閘門擋下的 `auto`
/// 皆保留原模式並回說明訊息。
pub async fn handle_permission_mode(
    parts: Vec<&str>,
    agent: &mut Agent,
) -> Result<Option<String>> {
    if parts.len() == 1 {
        // 查詢目前模式
        return Ok(Some(format!(
            "Current permission mode: {:?}",
            agent.plan_mode.get()
        )));
    }
    if parts.len() > 2 {
        return Ok(Some("Too many arguments for /permission-mode".to_string()));
    }

    let requested = parts[1];
    let lower = requested.to_ascii_lowercase();

    // 不可在會話中切換的模式。
    if LOCKED.iter().any(|m| m == &lower) {
        return Ok(Some(format!(
            "Permission mode '{requested}' cannot be changed in-session; \
             set it with the --permission-mode startup flag instead."
        )));
    }

    // 無效名稱：模式不變，錯誤訊息列出可切換的名稱。
    if !SWITCHABLE.iter().any(|m| m == &lower) {
        return Ok(Some(format!(
            "invalid permission mode \"{requested}\": expected one of {VALID_SWITCHABLE}"
        )));
    }

    // auto 閘門：已啟用時不切換，說明來源並保留原模式。
    if lower == "auto" && agent.settings.disable_auto_gate.enabled {
        let source = agent.settings
            .disable_auto_gate
            .source
            .as_deref()
            .unwrap_or("unknown");
        return Ok(Some(format!(
            "Permission mode 'auto' is disabled by the auto-mode gate (source: {source}); \
             mode unchanged."
        )));
    }

    let new_mode = PermissionMode::from_str_value(requested)
        .expect("switchable value already validated above");
    agent.plan_mode.set(new_mode);
    Ok(Some(format!("Permission mode set to: {:?}", new_mode)))
}

#[cfg(test)]
mod tests;
