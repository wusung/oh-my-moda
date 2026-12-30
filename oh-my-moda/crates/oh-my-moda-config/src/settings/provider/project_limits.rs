//! FR-323-09：專案層與 local 層不能把模型換到另一個供應商。
//!
//! 判斷時先展開別名；供應商清單先由可信的三層（user／managed／custom）決定，
//! 再處理專案層 env（FR-323-30）。執行期強制（選用時回錯、結束碼 1、不退回
//! `moda`）由 `model_for`（段二）負責；本模組只提供純粹的偵測與清單。

use crate::model_policy::resolve_alias_str;
use crate::settings::{resolve_provider, Settings};

/// 決定模型名稱所屬的供應商 id：先展開裸字串別名（opus／sonnet／haiku），
/// 再解析 `provider/model`；找不到已定義供應商時回傳 `moda`。
pub fn provider_of(settings: &Settings, model: &str) -> String {
    resolve_provider(settings, &resolve_alias_str(model)).provider
}

/// FR-323-29：專案層與 local 層 env 中決定模型的變數；會換供應商時忽略並警告，
/// 改用下一個來源。日後新增的模型變數一併適用。
pub const MODEL_ENV_VARS: &[&str] = &[
    "OMMD_MODEL",
    "OMMD_DEFAULT_OPUS_MODEL",
    "OMMD_DEFAULT_SONNET_MODEL",
    "OMMD_DEFAULT_HAIKU_MODEL",
    "ANTHROPIC_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
];

/// FR-323-30：專案層與 local 層的 env 不得設定任何供應商 `env` 清單列出的變數。
/// 具體變數名由各供應商定義的 `env` 決定，於解析金鑰時略過並寫 debug log
///（只寫變數名與檔案，不含值）。

#[cfg(test)]
mod tests;
