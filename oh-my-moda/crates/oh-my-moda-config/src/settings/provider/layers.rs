//! FR-323-03／04：設定層與供應商定義的合併規則。
//!
//! - project 與 local 層除 `moda` 外整筆忽略並警告（內容含檔案路徑與 id，不含值）。
//! - 同一個 id 出現在多層時，整筆採用優先順序最高的那一層，不逐欄合併。
//! - `overlay_managed` 依 id 取代 `providers`（見 `layer_merge::overlay_managed`）。

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::definition::{ProviderSettings, ProvidersSettings};
use crate::settings::Settings;

/// 專案層與 local 層是否應忽略非 `moda` 的供應商定義（FR-323-03）。
pub(crate) fn is_restricted_layer(layer: &str) -> bool {
    matches!(layer, "project" | "local")
}

/// 將各非 managed 層（低→高）的供應商定義依 id 合併：同一 id 整筆採最高層，
/// 低層獨有的 id 保留。呼叫處在 `layer_merge::merge_candidates` 的頂層建立時套用。
pub(crate) fn merge_providers_across_layers(
    base: &mut Settings,
    file_layers: &[(String, PathBuf, Settings)],
) {
    let mut providers = ProvidersSettings::new();
    let mut disabled: BTreeMap<String, String> = BTreeMap::new();
    for (_, _, settings) in file_layers {
        for (id, provider) in &settings.providers {
            providers.insert(id.clone(), provider.clone());
            disabled.remove(id);
        }
        for (id, reason) in &settings.providers_disabled {
            providers.remove(id);
            disabled.insert(id.clone(), reason.clone());
        }
    }
    base.providers = providers;
    base.providers_disabled = disabled;
}

#[cfg(test)]
mod tests;
