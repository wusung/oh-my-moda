//! D-264（FR-063-06）：檢查 `plugin.json` 與 `marketplace.json`。
//!
//! `marketplace.json` 目前沒有解析定義可沿用（SA-083），只檢查 JSON 語法。

use super::Report;
use oh_my_moda_agent::plugin::manifest;
use serde_json::Value;
use std::io::ErrorKind;
use std::path::Path;

const MANIFEST_DIR: &str = ".claude-plugin";
const MARKETPLACE: &str = "marketplace.json";
const PLUGIN: &str = "plugin.json";

/// 檢查外掛目錄的所有清單；回傳是否有任何清單。
pub(super) fn check_dir(root: &Path, report: &mut Report) -> bool {
    let mut found = false;
    for name in [PLUGIN, MARKETPLACE] {
        let file = root.join(MANIFEST_DIR).join(name);
        // 不跟隨連結：懸空連結也算存在，由讀取回報錯誤，不當成沒有清單。
        if matches!(std::fs::symlink_metadata(&file), Err(e) if e.kind() == ErrorKind::NotFound) {
            continue;
        }
        found = true;
        check_file(&file, report);
    }
    found
}

/// 檢查單一清單檔，不看同目錄的其他清單。
pub(super) fn check_file(file: &Path, report: &mut Report) {
    let shown = file.display();
    let content = match read(file) {
        Ok(content) => content,
        Err(e) => return report.errors.push(format!("Error: PLG_VALIDATE_READ 無法讀取 '{shown}'：{e}")),
    };
    let value: Value = match serde_json::from_str(&content) {
        Ok(value) => value,
        Err(e) => {
            return report.errors.push(format!(
                "Error: PLG_VALIDATE_JSON '{shown}' 語法錯誤（line {}, column {}）：{e}",
                e.line(),
                e.column()
            ));
        }
    };
    if is_marketplace(file, &value) {
        return;
    }
    let found = manifest::check(&value);
    report.errors.extend(found.errors.iter().map(|e| format!("Error: PLG_VALIDATE_FIELD '{shown}' {e}")));
    report.warnings.extend(found.warnings.iter().map(|w| format!("warning: '{shown}' {w}")));
}

/// 只讀一般檔案，避免卡在具名管道。
fn read(file: &Path) -> std::io::Result<String> {
    if !std::fs::metadata(file)?.is_file() {
        return Err(std::io::Error::other("不是一般檔案"));
    }
    std::fs::read_to_string(file)
}

/// 依檔名判斷；其他檔名則與 CC 相同，有 `plugins` 就是 marketplace 清單。
fn is_marketplace(file: &Path, value: &Value) -> bool {
    match file.file_name().and_then(|n| n.to_str()) {
        Some(MARKETPLACE) => true,
        Some(PLUGIN) => false,
        _ => value.get("plugins").is_some(),
    }
}
