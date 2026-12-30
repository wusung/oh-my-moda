//! `claudeMdExcludes`（REQ-182 FR-182-10）：不載入的指示檔與規則檔。
//!
//! 字串陣列；元素是比對絕對路徑的樣式，以 `/` 或 `**` 開頭。所有設定層合併。

use crate::path_rules::Globs;
use crate::settings::broken_files::{read_layer_file, LayerFile};
use std::path::Path;

/// settings 鍵名。
pub const KEY: &str = "claudeMdExcludes";

/// 排除清單。
#[derive(Debug, Default)]
pub struct ClaudeMdExcludes(Globs);

impl ClaudeMdExcludes {
    /// 讀取所有層並合併，含 `--settings` 與 managed；`--setting-sources` 沒有列出的層不讀。型別錯誤的項目略過。
    pub fn load() -> Self {
        let mut entries = Vec::new();
        for (layer, path) in crate::settings::candidate_settings_paths().into_iter().chain(crate::managed_path::resolve_managed_settings()) {
            let LayerFile::Object(settings) = read_layer_file(&layer, &path) else { continue };
            let listed = settings.get(KEY).and_then(|value| value.as_array()).into_iter().flatten();
            entries.extend(listed.filter_map(|value| value.as_str()).map(str::to_string));
        }
        Self::new(entries.iter().map(String::as_str))
    }

    /// 其他開頭（含 `!`）的樣式不會符合絕對路徑，略過；否則 `*.md` 會排除所有檔案。
    fn new<'a>(entries: impl IntoIterator<Item = &'a str>) -> Self {
        Self(Globs::new(entries.into_iter().filter(|entry| entry.starts_with('/') || entry.starts_with("**"))))
    }

    /// `path` 是絕對路徑，`real` 是解析符號連結後的位置；任一符合就排除。
    pub fn excludes(&self, path: &Path, real: Option<&Path>) -> bool {
        self.0.matches(path) || real.is_some_and(|real| self.0.matches(real))
    }
}

#[cfg(test)]
mod tests;
