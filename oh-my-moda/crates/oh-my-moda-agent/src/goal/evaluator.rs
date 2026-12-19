//! REQ-091 FR-091-14：goal 評估器模型選擇。
//!
//! 評估走 small fast model：`OMMD_DEFAULT_HAIKU_MODEL`（舊名
//! `ANTHROPIC_DEFAULT_HAIKU_MODEL` 後備）有設定時，以 session 目前 provider
//! 切到該模型；未設定或 provider 不支援切換時沿用 session 模型。
//! 注意：此變數同時影響 haiku alias 等所有 small-fast 用途。

use oh_my_moda_model::traits::Model;
use std::sync::Arc;

/// 覆寫評估模型的環境變數。
pub const GOAL_EVALUATOR_MODEL_ENV: &str = "OMMD_DEFAULT_HAIKU_MODEL";

/// 依覆寫名稱挑選評估模型（純函式，便於測試）。
pub fn pick_evaluator(session: &Arc<dyn Model>, override_name: Option<&str>) -> Arc<dyn Model> {
    override_name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .and_then(|n| session.with_model(n))
        .unwrap_or_else(|| session.clone())
}

/// 取得評估模型。
pub fn evaluator_model(session: &Arc<dyn Model>) -> Arc<dyn Model> {
    let name = oh_my_moda_config::env::lookup_env(GOAL_EVALUATOR_MODEL_ENV);
    pick_evaluator(session, name.as_deref())
}
