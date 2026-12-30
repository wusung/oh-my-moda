//! `provider/model` 名稱到模型實例的單一取得點（REQ-323 FR-323-17）。
//!
//! `route` 依名稱決定供應商；`model_for` 建立模型（各呼叫處保留自己的
//! 設定）；`switch` 對話中換模型（備援、goal 評估）。

use oh_my_moda_config::settings::{resolve_provider, Settings};
use oh_my_moda_model::traits::Model;
use crate::model_access::unsupported::UnsupportedModel;
use std::sync::Arc;

/// 路由結果：送往 moda，或尚未支援的自訂供應商。
#[derive(Debug)]
pub enum Route {
    /// 送往 moda，`String` 是送給 moda 的模型名稱。
    Moda(String),
    /// 自訂供應商，不發請求。
    Custom(UnsupportedModel),
}

/// 依模型名稱決定供應商（FR-323-07）。
///
/// 停用的 id 仍算已定義（FR-323-06）：此處回傳該供應商，不退回預設供應商；
/// 選用時由 `model_for`/`switch` 回錯、結束碼 1。
pub fn route(settings: &Settings, name: &str) -> Result<Route, String> {
    match resolve_provider(settings, name) {
        Ok(ref_) => {
            if ref_.provider == "moda" {
                Ok(Route::Moda(ref_.model))
            } else {
                let reason = settings
                    .disabled_reason(&ref_.provider)
                    .map(|r| format!("供應商 `{}` 已停用：{}", ref_.provider, r))
                    .unwrap_or_else(|| {
                        format!(
                            "供應商 `{}` 的模型尚未支援（not supported yet）",
                            ref_.provider
                        )
                    });
                Ok(Route::Custom(UnsupportedModel::new(name.to_string(), reason)))
            }
        }
        Err(e) => Err(e),
    }
}

/// 建立模型。`moda` 閉包決定名稱屬於 moda 時怎麼建立，各呼叫處保留自己的
/// 設定（thinking、輸出上限、協定）。
///
/// `model_for` 遇到 `Err` 時也回 `UnsupportedModel`，錯誤文字用
/// `resolve_provider` 的原文（FR-323-07 `#` 錯誤等）。
pub fn model_for(
    settings: &Settings,
    name: &str,
    moda: impl FnOnce(String) -> Arc<dyn Model>,
) -> Arc<dyn Model> {
    match route(settings, name) {
        Ok(Route::Moda(m)) => moda(m),
        Ok(Route::Custom(u)) => Arc::new(u),
        Err(e) => Arc::new(UnsupportedModel::new(name.to_string(), e)),
    }
}

/// 對話中換到另一個模型（備援、goal 評估）。
///
/// - 目標與目前模型都屬於 moda 時用 `session.with_model(<送給 moda 的名稱>)`，
///   保留 thinking 預算與重試設定。
/// - 目標是自訂供應商（或名稱解析錯誤）時回 `None`：呼叫端依「model switch
///   unsupported」記為失敗並繼續下一個，不送請求（FR-323-14）。
/// - 目前是自訂供應商、目標是 moda 時以 `anthropic(settings, …)` 重新建立。
/// 目前模型的供應商由 `session.model_name()` 經 `route` 判斷，沒有名稱時視為 moda。
pub fn switch(
    session: &Arc<dyn Model>,
    settings: &Settings,
    name: &str,
) -> Option<Arc<dyn Model>> {
    let current_name = session.model_name().unwrap_or_default();
    let current_is_moda = matches!(route(settings, &current_name).ok(), Some(Route::Moda(_)));
    match route(settings, name) {
        Ok(Route::Moda(target)) => {
            if current_is_moda {
                session.with_model(&target)
            } else {
                Some(Arc::new(super::anthropic(settings, target)))
            }
        }
        _ => None,
    }
}
