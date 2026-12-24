//! D-245（REQ-327 FR-327-09）：設定檔 `env` 的代理變數，供啟動時檢查格式。
//!
//! 只讀 managed、custom（`--settings`／`OMMD_SETTINGS_FILE`）與使用者層；專案層的代理變數在未信任時
//! 不使用（FR-297-10）。這裡只回報值，不套用；設定檔 `env` 的套用屬 D-145。

use super::layer_merge::read_obj;
use std::path::PathBuf;

/// `names` 中有設定的變數：(名稱, 值, 設定檔)。無法讀取的檔案由設定載入流程回報，這裡略過。
pub fn configured(names: &[&'static str]) -> Vec<(&'static str, String, PathBuf)> {
    let layers = super::resolve_managed_settings().into_iter().chain(super::candidate_settings_paths());
    let mut found = Vec::new();
    for (layer, path) in layers {
        if !matches!(layer.as_str(), "managed" | "custom" | "user") {
            continue;
        }
        let Ok(settings) = read_obj(&path) else { continue };
        let value = |name: &str| settings.get("env")?.get(name)?.as_str().map(str::to_string);
        found.extend(names.iter().filter_map(|name| Some((*name, value(name)?, path.clone()))));
    }
    found
}
