//! FR-323-06：逐一解析 `providers` 區段的每一筆。
//!
//! 一筆錯誤只影響該筆（記為「停用＋原因」），其他供應商與 `moda` 照常；
//! 不認得的鍵只警告鍵名，不含值，供應商照常可用。

use std::collections::BTreeMap;

use serde_json::Value;

use super::definition::{self, ProviderSettings, ProvidersSettings};
use super::url_check;

/// 預設供應商只接受 `apiKey`，其他鍵忽略並警告（FR-323-02）。
const DEFAULT_PROVIDER_ONLY_KEY: &str = "apiKey";

/// 供應商層認得的鍵；其餘鍵不認得時警告鍵名，供應商照常可用（FR-323-06）。
const PROVIDER_KEYS: &[&str] = &[
    "apiKey",
    "baseURL",
    "name",
    "env",
    "api",
    "compatibility",
    "capabilities",
    "headers",
    "models",
];

/// 模型層認得的鍵。
const MODEL_KEYS: &[&str] = &["name", "limit", "compatibility", "capabilities"];

/// `limit` 層認得的鍵。
const LIMIT_KEYS: &[&str] = &["context", "output"];

/// `compatibility` 層認得的鍵。
const COMPAT_KEYS: &[&str] = &["maxTokensField"];

/// `capabilities` 層認得的鍵。
const CAPABILITIES_KEYS: &[&str] = &["input", "reasoning"];

/// `reasoning` 層認得的鍵。
const REASONING_KEYS: &[&str] = &["supported", "effort"];

/// FR-323-40：不得設定的標頭名稱（不分大小寫）。
const BANNED_HEADER_NAMES: &[&str] = &[
    "authorization",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "content-type",
    "user-agent",
];

/// HTTP token 字元（英數與 `!#$%&'*+-.^_`|~`）。
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}

/// `env` 不接受的變數名（FR-323-18）：移除後子程序無法運作，視為定義無效。
const BANNED_ENV_VARS: &[&str] = &["PATH", "HOME", "SHELL", "USER", "LANG", "TMPDIR"];

/// 供應商 `env` 變數名是否被禁止（精確比對，或 `LD_` 開頭）。
fn banned_env_var(name: &str) -> bool {
    BANNED_ENV_VARS.iter().any(|&b| b.eq_ignore_ascii_case(name)) || name.starts_with("LD_")
}

/// 單一層的解析結果：可用的供應商、停用的供應商（id → 原因）、顯示警告（不含值）。
pub struct ProviderLayerParse {
    pub providers: ProvidersSettings,
    pub disabled: BTreeMap<String, String>,
    pub notices: Vec<String>,
}

/// 逐一解析 `providers` 區段（FR-323-06：一筆錯誤只影響該筆）。
pub fn parse_providers_section(value: Option<&Value>) -> ProviderLayerParse {
    let mut providers = ProvidersSettings::new();
    let mut disabled = BTreeMap::new();
    let mut notices = Vec::new();

    let Some(Value::Object(map)) = value else {
        if value.is_some() {
            notices.push("providers：必須是 JSON 物件".into());
        }
        return ProviderLayerParse { providers, disabled, notices };
    };

    for (id, entry) in map {
        match parse_provider_entry(id, entry, &mut notices) {
            Ok(settings) => {
                providers.insert(id.clone(), settings);
            }
            Err(reason) => {
                // `moda` 永遠不進 disabled：錯誤以 notice 顯示並略過該鍵。
                if id == definition::DEFAULT_PROVIDER {
                    notices.push(format!("providers.{id}：{reason}"));
                } else {
                    disabled.insert(id.clone(), reason.clone());
                    notices.push(format!("providers.{id}：{reason}"));
                }
            }
        }
    }

    ProviderLayerParse { providers, disabled, notices }
}

