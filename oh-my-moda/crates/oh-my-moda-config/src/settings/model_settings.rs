//! `model` 區段、模型別名與有效模型的判定。

use serde::Deserialize;
use std::fmt;
use super::{resolve_model, Settings};
use super::redacted;
use crate::model_policy::DefaultResolution;

/// Default model endpoint when nothing else is configured.
pub const DEFAULT_MODEL_ENDPOINT: &str = "http://127.0.0.1:4000";

/// Claude Code parity（裁決 BOOT-3-redo 選項 A）：字串形式的 `model`
/// 恰為 `opus`／`sonnet`／`haiku`（小寫、整串相等）時，依序改用
/// `OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL`
/// （舊名 `ANTHROPIC_DEFAULT_*_MODEL` 後備，見 env.rs）。
/// 對應 env 未設或為空字串時保留原字面值並於 stderr 印一行警告（含變數名），不報錯、不自創 fallback。
/// 物件形式、其他任何字串、以及 `opus `／`Opus` 等不完全相符者，一律原樣通過。
fn resolve_model_alias(model: &ModelSettings) -> String {
    if !model.from_bare_string {
        return model.name.clone();
    }
    let var = match model.name.as_str() {
        "opus" => Some("OMMD_DEFAULT_OPUS_MODEL"),
        "sonnet" => Some("OMMD_DEFAULT_SONNET_MODEL"),
        "haiku" => Some("OMMD_DEFAULT_HAIKU_MODEL"),
        _ => None,
    };
    let Some(var) = var else {
        return model.name.clone();
    };
    match crate::env::lookup_env(var) {
        Some(v) => v,
        _ => {
            eprintln!(
                "warning: settings model \"{}\" 是內建別名，但環境變數 {var} 未設定；以原字面值送出",
                model.name
            );
            model.name.clone()
        }
    }
}
#[derive(Clone, Default, PartialEq)]
pub struct ModelSettings {
    /// The default model to use. If empty, we use the moda model.
    pub name: String,
    /// API endpoint for the model service. If empty, we use the moda default.
    pub endpoint: String,
    /// API key for the model service. If empty, we read from environment variable MODA_API_KEY.
    pub api_key: String,
    /// True when deserialized from a bare string (`"model": "opus"`).
    /// Only bare strings participate in alias resolution (裁決 BOOT-3-redo：
    /// 物件形式 `{name: ...}` 不解析 alias)。
    pub from_bare_string: bool,
}

impl fmt::Debug for ModelSettings {
    // api_key 是機密：Debug 不印出金鑰值；endpoint 的帳號、密碼、查詢字串
    // 與片段也不印出，只顯示「有無設定」。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelSettings")
            .field("name", &self.name)
            .field("endpoint", &redacted::url(&self.endpoint))
            .field("api_key", &redacted::secret(&self.api_key))
            .field("from_bare_string", &self.from_bare_string)
            .finish()
    }
}

/// `model` accepts either a bare string (Claude Code writes `"model": "opus"`)
/// or an object (`{"name": ..., "endpoint": ..., "api_key": ...}`).
/// A string maps to `ModelSettings { name, ..Default::default() }`.
/// The object form keeps the pre-existing required-fields behaviour
/// (`name` / `endpoint` / `api_key` all required); anything else (e.g. a number)
/// is a hard error. Implemented as Deserialize on `ModelSettings` itself so that
/// BOTH paths honour it: the whole-`Settings` derive (tests) and the SA-153
/// per-section parser (`section!("model", ModelSettings)`), which is the
/// production path.
impl<'de> Deserialize<'de> for ModelSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum ModelRepr {
            String(String),
            Object {
                name: String,
                endpoint: String,
                api_key: String,
            },
        }
        match ModelRepr::deserialize(deserializer)? {
            ModelRepr::String(name) => Ok(ModelSettings {
                name,
                endpoint: String::new(),
                api_key: String::new(),
                from_bare_string: true,
            }),
            ModelRepr::Object { name, endpoint, api_key } => Ok(ModelSettings {
                name,
                endpoint,
                api_key,
                from_bare_string: false,
            }),
        }
    }
}

#[cfg(test)]
mod tests;

impl Settings {
    /// Fallback chain: `model.name` in settings → `OMMD_MODEL` (env, then
    /// `~/.claude/settings.json` `env`; legacy `ANTHROPIC_MODEL` honored with a warning) → 未設定。
    /// D-064：未設定時 [`Settings::resolved_model`] 回傳 `None`，本函式回傳空字串（不寫死預設名）。
    ///
    /// `OMMD_MODEL` 為裸字串別名時先展開為 `OMMD_DEFAULT_*_MODEL`，再套用上述 policy
    /// （別名先於 policy 生效，與 `model_policy::entry_matches` 的順序一致）。
    ///
    /// REQ-175 FR-175-07：Default 路徑（未設 `model.name`）在
    /// `enforceAvailableModels=true` 且解析結果不在 availableModels 時，
    /// 改解析為清單中第一個未被 deny 的條目；無可用條目時原樣回傳
    /// （啟動失敗由 [`Settings::startup_model_error`] 負責）。
    pub fn model_name(&self) -> String {
        self.resolved_model().unwrap_or_default()
    }
    /// D-064：同 [`Settings::model_name`]，但未設定模型時回傳 `None`。
    pub fn resolved_model(&self) -> Option<String> {
        if !self.model.name.is_empty() {
            return Some(resolve_model_alias(&self.model));
        }
        let base = resolve_model();
        match self.model_policy.resolve_default(base.as_deref().unwrap_or_default()) {
            DefaultResolution::Rerouted { to, .. } => Some(to),
            _ => base,
        }
    }

    /// REQ-175：模型是否可被選用／執行（deny 優先於 allow；未設清單視為全可用）。
    pub fn model_allowed(&self, model: &str) -> bool {
        self.model_policy.is_allowed(model)
    }

    fn policy_detail(&self) -> String {
        format!(
            "允許清單：{}；deniedModels：{}",
            self.model_policy.allowed_display(),
            self.model_policy.denied_display()
        )
    }

    /// REQ-175 FR-175-08(a)／FR-175-05(b)(c)：模型不合規時的拒絕訊息
    /// （含允許清單與被 deny 者，不含憑證）。`None` 代表該模型可用。
    pub fn model_reject_message(&self, model: &str) -> Option<String> {
        if self.model_policy.is_allowed(model) {
            return None;
        }
        Some(format!(
            "模型 '{model}' 不在 availableModels 清單內或被 deniedModels 封鎖。{}",
            self.policy_detail()
        ))
    }

    /// REQ-175 啟動守門：回傳 `Some(訊息)` 表示啟動必須失敗（exit ≠ 0）。
    /// - settings `model.name` 指定的模型不合規（FR-175-08(a)）；
    /// - Default 路徑解析結果被 deny，或 enforce 下無任何可用條目（FR-175-05(d)／FR-175-07／AC-175-15）。
    /// 訊息含允許清單與被 deny 者，不含憑證。
    pub fn startup_model_error(&self) -> Option<String> {
        if !self.model.name.is_empty() {
            let resolved = resolve_model_alias(&self.model);
            return self.model_reject_message(&resolved).map(|m| {
                format!("settings model.name 指定的模型不被允許。{m}")
            });
        }
        let base = resolve_model().unwrap_or_default();
        match self.model_policy.resolve_default(&base) {
            DefaultResolution::Blocked => Some(format!(
                "Default 模型 '{base}' 不被允許，且 availableModels 中沒有任何可用條目。{}",
                self.policy_detail()
            )),
            _ => None,
        }
    }
}
