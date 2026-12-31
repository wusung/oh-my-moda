//! 載入報告（來源、警告）與已印警告的紀錄。

use std::path::PathBuf;
use super::Settings;
use crate::permission_rules::PermissionRuleIssue;

/// 來源設定檔（用於警告與 `/permissions` 顯示）。
#[derive(Debug, Clone)]
pub struct SettingsSource {
    /// "managed" | "user" | "project" | "local" | "custom"
    pub layer: String,
    pub path: PathBuf,
}

/// `load_with_report` 的回傳值：settings 本體加上規則驗證報告。
#[derive(Debug)]
pub struct SettingsReport {
    pub settings: Settings,
    /// 被略過的無效規則（FR-116-04/05）。
    pub issues: Vec<PermissionRuleIssue>,
    /// 非規則性警告（例如 managed 檔無法解析）。
    pub warnings: Vec<String>,
    /// 實際讀取的 settings 檔案（layer 標籤 + 路徑）。
    pub sources: Vec<SettingsSource>,
}

/// 已印出過的警告行（process 級去重）。確保每條問題規則每次啟動至多輸出一條，
/// 不因多次 `load_with_report` 呼叫而洗版（D-007 (d)）。
static PRINTED_WARNINGS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

impl SettingsReport {
    /// 同 [`SettingsReport::warning_lines`]，但同一行程內相同內容只回傳一次。
    pub fn warning_lines_once(&self) -> Vec<String> {
        let set = PRINTED_WARNINGS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
        self.warning_lines().into_iter().filter(|l| guard.insert(l.clone())).collect()
    }
}

impl SettingsReport {
    /// 把警告分成（設定區段或值無效, 其他）；`ommd doctor` 分開列出（REQ-289 FR-289-02）。
    pub fn invalid_and_other_warnings(&self) -> (Vec<&String>, Vec<&String>) {
        self.warnings.iter().partition(|w| w.contains("settings 區段無法解析（"))
    }

    /// 逐筆 warning 行（stderr 用）。
    pub fn warning_lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .warnings
            .iter()
            .map(|w| format!("warning: {w}"))
            .collect();
        for i in &self.issues {
            out.push(format!(
                "warning: permission rule not in effect: '{}' (layer: {}, source: {}): {}; 此規則不生效，請修正或移除後重新啟動",
                i.rule, i.layer, i.source, i.reason
            ));
        }
        out
    }
}