/// 解析單一供應商定義。錯誤回傳停用原因（不含金鑰值）；警告寫入 `notices`。
fn parse_provider_entry(
    id: &str,
    entry: &Value,
    notices: &mut Vec<String>,
) -> Result<ProviderSettings, String> {
    let Value::Object(map) = entry else {
        return Err("供應商定義必須是 JSON 物件".into());
    };

    // FR-323-02：供應商 id 格式；保留 id 有自己的原因文字。
    if definition::RESERVED_PROVIDER_IDS.contains(&id) {
        return Err(format!("供應商 id `{id}` 為保留名稱，第 2 期才開放自行定義"));
    }
    if !definition::is_valid_provider_id(id) {
        return Err(format!(
            "供應商 id `{id}` 無效：只能使用小寫英數、`-`、`_`、`.`，以英數開頭，最長 64 字元"
        ));
    }

    let mut ps = ProviderSettings::default();
    for (key, value) in map {
        if id == definition::DEFAULT_PROVIDER && key != DEFAULT_PROVIDER_ONLY_KEY {
            // FR-323-02：`moda` 保留，只接受 apiKey，其他鍵忽略並警告，
            // 端點仍用 model.endpoint。
            notices.push(format!("providers.{id}：不認得的鍵 {key}"));
            continue;
        }
        match key.as_str() {
            "apiKey" => {
                if id == definition::DEFAULT_PROVIDER {
                    match value_string(key, value) {
                        Ok(v) => ps.api_key = v,
                        Err(reason) => notices.push(format!("providers.{id}：{reason}")),
                    }
                } else {
                    ps.api_key = value_string(key, value)?;
                }
            }
            "baseURL" => ps.base_url = value_string(key, value)?,
            "name" => ps.name = value_string(key, value)?,
            "env" => ps.env = value_env(key, value)?,
            "api" => ps.api = Some(value_api(key, value)?),
            "compatibility" => ps.compatibility = Some(parse_compatibility(id, key, value, notices)?),
            "capabilities" => ps.capabilities = Some(parse_capabilities(id, key, value, notices)?),
            "headers" => ps.headers = Some(parse_headers(key, value)?),
            "models" => ps.models = parse_models(id, key, value, notices)?,
            _ => notices.push(format!("providers.{id}：不認得的鍵 {key}")),
        }
    }

    // 自訂供應商的 baseURL 為必填且必須通過網址檢查（FR-323-05）；`moda` 端點仍用 model.endpoint。
    if id != definition::DEFAULT_PROVIDER {
        if ps.base_url.is_empty() {
            return Err("baseURL：缺少必填欄位".into());
        }
        url_check::check_base_url(&ps.base_url).map_err(|reason| format!("baseURL：{reason}"))?;
    }

    // FR-323-18：`env` 不接受會讓子程序無法運作的變數名（AC-29）。
    for name in &ps.env {
        if banned_env_var(name) {
            return Err(format!("env：禁止的變數名 {name}"));
        }
    }

    Ok(ps)
}

fn value_string(key: &str, value: &Value) -> Result<String, String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        _ => Err(format!("{key} 必須是字串")),
    }
}

fn value_env(key: &str, value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::Array(arr) => arr
            .iter()
            .enumerate()
            .map(|(i, item)| match item {
                Value::String(text) => Ok(text.clone()),
                _ => Err(format!("{key}[{i}] 必須是字串")),
            })
            .collect::<Result<Vec<String>, String>>(),
        _ => Err(format!("{key} 必須是字串陣列")),
    }
}

/// `api` 協定值：認得 `chat-completions` 與 `responses`，其他值停用供應商（FR-323-01）。
fn value_api(key: &str, value: &Value) -> Result<String, String> {
    let api = value_string(key, value)?;
    if api != definition::API_CHAT_COMPLETIONS && api != definition::API_RESPONSES {
        return Err(format!(
            "{key}：未認得的協定值 `{api}`，可用值：chat-completions、responses"
        ));
    }
    Ok(api)
}

fn parse_compatibility(
    provider_id: &str,
    key: &str,
    value: &Value,
    notices: &mut Vec<String>,
) -> Result<definition::Compatibility, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut comp = definition::Compatibility::default();
    for (k, v) in map {
        match k.as_str() {
            "maxTokensField" => {
                comp.max_tokens_field = match v {
                    Value::String(text) => match text.as_str() {
                        "max_tokens" => Some(definition::MaxTokensField::MaxTokens),
                        "max_completion_tokens" => {
                            Some(definition::MaxTokensField::MaxCompletionTokens)
                        }
                        _ => return Err(format!("{key}.maxTokensField：未認得的值")),
                    },
                    _ => return Err(format!("{key}.maxTokensField 必須是字串")),
                };
            }
            _ => notices.push(format!("providers.{provider_id}.{key}：不認得的鍵 {k}")),
        }
    }
    Ok(comp)
}

fn parse_capabilities(
    provider_id: &str,
    key: &str,
    value: &Value,
    notices: &mut Vec<String>,
) -> Result<definition::Capabilities, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut caps = definition::Capabilities::default();
    for (k, v) in map {
        match k.as_str() {
            "input" => caps.input = parse_input(key, v)?,
            "reasoning" => caps.reasoning = Some(parse_reasoning(provider_id, key, v, notices)?),
            _ => notices.push(format!("providers.{provider_id}.{key}：不認得的鍵 {k}")),
        }
    }
    Ok(caps)
}

fn parse_input(
    key: &str,
    value: &Value,
) -> Result<Vec<definition::InputType>, String> {
    match value {
        Value::Array(arr) => arr
            .iter()
            .enumerate()
            .map(|(i, item)| match item {
                Value::String(text) => match text.as_str() {
                    "text" => Ok(definition::InputType::Text),
                    "image" => Ok(definition::InputType::Image),
                    _ => Err(format!("{key}.input[{i}]：未認得的輸入類型")),
                },
                _ => Err(format!("{key}.input[{i}] 必須是字串")),
            })
            .collect::<Result<Vec<definition::InputType>, String>>(),
        _ => Err(format!("{key}.input 必須是陣列")),
    }
}

