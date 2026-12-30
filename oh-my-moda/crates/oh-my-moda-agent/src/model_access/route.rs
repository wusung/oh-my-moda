//! `provider/model` 名稱到模型實例的單一取得點（REQ-323 FR-323-17）。
//!
//! `route` 依名稱決定供應商；`model_for` 建立模型（各呼叫處保留自己的
//! 設定）；`switch` 對話中換模型（備援、goal 評估）。

use oh_my_moda_config::settings::{resolve_provider, ProviderRef, Settings};
use oh_my_moda_model::traits::Model;
use crate::model_access::unsupported::UnsupportedModel;
use super::anthropic;
use std::sync::Arc;

/// 路由結果。
#[derive(Debug)]
pub enum Route {
    /// 送往 moda，`String` 是送給 moda 的模型名稱。
    Moda(String),
    /// 送往自訂供應商。
    Custom(ProviderRef),
    /// 自訂供應商已停用，不發請求。
    Unavailable(UnsupportedModel),
}

/// 依模型名稱決定供應商（FR-323-07）。
///
/// 停用的 id 仍算已定義（FR-323-06）：回 `Unavailable`，不退回預設供應商。
pub fn route(settings: &Settings, name: &str) -> Result<Route, String> {
    let target = resolve_provider(settings, name)?;
    if target.provider == "moda" {
        return Ok(Route::Moda(target.model));
    }
    Ok(match settings.disabled_reason(&target.provider) {
        Some(reason) => Route::Unavailable(UnsupportedModel::disabled(target.provider, name.to_string(), reason.to_string())),
        None => Route::Custom(target),
    })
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
        Ok(Route::Custom(target)) => match super::custom::build(settings, &target) {
            Ok(model) => Arc::new(model),
            Err(reason) => Arc::new(UnsupportedModel { name: name.to_string(), provider: target.provider, reason }),
        },
        Ok(Route::Unavailable(model)) => Arc::new(model),
        Err(e) => Arc::new(UnsupportedModel::from_resolve_error(name.to_string(), e)),
    }
}

/// 對話中換到另一個模型（備援、goal 評估）。
///
/// - 目標與目前模型都屬於 moda 時用 `session.with_model(<送給 moda 的名稱>)`，
///   保留 thinking 預算與重試設定。
/// - 目標是自訂供應商（或名稱解析錯誤）時回 `None`：呼叫端依「model switch
///   unsupported」記為失敗並繼續下一個，不送請求。對話中換供應商須先說明去向（FR-323-16，SA-365）。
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
                Some(Arc::new(anthropic(settings, target)))
            }
        }
        _ => None,
    }
}
