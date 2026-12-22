//! REQ-133：`plugin validate` 對外掛根目錄 `bin/` 內含檔案發出 warning（對齊 Claude Code 2.1.336）。
//!
//! 只做靜態存在性檢查（FR-133-05、NFR-133-01）：不讀檔案內容、不執行、不跟隨符號連結、無網路。

use std::path::Path;

/// 檢查 `plugin_root/bin/` 是否遞迴含至少一個一般檔案（符號連結視為檔案）。
/// 有則回傳 warning 文字；`bin/` 不存在、不是目錄或為空時回傳 `None`（FR-133-04）。
pub(super) fn check(plugin_root: &Path) -> Option<String> {
    let bin = plugin_root.join("bin");
    let meta = std::fs::symlink_metadata(&bin).ok()?;
    if !meta.is_dir() || !contains_file(&bin) {
        return None;
    }
    Some(format!(
        "warning: {}: bin/ directory contains files ({}); claude.ai rejects plugins with bin/ contents",
        plugin_name(plugin_root),
        bin.display()
    ))
}

/// 遞迴判斷目錄內是否有非目錄項目；子目錄若為符號連結則視為檔案、不跟隨。
fn contains_file(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| match entry.file_type() {
        Ok(ft) if ft.is_dir() => contains_file(&entry.path()),
        Ok(_) => true,
        Err(_) => false,
    })
}

/// 外掛名稱：優先取 `.claude-plugin/plugin.json` 的 `name`，否則用目錄名稱。
fn plugin_name(plugin_root: &Path) -> String {
    let manifest = plugin_root.join(".claude-plugin").join("plugin.json");
    let from_manifest = std::fs::read_to_string(manifest)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
        .filter(|n| !n.is_empty());
    from_manifest.unwrap_or_else(|| {
        let canonical = plugin_root.canonicalize().unwrap_or_else(|_| plugin_root.to_path_buf());
        canonical
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| plugin_root.display().to_string())
    })
}

#[cfg(test)]
mod tests;
