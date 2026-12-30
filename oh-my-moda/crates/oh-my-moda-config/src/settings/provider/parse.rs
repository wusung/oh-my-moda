//! FR-323-06：逐一解析 `providers` 區段的每一筆。
//!
//! 一筆錯誤只影響該筆（記為「停用＋原因」），其他供應商與 `moda` 照常；
//! 不認得的鍵只警告鍵名，不含值，供應商照常可用。

use std::collections::BTreeMap;
use std::path::Path;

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

/// 單一層的解析結果：可用的供應商、停用的供應商（id → 原因）。
/// 警告與錯誤皆由呼叫者的 `failures` 參數回傳（不分別追蹤 warnings）。
pub struct ProviderLayerParse {
    pub providers: ProvidersSettings,
    pub disabled: BTreeMap<String, String>,
}

/// 逐一解析 `providers` 區段（FR-323-06：一筆錯誤只影響該筆）。
/// `layer` 用於產生警告內容（project／local 層非 `moda` 整筆忽略，FR-323-03）；
/// `path` 僅由呼叫者包入警告，此處不印出檔案內容。
pub fn parse_providers_section(
    value: Option<&Value>,
    layer: &str,
    failures: &mut Vec<String>,
) -> ProviderLayerParse {
    let mut providers = ProvidersSettings::new();
    let mut disabled = BTreeMap::new();

    let Some(Value::Object(map)) = value else {
        return ProviderLayerParse { providers, disabled };
    };

    for (id, entry) in map {
        // FR-323-03：project 與 local 層除 `moda` 外整筆忽略並警告；供應商不進入
        // 可用清單，也不退回預設供應商，因為 id 仍算已定義（路徑由呼叫者包入）。
        if matches!(layer, "project" | "local") && id != definition::DEFAULT_PROVIDER {
            failures.push(format!("providers.{id}：{layer} 層忽略非 `moda` 供應商設定"));
            continue;
        }
        match parse_provider_entry(id, entry, layer, failures) {
            Ok(settings) => {
                providers.insert(id.clone(), settings);
            }
            Err(reason) => {
                disabled.insert(id.clone(), reason.clone());
                failures.push(format!("providers.{id}：{reason}"));
            }
        }
    }

    ProviderLayerParse { providers, disabled }
}

/// 解析單一供應商定義。錯誤回傳停用原因（不含金鑰值）；警告寫入 `warnings`。
fn parse_provider_entry(
    id: &str,
    entry: &Value,
    layer: &str,
    notices: &mut Vec<String>,
) -> Result<ProviderSettings, String> {
    let Value::Object(map) = entry else {
        return Err("供應商定義必須是 JSON 物件".into());
    };

    // FR-323-02：供應商 id 格式。
    if !definition::is_valid_provider_id(id) {
        return Err(format!("供應商 id `{id}` 無效：只能使用小寫英數、`-`、`_`、`.`，以英數開頭，最長 64 字元"));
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
            "apiKey" => ps.api_key = value_string(key, value)?,
            "baseURL" => ps.base_url = value_string(key, value)?,
            "name" => ps.name = value_string(key, value)?,
            "env" => ps.env = value_env(key, value)?,
            "api" => ps.api = Some(value_api(key, value)?),
            "compatibility" => ps.compatibility = Some(parse_compatibility(key, value, notices)?),
            "capabilities" => ps.capabilities = Some(parse_capabilities(key, value, notices)?),
            "headers" => ps.headers = Some(parse_headers(key, value)?),
            "models" => ps.models = parse_models(key, value, notices)?,
            _ => notices.push(format!("providers.{id}：不認得的鍵 {key}")),
        }
    }

    // 自訂供應商的 baseURL 必須通過網址檢查（FR-323-05）；`moda` 端點仍用 model.endpoint。
    if id != definition::DEFAULT_PROVIDER && !ps.base_url.is_empty() {
        url_check::check_base_url(&ps.base_url).map_err(|reason| format!("baseURL：{reason}"))?;
    }
    // 第 1 期僅認得 chat-completions；未設時預設為 chat-completions（FR-323-01）。
    if let Some(api) = &ps.api {
        if api != definition::API_CHAT_COMPLETIONS {
            return Err("api：未認得的協定值（第 1 期僅支援 chat-completions）".into());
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

/// `api` 協定值（第 1 期僅認得 chat-completions）。
fn value_api(key: &str, value: &Value) -> Result<String, String> {
    let api = value_string(key, value)?;
    if api != definition::API_CHAT_COMPLETIONS {
        return Err(format!("{key}：未認得的協定值 `{api}`"));
    }
    Ok(api)
}

fn parse_compatibility(
    key: &str,
    value: &Value,
    warnings: &mut Vec<String>,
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
                        _ => return Err(format!("{key}.maxTokensField：未認得的值 `{text}`")),
                    },
                    _ => return Err(format!("{key}.maxTokensField 必須是字串")),
                };
            }
            _ => warnings.push(format!("providers.{key}：不認得的鍵 {k}")),
        }
    }
    Ok(comp)
}

