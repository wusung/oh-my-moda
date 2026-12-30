//! FR-323-03／04：設定層與供應商定義的合併規則。
//!
//! - project 與 local 層除 `moda` 外整筆忽略並警告（內容含檔案路徑與 id，不含值）。
//! - 自訂供應商不經過跨層深合併：各層依 id 整筆取代，高層覆蓋低層（由 `apply_custom` 套用）。
//! - `overlay_managed` 依 id 取代 `providers`（見 `layer_merge::overlay_managed`）。

use std::path::Path;

use serde_json::{Map, Value};

use super::definition::{ProviderSettings, ProvidersSettings};
use crate::settings::{Settings, layer_merge::FileLayer};

/// 移除 project/local 層非 `moda` 的供應商定義（FR-323-03）。
/// 每個被移除的 id 回傳一則含檔案路徑與 id（不含值）的警告。
/// 呼叫條件由 `guard.is_project_file` 決定，而非層名稱（在家目錄執行時，
/// 使用者的設定檔也會以 `project` 層出現）。
pub(crate) fn strip_project(obj: &mut Map<String, Value>, path: &Path) -> Vec<String> {
    let mut warnings = Vec::new();
    let Some(Value::Object(providers)) = obj.get_mut("providers") else {
        return warnings;
    };
    let removed: Vec<String> = providers.keys().filter(|id| *id != "moda").cloned().collect();
    providers.retain(|id, _| id == "moda");
    for id in removed {
        warnings.push(format!(
            "{}: providers.{id}：project 層忽略非 `moda` 供應商設定",
            path.display()
        ));
    }
    warnings
}

/// 將 `providers` 縮成只剩 `moda` 的 `apiKey`（字串時）；否則移除整個 `providers`。
/// 這樣 `provider_key` 的來源紀錄維持現行結果，且自訂供應商不經過跨層深合併。
pub(crate) fn keep_default(obj: &mut Map<String, Value>) {
    let Some(Value::Object(providers)) = obj.get_mut("providers") else {
        return;
    };
    let keep = providers.get("moda").and_then(|m| m.get("apiKey").and_then(Value::as_str));
    match keep {
        Some(ak) => {
            *providers = serde_json::from_value(serde_json::json!({"moda": {"apiKey": ak}}))
                .expect("固定 JSON 物件");
        }
        None => providers.clear(),
    }
}

/// 由低到高把各層的自訂供應商（與停用紀錄）依 id 整筆放入 `settings`；
/// 不處理 `moda`。取代 `merge_providers_across_layers`。
pub(crate) fn apply_custom(settings: &mut Settings, file_layers: &[FileLayer]) {
    for (_, _, layer_settings, _) in file_layers {
        for (id, provider) in &layer_settings.providers {
            if id == "moda" {
                continue;
            }
            settings.providers.insert(id.clone(), provider.clone());
            settings.providers_disabled.remove(id);
        }
        for (id, reason) in &layer_settings.providers_disabled {
            if id == "moda" {
                continue;
            }
            settings.providers.remove(id);
            settings.providers_disabled.insert(id.clone(), reason.clone());
        }
    }
}

