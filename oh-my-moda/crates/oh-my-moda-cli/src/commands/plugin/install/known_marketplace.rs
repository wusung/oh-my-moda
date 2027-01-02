//! D-093 / REQ-125 AC-125-05(a)：單段外掛名稱在已登錄 marketplace 中的查找。
//!
//! 只讀本機：使用者層 `~/.ommd/settings.json` 的 `extraKnownMarketplaces`，來源為
//! `directory`（`<path>/.claude-plugin/marketplace.json`）或 `file`（`<path>` 即清單檔）。
//! 不發任何網路請求（NFR-125-01）；讀取或解析失敗一律視為「未找到」。

use std::path::{Path, PathBuf};

/// 判斷外掛名稱是否出現在任一已登錄的本機 marketplace。
pub(crate) fn is_plugin_in_marketplace(name: &str) -> bool {
    // REQ-050 FR-050-06：受限模式不讀使用者設定。
    if name.is_empty() || oh_my_moda_config::restricted::active() {
        return false;
    }
    let Some(home) = dirs::home_dir() else { return false };
    let Ok(settings) = std::fs::read_to_string(home.join(".ommd").join("settings.json")) else {
        return false;
    };
    local_manifest_paths(&settings)
        .iter()
        .any(|path| std::fs::read_to_string(path).is_ok_and(|m| manifest_lists_plugin(&m, name)))
}

/// 從設定 JSON 取出已登錄的本機 marketplace 清單檔路徑；其餘來源（git、url、github）略過。
pub(crate) fn local_manifest_paths(settings_json: &str) -> Vec<PathBuf> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(settings_json) else {
        return Vec::new();
    };
    let Some(entries) = value.get("extraKnownMarketplaces").and_then(|m| m.as_object()) else {
        return Vec::new();
    };
    entries
        .values()
        .filter_map(|entry| {
            let source = entry.get("source")?;
            let path = Path::new(source.get("path")?.as_str()?);
            match source.get("source")?.as_str()? {
                "directory" => Some(path.join(".claude-plugin").join("marketplace.json")),
                "file" => Some(path.to_path_buf()),
                _ => None,
            }
        })
        .collect()
}

/// marketplace.json 的 `plugins[].name` 是否含指定名稱。
pub(crate) fn manifest_lists_plugin(manifest_json: &str, name: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(manifest_json) else {
        return false;
    };
    value.get("plugins").and_then(|p| p.as_array()).is_some_and(|list| {
        list.iter().any(|p| p.get("name").and_then(|n| n.as_str()) == Some(name))
    })
}

#[cfg(test)]
mod tests;
