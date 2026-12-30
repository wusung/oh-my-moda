//! 組織公告（REQ-340 FR-340-02）：合併所有設定層的 `companyAnnouncements`。
//!
//! managed 在前，接著依 `candidate_settings_paths()` 的順序。去掉重複、空白與非字串項目；
//! 鍵的值不是陣列就略過該層。都不警告。`--safe-mode` 時只讀 managed。

use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

use crate::managed_path::resolve_managed_settings;
use crate::safe_mode;
use crate::settings::broken_files::{read_layer_file, LayerFile};
use crate::settings::candidate_settings_paths;

/// 合併所有設定層的 `companyAnnouncements`（managed 在前，然後依 `candidate_settings_paths()` 順序）。
/// 去掉重複、空白與非字串項目；鍵的值不是陣列就略過該層。都不警告。
/// `--safe-mode` 時只讀 managed。
pub fn load() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if let Some((layer, path)) = resolve_managed_settings() {
        push_layer(&mut out, &mut seen, &layer, &path);
    }
    if !safe_mode::active() {
        for (layer, path) in candidate_settings_paths() {
            push_layer(&mut out, &mut seen, &layer, &path);
        }
    }
    out
}

fn push_layer(out: &mut Vec<String>, seen: &mut HashSet<String>, layer: &str, path: &Path) {
    let LayerFile::Object(settings) = read_layer_file(layer, path) else { return };
    let Some(Value::Array(items)) = settings.get("companyAnnouncements") else { return };
    for item in items {
        let Value::String(text) = item else { continue };
        if text.trim().is_empty() {
            continue;
        }
        if seen.insert(text.clone()) {
            out.push(text.clone());
        }
    }
}

#[cfg(test)]
mod tests;
