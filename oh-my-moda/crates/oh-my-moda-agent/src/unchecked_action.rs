//! REQ-124（SA-133）：auto mode 無法核實動作時，`-p`／SDK 執行以失敗結束。
//!
//! 對齊 Claude Code 2.1.337：`claude -p` 與 SDK 執行在 auto mode 無法核實某個動作
//! （分類器失敗、無法判定）時，結果 `is_error: true` 且退出碼 1；
//! `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` 退回舊行為。
//!
//! 分類器閘門（`classifier::classifier_gate`，只在 auto mode 呼叫）於失敗時呼叫
//! [`record`]；`-p` 路徑在執行結束後以 [`take`] 取出第一筆記錄決定結束狀態。
//! 互動會話不讀取此記錄，因此不受影響（FR-124-03）。記錄為行程層級：
//! 一次 `-p` 執行只有一個 session，子代理的無法核實動作同樣使整次執行失敗。

use std::sync::Mutex;

/// 停用本規則的環境變數（FR-124-02）。
pub const DISABLE_ENV: &str = "CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR";

/// 結果信封與 stderr 中可辨識的訊號前綴（FR-124-04）。
pub const SIGNAL: &str = "auto mode could not verify action";

/// 一筆無法核實的動作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncheckedAction {
    /// 工具名稱（含指令摘要時為 `Bash(cmd)` 形式）。
    pub tool: String,
    /// 分類器失敗訊息（含模型名、失敗類別與指引，FR-180-06）。
    pub detail: String,
}

impl UncheckedAction {
    /// 可辨識的錯誤訊息：`auto mode could not verify action <tool>: <detail>`。
    pub fn message(&self) -> String {
        format!("{SIGNAL} {}: {}", self.tool, self.detail)
    }
}

static FIRST: Mutex<Option<UncheckedAction>> = Mutex::new(None);

/// 記錄一筆無法核實的動作；只保留第一筆（後續動作不覆寫）。
pub fn record(tool: &str, detail: &str) {
    let mut slot = FIRST.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        *slot = Some(UncheckedAction { tool: tool.to_string(), detail: detail.to_string() });
    }
}

/// 取出並清除記錄。
pub fn take() -> Option<UncheckedAction> {
    FIRST.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// 環境變數值是否為真（`1`／`true`／`yes`／`on`，不分大小寫，前後空白忽略）。
pub fn is_truthy(value: Option<&str>) -> bool {
    matches!(
        value.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        Some("1" | "true" | "yes" | "on")
    )
}

/// 本規則是否被環境變數停用（FR-124-02）。
pub fn disabled() -> bool {
    is_truthy(oh_my_moda_config::env::lookup_env(DISABLE_ENV).as_deref())
}

/// `-p` 執行結束時應回報的無法核實動作：有記錄且未停用時回傳 Some。
pub fn take_failure() -> Option<UncheckedAction> {
    let recorded = take();
    if disabled() { None } else { recorded }
}

#[cfg(test)]
mod tests;
