//! 模型清單與可用性檢查（REQ-323 FR-323-10、11、40）。
//!
//! `models` 合併設定檔的 `providers.<id>.models` 鍵與供應商 `/models` 回傳；
//! `check` 判斷目標模型能否送往自訂供應商，不在清單時回錯並提示寫入 `models`。

use oh_my_moda_config::settings::{ProviderRef, Settings};
use std::collections::BTreeSet;

const DEFAULT_PROVIDER: &str = "moda";

/// 供應商 `id` 的模型清單（每項皆已加 `<id>/` 前綴）與查詢失敗原因。
///
/// 供應商停用時清單為空，第二個值為停用原因；沒有金鑰時不查詢，第二個值為金鑰錯誤；
/// 查詢失敗時仍回傳靜態鍵，第二個值為錯誤訊息。
pub async fn models(settings: &Settings, id: &str) -> (Vec<String>, Option<String>) {
    if let Some(reason) = settings.disabled_reason(id) {
        return (vec![], Some(reason.to_string()));
    }
    let provider = match settings.providers.get(id) {
        Some(p) => p,
        None => return (vec![], Some(format!("provider '{id}' is not defined"))),
    };
    // 先建立含設定檔 `models` 鍵的集合，再檢查金鑰。
    // 沒有金鑰時不查詢：回傳（這些鍵, 金鑰錯誤）。
    let mut set: BTreeSet<String> = provider
        .models
        .keys()
        .cloned()
        .map(|m| format!("{id}/{m}"))
        .collect();
    if let Err(e) = settings.provider_key(id) {
        return (set.into_iter().collect(), Some(e));
    }
    let mut query_err: Option<String> = None;
    match super::custom::build(
        settings,
        &ProviderRef {
            provider: id.to_string(),
            model: String::new(),
            endpoint: None,
        },
    ) {
        Ok(model) => match model.list_models().await {
            Ok(remote) => {
                for m in remote {
                    set.insert(format!("{id}/{m}"));
                }
            }
            Err(e) => query_err = Some(format!("{e:#}")),
        },
        Err(e) => query_err = Some(format!("{e:#}")),
    }
    (set.into_iter().collect(), query_err)
}

/// 檢查 `target` 模型能否送往自訂供應商。
///
/// 寫在 `providers.<id>.models` 內 → 直接 `Ok`，不送請求；否則查詢，清單有才 `Ok`。
/// 清單沒有或查詢失敗 → `Err`，內容含完整名稱、原因、提示寫入 `providers.<id>.models`。
pub async fn check(settings: &Settings, target: &ProviderRef) -> Result<(), String> {
    let id = &target.provider;
    if id == DEFAULT_PROVIDER {
        return Ok(());
    }
    // 停用的供應商直接回停用原因。
    if let Some(reason) = settings.disabled_reason(id) {
        return Err(reason.to_string());
    }
    // 寫在 models 內：不送請求。
    if let Some(provider) = settings.providers.get(id) {
        if provider.models.contains_key(&target.model) {
            return Ok(());
        }
    }
    // 沒有金鑰時直接回該錯誤，不要包成 `is not available at provider`。
    if let Err(e) = settings.provider_key(id) {
        return Err(e);
    }
    let (list, reason) = models(settings, id).await;
    let full = format!("{id}/{}", target.model);
    if list.iter().any(|m| m == &full) {
        return Ok(());
    }
    let detail = match reason {
        Some(r) => format!(" ({r})"),
        None => String::new(),
    };
    Err(format!(
        "model '{full}' is not available at provider '{id}'{detail}. add \"{}\" to providers.{id}.models to use it without this check",
        target.model
    ))
}

#[cfg(test)]
mod tests;
