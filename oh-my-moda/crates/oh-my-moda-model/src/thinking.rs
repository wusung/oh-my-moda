//! D-089：thinking block（extended thinking）的型別、解析、請求參數與續回合回送。
//!
//! - 解析：anthropic 串流（`content_block_start`／`thinking_delta`／`signature_delta`）與非串流
//!   content 陣列；moda（OpenAI 相容）的 `reasoning_content`／`reasoning`（沒有 signature）。
//! - 請求：`MAX_THINKING_TOKENS`（或呼叫端預設，來自 settings `alwaysThinkingEnabled`）有值時帶
//!   `thinking:{type:"enabled",budget_tokens}`；未設不送（對標 Claude Code）。
//! - 續回合：內部 OpenAI 格式訊息以 [`WIRE_KEY`] 攜帶，anthropic 路徑原樣放回 text／tool_use
//!   之前；空白 block 不回送，無簽章的非空白 thinking 原樣回送（D-105 a20，端點自己產生的內容）。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// 內部 OpenAI 格式 assistant 訊息中攜帶 thinking 的欄位；不會送到 moda 端點。
pub const WIRE_KEY: &str = "thinking_blocks";
/// `alwaysThinkingEnabled` 開啟且未設 `MAX_THINKING_TOKENS` 時的預算（對標 Claude Code）。
pub const DEFAULT_BUDGET_TOKENS: u32 = 31_999;
/// Messages API 的 `budget_tokens` 下限。
pub const MIN_BUDGET_TOKENS: u32 = 1_024;

/// 一個 thinking block；序列化結果即 Messages API 的 content block。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ThinkingBlock {
    #[serde(rename = "thinking")]
    Thinking {
        #[serde(default)]
        thinking: String,
        /// 端點簽章；moda 等沒有簽章的來源為空字串。
        #[serde(default)]
        signature: String,
    },
    #[serde(rename = "redacted_thinking")]
    Redacted {
        #[serde(default)]
        data: String,
    },
    /// 供應商的輸出項目：推理項目原樣，其他項目只記順序（REQ-323 FR-323-35）。
    #[serde(rename = "provider_items")]
    ProviderItems {
        /// `<供應商 id>/<模型>`；只送回給同一個來源。
        origin: String,
        items: Vec<Value>,
    },
}

impl std::fmt::Debug for ThinkingBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Thinking { thinking, signature } => f
                .debug_struct("Thinking")
                .field("thinking", thinking)
                .field("signature", signature)
                .finish(),
            Self::Redacted { data } => f.debug_struct("Redacted").field("data", data).finish(),
            Self::ProviderItems { origin, items } => f
                .debug_struct("ProviderItems")
                .field("origin", origin)
                .field("item_count", &items.len())
                .finish(),
        }
    }
}

impl ThinkingBlock {
    /// 由 content block（串流的 `content_block` 或非串流 content 元素）建立；其他類型回 `None`。
    pub fn from_content_block(block: &Value) -> Option<Self> {
        let field = |k: &str| block.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        match block.get("type").and_then(Value::as_str)? {
            "thinking" => Some(Self::Thinking {
                thinking: field("thinking"),
                signature: field("signature"),
            }),
            "redacted_thinking" => Some(Self::Redacted { data: field("data") }),
            _ => None,
        }
    }

    /// 累加串流的 `thinking_delta`／`signature_delta`；其他 delta 忽略。
    pub fn push_delta(&mut self, delta: &Value) {
        let Self::Thinking { thinking, signature } = self else {
            return;
        };
        let field = |k: &str| delta.get(k).and_then(Value::as_str).unwrap_or("");
        match delta.get("type").and_then(Value::as_str) {
            Some("thinking_delta") => thinking.push_str(field("thinking")),
            Some("signature_delta") => signature.push_str(field("signature")),
            _ => {}
        }
    }

    /// 本體文字（token 估算用）；redacted 為加密資料；provider_items 無本體文字。
    pub fn body(&self) -> &str {
        match self {
            Self::Thinking { thinking, .. } => thinking,
            Self::Redacted { data } => data,
            Self::ProviderItems { .. } => "",
        }
    }

    /// 完全沒有內容（沒有文字也沒有簽章；provider_items 看 items 是否為空）。
    pub fn is_blank(&self) -> bool {
        match self {
            Self::Thinking { thinking, signature } => thinking.is_empty() && signature.is_empty(),
            Self::Redacted { data } => data.is_empty(),
            Self::ProviderItems { items, .. } => items.is_empty(),
        }
    }

    /// 可否回送給 anthropic 端點：thinking 須有簽章，redacted 須有資料，provider_items 不回送。
    pub fn is_replayable(&self) -> bool {
        match self {
            Self::Thinking { signature, .. } => !signature.is_empty(),
            Self::Redacted { data } => !data.is_empty(),
            Self::ProviderItems { .. } => false,
        }
    }
}

/// 解析非串流 content 陣列中的 thinking block（依原順序）。
pub fn from_content(blocks: &[Value]) -> Vec<ThinkingBlock> {
    blocks
        .iter()
        .filter_map(ThinkingBlock::from_content_block)
        .filter(|b| !b.is_blank())
        .collect()
}

