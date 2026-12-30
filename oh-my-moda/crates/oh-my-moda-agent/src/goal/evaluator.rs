//! REQ-091 FR-091-14：goal 評估器模型選擇。
//!
//! 評估走 small fast model：`OMMD_DEFAULT_HAIKU_MODEL`（舊名
//! `ANTHROPIC_DEFAULT_HAIKU_MODEL` 後備）有設定時，以 session 目前 provider
//! 切到該模型；未設定或 provider 不支援切換時沿用 session 模型。
//! 注意：此變數同時影響 haiku alias 等所有 small-fast 用途。

use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::Model;
use crate::model_access::{route, switch, Route, UnsupportedModel};
use std::sync::Arc;

/// 覆寫評估模型的環境變數。
pub const GOAL_EVALUATOR_MODEL_ENV: &str = "OMMD_DEFAULT_HAIKU_MODEL";

/// 依覆寫名稱挑選評估模型（純函式，便於測試）。
pub fn pick_evaluator(settings: &Settings, session: &Arc<dyn Model>, override_name: Option<&str>) -> Arc<dyn Model> {
    let name = override_name.map(str::trim).filter(|n| !n.is_empty());
    match name {
        Some(n) => match route(settings, n) {
            // 傳原名稱：`switch` 會自己去掉 `moda/`，先去掉會把 `moda/acme/x` 誤認成 acme。
            Ok(Route::Moda(_)) => switch(session, settings, n).unwrap_or_else(|| session.clone()),
            Ok(Route::Custom(m)) => Arc::new(m),
            Err(e) => Arc::new(UnsupportedModel::from_resolve_error(n.to_string(), e)),
        },
        None => session.clone(),
    }
}

/// 取得評估模型。
pub fn evaluator_model(settings: &Settings, session: &Arc<dyn Model>) -> Arc<dyn Model> {
    let name = oh_my_moda_config::env::lookup_env(GOAL_EVALUATOR_MODEL_ENV);
    pick_evaluator(settings, session, name.as_deref())
}
