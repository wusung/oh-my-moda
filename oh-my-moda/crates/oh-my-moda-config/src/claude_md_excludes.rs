//! `claudeMdExcludes`（REQ-182）：排除指定絕對路徑的指示檔與規則檔。
//!
//! 字串陣列；元素是絕對路徑或 glob 樣式。所有設定層合併（managed、使用者、專案、
//! local、`--settings`）。`!` 開頭的項目略過（不支援排除）；型別錯誤的項目略過。
//! 比對絕對路徑，連結路徑與解析後的路徑任一符合就排除。先判斷排除，再判斷位置與
//! 讀取，被排除的檔案不印任何警告。

use crate::path_rules::Globs;
use crate::settings::broken_files::{read_layer_file, LayerFile};
use std::path::{Path, PathBuf};

/// settings 鍵名。
pub const KEY: &str = "claudeMdExcludes";

/// 排除清單：所有設定層合併後的 glob 樣式。
#[derive(Debug, Default)]
pub struct ClaudeMdExcludes(Globs);

impl ClaudeMdExcludes {
    /// 讀取所有層（custom、local、project、user、managed）並合併。
    /// 遵守 `--setting-sources`（見 [`crate::settings::candidate_settings_paths`]）；
    /// `--settings` 對應 custom 層。
    pub fn load() -> Self {
        let mut entries: Vec<String> = Vec::new();
        let mut paths: Vec<(String, PathBuf)> = crate::settings::candidate_settings_paths();
        if let Some((layer, path)) = crate::managed_path::resolve_managed_settings() {
            paths.push((layer, path));
        }
        for (layer, path) in paths {
            let LayerFile::Object(settings) = read_layer_file(&layer, &path) else { continue };
            let listed = settings.get(KEY).and_then(|value| value.as_array()).into_iter().flatten();
            entries.extend(
                listed
                    .filter_map(|value| value.as_str())
                    .filter(|s| !s.starts_with('!'))
                    .map(str::to_string),
            );
        }
        Self(Globs::new(entries.iter().map(String::as_str)))
    }

    /// `path` 是候選檔的絕對路徑；`real` 是解析符號連結後的路徑。任一符合清單就排除。
    pub fn excludes(&self, path: &Path, real: Option<&Path>) -> bool {
        self.0.matches(path) || real.is_some_and(|real| self.0.matches(real))
    }
}

#[cfg(test)]
mod tests;