/// 解析 OpenAI 相容 message 的 `reasoning_content`（優先）或 `reasoning` 字串。
pub fn from_openai_message(message: &Value) -> Vec<ThinkingBlock> {
    ["reasoning_content", "reasoning"]
        .iter()
        .filter_map(|k| message.get(k).and_then(Value::as_str))
        .find(|s| !s.is_empty())
        .map(|s| ThinkingBlock::Thinking { thinking: s.to_string(), signature: String::new() })
        .into_iter()
        .collect()
}

/// 轉成 content block JSON（stream-json 輸出用）；濾掉 `provider_items`，不得送到其他供應商。
pub fn to_content(blocks: &[ThinkingBlock]) -> Vec<Value> {
    blocks
        .iter()
        .filter(|b| !matches!(b, ThinkingBlock::ProviderItems { .. }))
        .map(|b| json!(b))
        .collect()
}

/// 把非空白的 thinking 掛到內部 OpenAI 格式的 assistant 訊息；沒有則不加欄位。
/// D-105 a20：無簽章的 thinking 也回送（工具續回合需以 thinking 開頭，否則 guard 會停用 thinking）。
pub fn attach(message: &mut Map<String, Value>, blocks: &[ThinkingBlock]) {
    let replay: Vec<Value> = blocks.iter().filter(|b| !b.is_blank()).map(|b| json!(b)).collect();
    if !replay.is_empty() {
        message.insert(WIRE_KEY.to_string(), Value::Array(replay));
    }
}

/// 取出 [`attach`] 掛上的 block，作為 anthropic assistant content 的開頭；濾掉 `provider_items`。
pub(crate) fn replay_blocks(message: &Value) -> Vec<Value> {
    message
        .get(WIRE_KEY)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|b| b.get("type").and_then(Value::as_str) != Some("provider_items"))
        .collect()
}

/// 解析預算：`MAX_THINKING_TOKENS` 的值優先（`0` 關閉），未設或無效時用 `default`。
fn resolve_budget(env: Option<&str>, default: Option<u32>) -> Option<u32> {
    env.and_then(|v| v.trim().parse::<u32>().ok()).or(default).filter(|&n| n > 0)
}

/// 夾到 API 允許範圍 `[1024, max_tokens)`；`max_tokens` 容不下最小預算時回 `None`。
fn clamp_budget(budget: u32, max_tokens: u32) -> Option<u32> {
    (max_tokens > MIN_BUDGET_TOKENS).then(|| budget.clamp(MIN_BUDGET_TOKENS, max_tokens - 1))
}

/// 進行中的 tool 回合是否以沒有 thinking 的 assistant 訊息開頭（例：中途才開啟、舊 transcript）。
/// 此時帶 thinking 參數會被 API 以 400 拒絕，該回合不啟用。
fn tool_turn_lacks_thinking(messages: &[Value]) -> bool {
    let types = |m: &Value| -> Vec<String> {
        m["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| b["type"].as_str().unwrap_or("").to_string())
            .collect()
    };
    let turn_start = messages
        .iter()
        .rposition(|m| m["role"] == "user" && types(m).iter().any(|t| t != "tool_result"))
        .map_or(0, |i| i + 1);
    messages[turn_start..].iter().find(|m| m["role"] == "assistant").is_some_and(|m| {
        let t = types(m);
        t.iter().any(|t| t == "tool_use") && !t.first().is_some_and(|t| t.ends_with("thinking"))
    })
}

/// 目前環境變數與 `default` 得出的預算；`None` 為不啟用。
pub(crate) fn configured_budget(default: Option<u32>) -> Option<u32> {
    resolve_budget(std::env::var("MAX_THINKING_TOKENS").ok().as_deref(), default)
}

/// 依設定在 anthropic 請求加上 `thinking` 參數；`default` 為未設 `MAX_THINKING_TOKENS` 時的預算。
pub(crate) fn apply_to_request(payload: &mut Value, max_tokens: u32, default: Option<u32>) {
    apply_budget(payload, max_tokens, configured_budget(default));
}

fn apply_budget(payload: &mut Value, max_tokens: u32, budget: Option<u32>) {
    let Some(wanted) = budget else {
        return;
    };
    if payload["messages"].as_array().is_some_and(|m| tool_turn_lacks_thinking(m)) {
        debug("thinking skipped: the current tool turn started without a thinking block");
        return;
    }
    let Some(budget) = clamp_budget(wanted, max_tokens) else {
        debug(&format!("thinking skipped: max_tokens {max_tokens} leaves no room for a thinking budget"));
        return;
    };
    if budget != wanted {
        debug(&format!("thinking budget adjusted from {wanted} to {budget} (max_tokens {max_tokens})"));
    }
    payload["thinking"] = json!({"type": "enabled", "budget_tokens": budget});
}

/// `OMMD_DEBUG` 開啟時輸出到 stderr（本 crate 不依賴 oh-my-moda-config）。
fn debug(message: &str) {
    if std::env::var("OMMD_DEBUG").is_ok_and(|v| !v.is_empty()) {
        eprintln!("ommd: {message}");
    }
}

#[cfg(test)]
mod tests;
