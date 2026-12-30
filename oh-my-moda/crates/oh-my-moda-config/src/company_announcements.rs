//! 組織公告（REQ-340 FR-340-02）：合併所有設定層的 `companyAnnouncements`。
//!
//! managed 在前，接著依 `candidate_settings_paths()` 的順序。去掉重複、空白與非字串項目；
//! 鍵的值不是陣列就略過該層。都不警告。`--safe-mode` 時只讀 managed。

use serde_json::Value;
use std::collections::HashSet;
use std::path::PathBuf;

use crate::managed_path::resolve_managed_settings;
use crate::safe_mode;
use crate::settings::broken_files::{read_layer_file, LayerFile};
use crate::settings::candidate_settings_paths;

/// 合併所有設定層的 `companyAnnouncements`（managed 在前，然後依 `candidate_settings_paths()` 順序）。
/// 去掉重複、空白與非字串項目；鍵的值不是陣列就略過該層。都不警告。
/// `--safe-mode` 時只讀 managed。
pub fn load() -> Vec<String> {
    let others = if safe_mode::active() { Vec::new() } else { candidate_settings_paths() };
    merge(resolve_managed_settings().into_iter().chain(others))
}

fn merge(layers: impl IntoIterator<Item = (String, PathBuf)>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (layer, path) in layers {
        let LayerFile::Object(settings) = read_layer_file(&layer, &path) else { continue };
        let Some(Value::Array(items)) = settings.get("companyAnnouncements") else { continue };
        for text in items.iter().filter_map(Value::as_str).filter(|text| !text.trim().is_empty()) {
            if seen.insert(text.to_string()) {
                out.push(text.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
