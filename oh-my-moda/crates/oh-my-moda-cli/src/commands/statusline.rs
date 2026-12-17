//! `ommd statusline` — 設定與查詢 statusLine（REQ-076 / FR-076-05）。
//!
//! `/statusline <描述>`：根據描述產生腳本並寫入 `statusLine` 設定區段；
//! `/statusline delete|clear|remove`：從設定中移除 `statusLine`。

use crate::*;
use clap::Args;
use oh_my_moda_config::permission_rules::writable_settings_path;
use serde_json::{json, Value};
use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// `ommd statusline <描述>|delete|clear|remove` 參數。
#[derive(Debug, Args)]
pub(crate) struct StatusLineArgs {
    /// 狀態列腳本描述（與 Claude Code `/statusline` 語意一致）；
    /// 省略或為 delete/clear/remove 時表示移除。
    #[arg(value_name = "DESCRIPTION")]
    pub(crate) description: Option<String>,
}

/// 執行 `ommd statusline` 子命令。
pub(crate) fn run(args: StatusLineArgs) {
    let description = match args.description.as_deref() {
        Some("delete") | Some("clear") | Some("remove") | None => {
            match remove_status_line() {
                Ok(true) => println!("statusLine 已從設定中移除。"),
                Ok(false) => println!("設定中原本無 statusLine，無須移除。"),
                Err(e) => eprintln!("移除 statusLine 失敗：{e}"),
            }
            return;
        }
        Some(desc) => desc.to_string(),
    };

    match write_status_line(&description) {
        Ok(()) => println!("statusLine 已設定：{description}"),
        Err(e) => eprintln!("寫入 statusLine 失敗：{e}"),
    }
}

/// 根據描述產生腳本並寫入 settings 檔的 statusLine 區段（JSON round-trip，保留其他鍵）。
fn write_status_line(description: &str) -> Result<(), String> {
    let path = writable_settings_path();
    let mut root = if path.exists() {
        read_json_object(&path)?
    } else {
        serde_json::Map::new()
    };
    let script_path = script_path_for(&path);
    write_script_file(&script_path, description)?;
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
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立目錄 {}：{e}", parent.display()))?;
        }
    }
    std::fs::write(&path, content).map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    Ok(())
}

/// 從 settings 檔移除 statusLine 區段（及其腳本）。回傳是否有移除。
fn remove_status_line() -> Result<bool, String> {
    let path = writable_settings_path();
    if !path.exists() {
        return Ok(false);
    }
    let mut root = read_json_object(&path)?;
    let removed = root.remove("statusLine").is_some();
    if removed {
        let _ = std::fs::remove_file(script_path_for(&path));
        let content = serde_json::to_string_pretty(&Value::Object(root))
            .map_err(|e| format!("無法序列化 settings：{e}"))?;
        std::fs::write(&path, content).map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    }
    Ok(removed)
}

/// statusLine 腳本檔路徑：與 settings 檔同目錄，名為 statusline.sh。
fn script_path_for(settings_path: &std::path::Path) -> PathBuf {
    settings_path
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .join("statusline.sh")
}

/// 寫入可執行的 shell 腳本，內容為原樣輸出描述。
#[cfg(unix)]
fn write_script_file(path: &PathBuf, description: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let escaped = description.replace('\'', "'\\''");
    let content = format!("#!/bin/sh\necho '{escaped}'\n");
    std::fs::write(path, content).map_err(|e| format!("無法寫入腳本 {}：{e}", path.display()))?;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755));
    Ok(())
}

#[cfg(not(unix))]
fn write_script_file(path: &PathBuf, description: &str) -> Result<(), String> {
    let escaped = description.replace('\'', "'\\''");
    let content = format!("#!/bin/sh\necho '{escaped}'\n");
    std::fs::write(path, content).map_err(|e| format!("無法寫入腳本 {}：{e}", path.display()))?;
    Ok(())
}

/// 讀取 settings 檔頂層 JSON 物件。
fn read_json_object(path: &std::path::Path) -> Result<serde_json::Map<String, Value>, String> {
    let content = std::fs::read_to_string(path)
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
