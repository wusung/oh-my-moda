//! `/output-style` 共用邏輯（REQ-075 FR-075-02／FR-075-07）：互動路徑與 `--print` 路徑共用
//! 「列出風格」「解析風格名（不分大小寫）」「寫入 `.claude/settings.local.json`」。

use oh_my_moda_config::json_object;
use oh_my_moda_config::output_style::OutputStyleSet;
use serde_json::Value;
use std::path::Path;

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
/// 原檔無法安全解讀、或路徑是符號連結時不寫入（D-410）。
pub fn write_output_style_local_settings(value: &str) -> anyhow::Result<()> {
    let dir = Path::new(".claude");
    let path = dir.join("settings.local.json");
    json_object::reject_links(dir, &path)?;
    let mut root = json_object::read_object_or_empty(&path)?;
    root.insert("outputStyle".to_string(), Value::String(value.to_string()));
    json_object::write_atomic(dir, &path, &root)?;
    Ok(())
}