fn parse_capabilities(
    key: &str,
    value: &Value,
    warnings: &mut Vec<String>,
) -> Result<definition::Capabilities, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut caps = definition::Capabilities::default();
    for (k, v) in map {
        match k.as_str() {
            "input" => caps.input = parse_input(key, k, v)?,
            "reasoning" => caps.reasoning = Some(parse_reasoning(key, k, v, warnings)?),
            _ => warnings.push(format!("providers.{key}：不認得的鍵 {k}")),
        }
    }
    Ok(caps)
}

fn parse_input(
    provider_key: &str,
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
                    _ => Err(format!("{provider_key}.capabilities.input[{i}]：未認得的輸入類型 `{text}`")),
                },
                _ => Err(format!("{provider_key}.capabilities.input[{i}] 必須是字串")),
            })
            .collect::<Result<Vec<definition::InputType>, String>>(),
        _ => Err(format!("{provider_key}.capabilities.input 必須是陣列")),
    }
}

fn parse_reasoning(
    provider_key: &str,
    key: &str,
    value: &Value,
    warnings: &mut Vec<String>,
) -> Result<definition::ReasoningCapability, String> {
    let Value::Object(map) = value else {
        return Err(format!("{provider_key}.capabilities.reasoning 必須是 JSON 物件"));
    };
    let mut reasoning = definition::ReasoningCapability::default();
    for (k, v) in map {
        match k.as_str() {
            "supported" => match v {
                Value::Bool(b) => reasoning.supported = *b,
                _ => return Err(format!("{provider_key}.capabilities.reasoning.supported 必須是布林值")),
            },
            "effort" => match v {
                Value::Array(arr) => {
                    reasoning.effort = arr
                        .iter()
                        .map(|e| match e {
                            Value::String(text) => Ok(text.clone()),
                            _ => Err(format!("{provider_key}.capabilities.reasoning.effort 陣列項必須是字串")),
                        })
                        .collect::<Result<Vec<String>, String>>()?;
                }
                _ => return Err(format!("{provider_key}.capabilities.reasoning.effort 必須是陣列")),
            },
            _ => warnings.push(format!("providers.{provider_key}：不認得的鍵 capabilities.reasoning.{k}")),
        }
    }
    Ok(reasoning)
}

/// FR-323-40：標頭名稱不得是受保護名稱，名稱與值不得含換行；值視為機密，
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
        let string_val = value_string(name, val)?;
        if name.is_empty()
            || name.contains('\n')
            || name.contains('\r')
            || name.contains(':')
            || string_val.contains('\n')
            || string_val.contains('\r')
        {
            return Err(format!("{key}：標頭名稱 `{name}` 無效"));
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
    key: &str,
    value: &Value,
    warnings: &mut Vec<String>,
) -> Result<BTreeMap<String, definition::ProviderModel>, String> {
    let Value::Object(map) = value else {
        return Err(format!("{key} 必須是 JSON 物件"));
    };
    let mut models = BTreeMap::new();
    for (model_key, model_value) in map {
        if model_key.contains('#') {
            // FR-323-09：模型名稱不得含 `#`；寫在 models 時警告並略過該條目。
            warnings.push(format!("providers.{key}：模型名稱 `{model_key}` 含 `#`，已略過"));
            continue;
        }
        let Value::Object(map) = model_value else {
            return Err(format!("{key}.{model_key} 必須是 JSON 物件"));
        };
        let mut entry = definition::ProviderModel::default();
        for (k, v) in map {
            match k.as_str() {
                "name" => entry.name = value_string(k, v)?,
                "limit" => entry.limit = Some(parse_limit(key, model_key, k, v, warnings)?),
                "compatibility" => {
                    entry.compatibility = Some(parse_compatibility(&format!("{key}.{model_key}"), v, warnings)?)
                }
                "capabilities" => {
                    entry.capabilities = Some(parse_capabilities(&format!("{key}.{model_key}"), v, warnings)?)
                }
                _ => warnings.push(format!("providers.{key}.models.{model_key}：不認得的鍵 {k}")),
            }
        }
        models.insert(model_key.clone(), entry);
    }
    Ok(models)
}

fn parse_limit(
    provider_key: &str,
    model_key: &str,
    key: &str,
    value: &Value,
    warnings: &mut Vec<String>,
) -> Result<definition::ModelLimit, String> {
    let Value::Object(map) = value else {
        return Err(format!("{provider_key}.models.{model_key}.limit 必須是 JSON 物件"));
    };
    let mut limit = definition::ModelLimit::default();
    for (k, v) in map {
        match k.as_str() {
            "context" => match v {
                Value::Number(n) => limit.context = n.as_u64().and_then(|n| u32::try_from(n).ok()),
                _ => return Err(format!("{provider_key}.models.{model_key}.limit.context 必須是整數")),
            },
            "output" => match v {
                Value::Number(n) => limit.output = n.as_u64().and_then(|n| u32::try_from(n).ok()),
                _ => return Err(format!("{provider_key}.models.{model_key}.limit.output 必須是整數")),
            },
            _ => warnings.push(format!("providers.{provider_key}.models.{model_key}.limit：不認得的鍵 {k}")),
        }
    }
    Ok(limit)
}

#[cfg(test)]
mod tests;
