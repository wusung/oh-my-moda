//! StatusLine 設定區段與共用寫入邏輯（REQ-076 / FR-076-01）。
//!
//! 定義 `statusLine` 設定區段結構，並提供 CLI 子命令與 `/statusline`
//! 斜線指令共用的 settings 寫入／腳本產生邏輯：領域邏輯置於本庫，
//! CLI 僅負責參數解析與輸出分派。

use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// `statusLine` 設定區段頂層（JSON 鍵為 camelCase，與 settings.json 對齊）。
#[derive(Debug, Deserialize, Clone, Default, PartialEq, Eq)]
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

/// statusLine 旁站腳本路徑：與 settings 檔同目錄，名為 statusline.sh。
pub fn statusline_script_path(settings_path: &Path) -> PathBuf {
    settings_path
        .parent()
        .unwrap_or(Path::new("."))
        .join("statusline.sh")
}

/// 讀取 settings 檔頂層 JSON 物件；檔案不存在時回傳空物件。
pub fn read_settings_object(path: &Path) -> Result<Map<String, Value>, String> {
    if !crate::link_registry::exists(path) {
        return Ok(Map::new());
    }
    let content = crate::link_registry::read_to_string(path)
        .map_err(|e| format!("無法讀取 {}：{e}", path.display()))?;
    let value: Value = serde_json::from_str(&content).map_err(|e| {
        format!(
            "{} 不是合法的 JSON（{}）；為避免破壞手寫設定，未自動修改",
            path.display(),
            e
        )
    })?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(format!("{} 的頂層必須是 JSON 物件", path.display())),
    }
}

/// 寫入可執行的 shell 腳本，stdout 原樣輸出 description。
#[cfg(unix)]
pub fn write_status_line_script(path: &Path, description: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let escaped = description.replace('\'', "'\\''");
    let content = format!("#!/bin/sh\necho '{escaped}'\n");
    fs::write(path, content).map_err(|e| format!("無法寫入腳本 {}：{e}", path.display()))?;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    Ok(())
}

#[cfg(not(unix))]
pub fn write_status_line_script(path: &Path, description: &str) -> Result<(), String> {
    let escaped = description.replace('\'', "'\\''");
    let content = format!("#!/bin/sh\necho '{escaped}'\n");
    fs::write(path, content).map_err(|e| format!("無法寫入腳本 {}：{e}", path.display()))?;
    Ok(())
}

/// 寫入/更新 settings 檔的 statusLine 區段（JSON round-trip，保留其他鍵）
/// 並產生旁站腳本，回傳腳本路徑。
pub fn write_status_line(settings_path: &Path, description: &str) -> Result<PathBuf, String> {
    crate::restricted::check_write()?;
    let mut root = read_settings_object(settings_path)?;
    let script_path = statusline_script_path(settings_path);
    write_status_line_script(&script_path, description)?;
    root.insert(
        "statusLine".to_string(),
        json!({
            "type": "command",
            "command": script_path.to_string_lossy().to_string(),
            "padding": 0,
            "refreshInterval": 0,
            "hideVimModeIndicator": false,
        }),
    );
    let content = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("無法序列化 settings：{e}"))?;
    if let Some(parent) = settings_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立目錄 {}：{e}", parent.display()))?;
        }
    }
    fs::write(settings_path, content)
        .map_err(|e| format!("無法寫入 {}：{e}", settings_path.display()))?;
    Ok(script_path)
}

/// 從 settings 檔移除 statusLine 區段（及旁站腳本）。回傳是否有移除。
pub fn remove_status_line(settings_path: &Path) -> Result<bool, String> {
    crate::restricted::check_write()?;
    if !crate::link_registry::exists(settings_path) {
        return Ok(false);
    }
    let mut root = read_settings_object(settings_path)?;
    let removed = root.remove("statusLine").is_some();
    if removed {
        let _ = fs::remove_file(statusline_script_path(settings_path));
        let content = serde_json::to_string_pretty(&Value::Object(root))
            .map_err(|e| format!("無法序列化 settings：{e}"))?;
        fs::write(settings_path, content)
            .map_err(|e| format!("無法寫入 {}：{e}", settings_path.display()))?;
    }
    Ok(removed)
}
