//! `trustedExternalRules`（REQ-312 FR-312-08，格式依 REQ-182 FR-182-08）：核准載入專案外的指示檔。
//!
//! 字串陣列；元素是絕對路徑，或以 `/` 結尾的目錄前綴。只採用 managed 與使用者層，專案不能自行核准。

use crate::settings::broken_files::{read_layer_file, LayerFile};
use std::path::{Path, PathBuf};

/// settings 鍵名。
pub const KEY: &str = "trustedExternalRules";

/// 核准清單。
#[derive(Debug, Default)]
pub struct TrustedRules(Vec<Entry>);

#[derive(Debug)]
struct Entry {
    /// 設定的寫法，以及解析符號連結後的位置。
    paths: Vec<PathBuf>,
    /// 以 `/` 結尾：其下所有檔案。
    prefix: bool,
}

/// 讀取 managed 與使用者層的清單；兩層合併。
pub fn load() -> TrustedRules {
    let user = crate::settings::candidate_settings_paths().into_iter().filter(|(layer, _)| layer == "user");
    let mut entries = Vec::new();
    for (layer, path) in user.chain(crate::managed_path::resolve_managed_settings()) {
        let LayerFile::Object(settings) = read_layer_file(&layer, &path) else { continue };
        let listed = settings.get(KEY).and_then(|value| value.as_array()).into_iter().flatten();
        entries.extend(listed.filter_map(|value| value.as_str()).map(str::to_string));
    }
    TrustedRules::new(entries.iter().map(String::as_str))
}

impl TrustedRules {
    /// 不是絕對路徑的項目無效。
    pub fn new<'a>(entries: impl IntoIterator<Item = &'a str>) -> Self {
        let absolute = entries.into_iter().filter(|entry| Path::new(entry).is_absolute());
        Self(absolute.map(Entry::new).collect())
    }

    /// `real` 是解析符號連結後的路徑。網路路徑一律不核准。
    pub fn allows(&self, real: &Path) -> bool {
        !is_network(real) && self.0.iter().any(|entry| entry.covers(real))
    }
}

impl Entry {
    fn new(text: &str) -> Self {
        let path = PathBuf::from(text);
        let real = path.canonicalize().ok();
        Self { paths: std::iter::once(path).chain(real).collect(), prefix: text.ends_with('/') }
    }

    fn covers(&self, real: &Path) -> bool {
        self.paths.iter().any(|path| if self.prefix { real.starts_with(path) } else { real == path })
    }
}

/// 網路路徑：任何設定都不得放行。
pub fn is_network(path: &Path) -> bool {
    ["/net", "/Network"].iter().any(|root| path.starts_with(root))
}

#[cfg(all(test, unix))]
mod tests;
