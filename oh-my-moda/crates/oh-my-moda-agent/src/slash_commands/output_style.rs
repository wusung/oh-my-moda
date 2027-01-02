//! `/output-style` 共用邏輯（REQ-075 FR-075-02／FR-075-07）：互動路徑與 `--print` 路徑共用
//! 「列出風格」「解析風格名（不分大小寫）」「寫入 `.claude/settings.local.json`」。

use oh_my_moda_config::output_style::OutputStyleSet;
use serde_json::{Map, Value};
use std::path::PathBuf;

/// 列出可用風格，以 `*` 標示目前風格。
pub fn list_output_styles(styles: &OutputStyleSet, current: &str) -> String {
    let mut out = String::from("Output styles (* = current):\n");
    for style in styles.list() {
        let marker = if style.name == current { "* " } else { "  " };
        let desc = style.description.as_deref().map(|d| format!(" — {}", d)).unwrap_or_default();
        out.push_str(&format!("{}{}{}\n", marker, style.name, desc));
    }
    out
}

/// 解析指令輸入的風格名（不分大小寫），回傳正式名稱；找不到時回傳錯誤訊息。
pub fn resolve_output_style(styles: &OutputStyleSet, requested: &str) -> Result<String, String> {
    styles.find(requested).map(|s| s.name.clone()).ok_or_else(|| {
        format!("Unknown output style: {requested}. Run /output-style to list available styles.")
    })
}

/// 將 `outputStyle` 寫入目前目錄的 `.claude/settings.local.json`，保留其他欄位（AC-075-01）。
pub fn write_output_style_local_settings(value: &str) -> anyhow::Result<()> {
    oh_my_moda_config::restricted::check_write().map_err(anyhow::Error::msg)?;
    let path = PathBuf::from(".claude/settings.local.json");
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut root = if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        serde_json::from_str::<Map<String, Value>>(&content).unwrap_or_default()
    } else {
        Map::new()
    };
    root.insert("outputStyle".to_string(), Value::String(value.to_string()));
    std::fs::write(&path, serde_json::to_string_pretty(&Value::Object(root))?)?;
    Ok(())
}
