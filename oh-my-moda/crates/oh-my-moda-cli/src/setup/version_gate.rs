//! 組織版本閘（REQ-340 FR-340-03～05；SA-403）。
//!
//! managed 設定的 `requiredMinimumVersion`、`requiredMaximumVersion` 限制可啟動的 ommd 版本。
//! 只在啟動時檢查；其他來源的同名鍵與無效的值都忽略，不警告（同 Claude Code）。

use crate::args::{Args, Commands};
use crate::commands::update::version::version_lt;
use oh_my_moda_config::managed_path::managed_settings_path;
use serde_json::Value;

const MINIMUM: &str = "requiredMinimumVersion";
const MAXIMUM: &str = "requiredMaximumVersion";

/// 不合組織版本限制時印出說明並以 1 結束。`main` 在讀取其他設定之前呼叫。
pub(crate) fn exit_if_not_allowed(args: &Args) {
    if can_recover(args.command.as_ref()) {
        return;
    }
    if let Some(problem) = managed().and_then(|settings| problem(crate::ommd_version(), &settings)) {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}

/// 組織允許的最高版本；沒有設定或無效時為 `None`。
pub(crate) fn maximum() -> Option<String> {
    managed().and_then(|settings| limit(&settings, MAXIMUM).map(str::to_string))
}

/// 不受限制的指令（FR-340-03、04）：用來檢查與更新安裝。
pub(super) fn can_recover(command: Option<&Commands>) -> bool {
    matches!(command, Some(Commands::Update | Commands::Install(_) | Commands::Doctor { .. }))
}
}

/// 讀不到或損毀的 managed 檔由載入設定的程式處理。
fn managed() -> Option<Value> {
    let text = oh_my_moda_config::link_registry::read_to_string(&managed_settings_path()?).ok()?;
    serde_json::from_str(&text).ok()
}

fn limit<'a>(settings: &'a Value, key: &str) -> Option<&'a str> {
    settings.get(key)?.as_str().filter(|v| version_lt(v, v).is_ok())
}

fn problem(current: &str, settings: &Value) -> Option<String> {
    let below = |a: &str, b: &str| version_lt(a, b).unwrap_or(false);
    if let Some(min) = limit(settings, MINIMUM).filter(|min| below(current, min)) {
        return Some(format!(
            "ommd 沒有啟動：組織要求的最低版本是 {min}，目前版本是 {current}。\n請依組織核准的方式更新；也可以試試 `ommd update`。"
        ));
    }
    let max = limit(settings, MAXIMUM).filter(|max| below(max, current))?;
    Some(format!(
        "ommd 沒有啟動：組織允許的最高版本是 {max}，目前版本是 {current}。\n請依組織核准的方式安裝核准的版本。"
    ))
}

#[cfg(test)]
mod tests;
