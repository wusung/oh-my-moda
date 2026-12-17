//! StatusLine 設定區段（REQ-076 / FR-076-01）。
//!
//! 定義 `statusLine` 設定區段：`type`、`command`、`padding`、`refreshInterval`、
//! `hideVimModeIndicator`。所有欄位皆可選、缺省為安全預設（未設定
//! `command` 時不啟動腳本）。

use serde::Deserialize;

/// `statusLine` 設定區段頂層（JSON 鍵為 camelCase，與 settings.json 對齊）。
#[derive(Debug, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatusLineSettings {
    /// 命令類型；目前僅支援 `command`。
    #[serde(default)]
    pub r#type: String,
    /// 要執行的 shell 命令/腳本。
    #[serde(default)]
    pub command: String,
    /// 額外水平間距（預設 0）。
    #[serde(default)]
    pub padding: usize,
    /// 除事件觸發外每 N 秒重跑（最小 1；未設定則僅事件觸發）。
    #[serde(default)]
    pub refresh_interval: u64,
    /// 隱藏內建 `-- INSERT --` 指示。
    #[serde(default)]
    pub hide_vim_mode_indicator: bool,
}

#[cfg(test)]
mod tests;

impl StatusLineSettings {
    /// 回傳有效的重跑間隔（最小 1 秒；未設定或小於 1 視為 1）。
    pub fn effective_refresh_interval(&self) -> u64 {
        if self.refresh_interval < 1 {
            1
        } else {
            self.refresh_interval
        }
    }
}