fn parse_reasoning(
    provider_id: &str,
    key: &str,
    value: &Value,
    notices: &mut Vec<String>,
) -> Result<definition::ReasoningCapability, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key}.reasoning 必須是 JSON 物件"));
    };
    let mut reasoning = definition::ReasoningCapability::default();
    for (k, v) in map {
        match k.as_str() {
            "supported" => match v {
                Value::Bool(b) => reasoning.supported = *b,
                _ => return Err(format!("{key}.reasoning.supported 必須是布林值")),
            },
            "effort" => match v {
                Value::Array(arr) => {
                    reasoning.effort = arr
                        .iter()
                        .enumerate()
                        .map(|(i, e)| match e {
                            Value::String(text) => Ok(text.clone()),
                            _ => Err(format!("{key}.reasoning.effort[{i}] 必須是字串")),
                        })
                        .collect::<Result<Vec<String>, String>>()?;
                }
                _ => return Err(format!("{key}.reasoning.effort 必須是陣列")),
            },
            _ => notices.push(format!("providers.{provider_id}：不認得的鍵 {key}.reasoning.{k}")),
        }
    }
    Ok(reasoning)
}

/// FR-323-40：標頭名稱不得是受保護名稱，名稱與值不得含控制字元；值視為機密，
/// 訊息與 Debug 不印出值。
fn parse_headers(
    key: &str,
    value: &Value,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut headers = std::collections::BTreeMap::new();
    for (name, val) in map {
        let string_val = value_string(&format!("{key}.{name}"), val)?;
        if name.is_empty() || !name.chars().all(is_token_char) {
            return Err(format!("{key}：標頭名稱 `{name}` 無效"));
        }
        if string_val.chars().any(|c| c.is_control()) {
            return Err(format!("{key}：標頭 `{name}` 值不得含控制字元"));
        }
        let lower = name.to_ascii_lowercase();
        if BANNED_HEADER_NAMES.iter().any(|&banned| lower == banned) {
            return Err(format!("{key}：標頭 `{name}` 受保護，不可設定"));
        }
        headers.insert(name.clone(), string_val);
    }
    Ok(headers)
}

fn parse_models(
    provider_id: &str,
    key: &str,
    value: &Value,
    notices: &mut Vec<String>,
) -> Result<BTreeMap<String, definition::ProviderModel>, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut models = BTreeMap::new();
    for (model_key, model_value) in map {
        if model_key.contains('#') {
            // FR-323-07：模型名稱不得含 `#`；選用或寫在 models 時報錯。
            return Err(format!(
                "providers.{provider_id}.models.{model_key}：模型名稱 `{model_key}` 不得含 `#`"
            ));
        }
        let Value::Object(map) = model_value else {
            return Err(format!("providers.{provider_id}.models.{model_key} 必須是 JSON 物件"));
        };
        let mut entry = definition::ProviderModel::default();
        for (k, v) in map {
            match k.as_str() {
                "name" => entry.name = value_string(&format!("{key}.{model_key}.{k}"), v)?,
                "limit" => entry.limit = Some(parse_limit(provider_id, model_key, v, notices)?),
                "compatibility" => {
                    entry.compatibility = Some(parse_compatibility(provider_id, &format!("{key}.{model_key}.compatibility"), v, notices)?)
                }
                "capabilities" => {
                    entry.capabilities = Some(parse_capabilities(provider_id, &format!("{key}.{model_key}.capabilities"), v, notices)?)
                }
                _ => notices.push(format!("providers.{provider_id}.models.{model_key}：不認得的鍵 {k}")),
            }
        }
        models.insert(model_key.clone(), entry);
    }
    Ok(models)
}

fn parse_limit(
    provider_id: &str,
    model_key: &str,
    value: &Value,
    notices: &mut Vec<String>,
) -> Result<definition::ModelLimit, String> {
    let Value::Object(map) = value else {
        return Err(format!("models.{model_key}.limit 必須是 JSON 物件"));
    };
    let mut limit = definition::ModelLimit::default();
    for (k, v) in map {
        match k.as_str() {
            "context" => match v {
                Value::Number(n) => {
                    let Some(n) = n.as_u64().and_then(|n| u32::try_from(n).ok()) else {
                        return Err(format!(
                            "models.{model_key}.limit.context：必須是 0 以上 4294967295 以下的整數"
                        ));
                    };
                    limit.context = Some(n);
                }
                _ => return Err(format!("models.{model_key}.limit.context 必須是整數")),
            },
            "output" => match v {
                Value::Number(n) => {
                    let Some(n) = n.as_u64().and_then(|n| u32::try_from(n).ok()) else {
                        return Err(format!(
                            "models.{model_key}.limit.output：必須是 0 以上 4294967295 以下的整數"
                        ));
                    };
                    limit.output = Some(n);
                }
                _ => return Err(format!("models.{model_key}.limit.output 必須是整數")),
            },
            _ => notices.push(format!("providers.{provider_id}.models.{model_key}.limit：不認得的鍵 {k}")),
        }
    }
    Ok(limit)
}

#[cfg(test)]
mod tests;
