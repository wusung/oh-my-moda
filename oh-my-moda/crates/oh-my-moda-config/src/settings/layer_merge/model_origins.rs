//! D-113（REQ-292 FR-292-02）：記錄 endpoint 與金鑰各自由哪一層、哪個檔提供。
//!
//! 逐鍵記錄，不以「值相同」推論來源。每層合併後依實際合併結果更新，
//! 因此較高層整個取代 `model` 或只覆寫部分鍵時都正確。
use serde_json::{Map, Value};
use std::path::PathBuf;

/// 設定值的來源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// "managed" | "user" | "project" | "local" | "custom"
    pub layer: String,
    /// 設定檔的絕對路徑。
    pub path: PathBuf,
    /// 專案層：內容由 repo 控制。家目錄的使用者設定與 `--settings` 指定的檔不算。
    pub project: bool,
}

/// 各鍵的來源；`None`＝沒有設定檔提供。欄位只在本 crate 可見，其他 crate 不能改寫來源。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelOrigins {
    /// `model.endpoint`
    pub(crate) endpoint: Option<Origin>,
    /// `model.api_key`
    pub(crate) api_key: Option<Origin>,
    /// `providers.moda.apiKey`
    pub(crate) provider_key: Option<Origin>,
    /// `apiKeyHelper`；由哪一層提供，決定是否執行（REQ-181 FR-181-07）。
    pub(crate) api_key_helper: Option<Origin>,
    /// `fallbackModel`；由 managed 或 `--fallback-model` 提供時為 `None`。
    pub(crate) fallback: Option<Origin>,
    /// 載入設定時的工作目錄（實際路徑）；信任以此資料夾判定，不受之後切換目錄影響。
    pub(crate) workspace: PathBuf,
}

impl ModelOrigins {
    pub(crate) fn for_current_dir() -> Self {
        let workspace = std::env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default();
        Self { workspace, ..Self::default() }
    }

    fn slots(&mut self) -> [(&mut Option<Origin>, &'static [&'static str]); 5] {
        [
            (&mut self.endpoint, &["model", "endpoint"]),
            (&mut self.api_key, &["model", "api_key"]),
            (&mut self.provider_key, &["providers", crate::credentials::DEFAULT_PROVIDER, "apiKey"]),
            (&mut self.api_key_helper, &["apiKeyHelper"]),
            (&mut self.fallback, &["fallbackModel"]),
        ]
    }

    /// 該層有寫的鍵，來源改為該層。`obj` 須已移除解析失敗的欄位。
    pub(crate) fn record(&mut self, obj: &Map<String, Value>, origin: &Origin) {
        for (slot, path) in self.slots() {
            if has_path(obj, path) {
                *slot = Some(origin.clone());
            }
        }
    }

    /// 合併後已不存在的鍵（較高層把 `model` 整個取代），清掉來源。
    pub(crate) fn retain_present(&mut self, merged: &Map<String, Value>) {
        for (slot, path) in self.slots() {
            if !has_path(merged, path) {
                *slot = None;
            }
        }
    }
}

fn has_path(obj: &Map<String, Value>, path: &[&str]) -> bool {
    let Some((first, rest)) = path.split_first() else { return false };
    let mut value = obj.get(*first);
    for key in rest {
        value = value.and_then(|v| v.get(*key));
    }
    value.is_some()
}

#[cfg(test)]
mod tests;
