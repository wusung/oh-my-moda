//! REQ-180 FR-180-03：auto mode 權限分類器模型，取自 settings 檔的 `env` 區塊。
//!
//! 只讀 managed、custom（`--settings`／`OMMD_SETTINGS_FILE`）與使用者層；專案層
//!（含 `.claude/settings.local.json`）的 `env` 不採用，避免專案檔指定由誰核准工具動作（REQ-293 C 節）。
//! shell 環境變數優先於本結果，由 agent 的 `classifier::resolve_model` 合併。

use super::layer_merge::read_obj;
use std::path::{Path, PathBuf};

/// 指定分類器模型的變數名（shell 環境變數與 settings `env` 區塊同名）。
pub const CLASSIFIER_MODEL_ENV: &str = "CLAUDE_CODE_AUTO_MODE_MODEL";

/// 依現行設定層解析；由設定載入流程呼叫，safe mode 也照常（REQ-051 FR-051-07）。
pub(super) fn load(managed: Option<(String, PathBuf)>) -> Option<String> {
    from_layers(managed.into_iter().chain(super::candidate_settings_paths()))
}

/// `layers` 為高→低優先序；取第一個非空白值，原樣回傳（FR-180-04：不改寫）。
fn from_layers(layers: impl IntoIterator<Item = (String, PathBuf)>) -> Option<String> {
    layers
        .into_iter()
        .filter(|(layer, _)| matches!(layer.as_str(), "managed" | "custom" | "user"))
        .find_map(|(_, path)| from_file(&path))
}

/// 讀單一檔；不存在或無法解析視為未設定（檔案錯誤已由設定載入流程回報）。
fn from_file(path: &Path) -> Option<String> {
    let obj = read_obj(path).ok()?;
    let value = obj.get("env")?.get(CLASSIFIER_MODEL_ENV)?.as_str()?;
    (!value.trim().is_empty()).then(|| value.to_string())
}

#[cfg(test)]
mod tests;
