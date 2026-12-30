//! managed 來源的 `claudeMd`（REQ-340 FR-340-01）：組織層級的 CLAUDE.md 文字。
//!
//! 只讀 managed 設定檔；其他設定層的 `claudeMd` 完全不讀，也不警告（PM 裁決 OQ-1、OQ-3）。
//! 不是字串或只有空白時回 `None`。

use crate::managed_path::resolve_managed_settings;
use crate::settings::broken_files::{read_layer_file, LayerFile};

/// settings 鍵名。
pub const KEY: &str = "claudeMd";

/// 讀取 managed 來源的 `claudeMd`，回傳檔路徑與文字。
/// 不是字串或只有空白時回 `None`，不警告。
pub fn load() -> Option<(std::path::PathBuf, String)> {
    let Some((_layer, path)) = resolve_managed_settings() else { return None };
    let LayerFile::Object(settings) = read_layer_file(&_layer, &path) else { return None };
    let text = settings.get(KEY).and_then(|value| value.as_str())?;
    if text.trim().is_empty() {
        return None;
    }
    Some((path, text.to_string()))
}

#[cfg(test)]
mod tests;
