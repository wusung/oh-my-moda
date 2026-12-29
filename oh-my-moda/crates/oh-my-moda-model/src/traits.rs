use async_trait::async_trait;
use futures::Stream;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

/// Longest tool name each endpoint type accepts (REQ-287 NFR-287-03, OQ-3).
pub mod tool_name_limit {
    /// Anthropic Messages (`/v1/messages`).
    pub const ANTHROPIC_MESSAGES: usize = 128;
    /// moda／OpenAI compatible (`/chat/completions`).
    pub const OPENAI_COMPATIBLE: usize = 64;
}

/// The trait that defines the interface for a model.
#[async_trait]
pub trait Model: Send + Sync {
    /// Generate a response from the model given a prompt and optional tools.
    ///
    /// # Arguments
    ///
    /// * `prompt` - The prompt to send to the model.
    /// * `tools` - Optional tools that the model can use. Each tool is a JSON schema.
    ///
    /// # Returns
    ///
    /// A `Generation` struct containing the model's response and any tool calls.
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error>;

    /// Generate a response from the model, forwarding raw streaming events
    /// (Anthropic SSE event JSON objects) to `sink` as they arrive.
    ///
    /// The default implementation ignores `sink` and falls back to
    /// [`Model::generate`]; implementations whose endpoint supports SSE
    /// (e.g. Anthropic Messages) should override this to emit the raw
    /// `message_start` / `content_block_*` / `message_delta` / `message_stop`
    /// events so callers can re-emit them as `stream-json` output.
    async fn generate_with_events(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<Generation, anyhow::Error> {
        let _ = sink;
        self.generate(prompt, tools).await
    }

    /// Generate a response from the model in a streaming fashion.
    ///
    /// # Arguments
    ///
    /// * `prompt` - The prompt to send to the model.
    /// * `tools` - Optional tools that the model can use.
    ///
    /// # Returns
    ///
    /// A stream of `GenerationChunk` structs.
    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    >;

    /// Return a clone of this model bound to `model` (same endpoint,
    /// credentials and configuration; only the model name differs).
    ///
    /// Returns `None` when the implementation cannot switch model. Used by
    /// the fallback-model chain (REQ-174); a chain entry that cannot be
    /// instantiated is skipped, never a panic.
    fn with_model(&self, _model: &str) -> Option<Arc<dyn Model>> {
        None
    }

    /// 回傳「fallback 鏈還有下一個模型」的複本：5xx／overloaded 只重試 2 次就交還呼叫端切換
    /// （FR-168-24）。`None` 表示實作本身不重試，呼叫端照用原實例。
    fn with_fallback_next(&self) -> Option<Arc<dyn Model>> {
        None
    }

    /// 主對話的請求是否帶 `thinking`（狀態列顯示用）。
    fn thinking_enabled(&self) -> bool {
        false
    }

    /// The model name this instance sends in requests, if known.
    ///
    /// Used only for notices and error messages; never for authorization.
    fn model_name(&self) -> Option<String> {
        None
    }

    /// Longest tool name accepted by the endpoint type this model sends to.
    fn max_tool_name_len(&self) -> usize {
        tool_name_limit::OPENAI_COMPATIBLE
    }

    /// 模型端點 base URL（供 model_limits 快取查閱；同步，不發網路請求）。
    /// 預設回 `None`，表示呼叫端應退回固定預設（如 `ASSUMED_CONTEXT_WINDOW`）。
    fn endpoint(&self) -> Option<&str> {
        None
    }

    /// 模型清單回報的 context window（token）；未知回 `None`。清單每程序只抓一次，
    /// 與 `max_tokens` 共用快取（見 `model_limits::limits_for`）。
    async fn context_window(&self) -> Option<u32> {
        None
    }
}

/// 快取寫入依保留時間的細分；端點沒有回報時全為 0（視為 5 分鐘）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CacheCreation {
    pub ephemeral_5m_input_tokens: u64,
    pub ephemeral_1h_input_tokens: u64,
}

impl CacheCreation {
    /// 由端點回報的 `usage` 讀取；沒有這個欄位時回 `None`。
    pub fn from_usage(usage: &Value) -> Option<Self> {
        serde_json::from_value(usage.get("cache_creation")?.clone()).ok()
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Token usage of a single model call. `None` when the endpoint does not
/// report usage (older/abstract endpoints). Values are best-effort as
/// reported by the endpoint; ommd does not bill on its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    /// D-243：寫入與讀取提示快取的輸入 token，不含在 `input_tokens` 內；舊 transcript 沒有這兩個欄位。
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
    /// `cache_creation_input_tokens` 的細分（D-238）。
    #[serde(default, skip_serializing_if = "CacheCreation::is_empty")]
    pub cache_creation: CacheCreation,
    pub output_tokens: u64,
    /// D-081：本次模型呼叫的 API 耗時（ms）；endpoint 未回報時為 0。隨 usage 寫入 session transcript。
    #[serde(default)]
    pub api_duration_ms: u64,
    /// D-048：回應的 `stop_reason`（endpoint 有回報時）；隨 usage 一起寫入 session transcript。
    pub stop_reason: Option<crate::stop_reason::StopReason>,
}

impl Usage {
    /// 這次請求的全部輸入，含快取。
    pub fn total_input_tokens(&self) -> u64 {
        self.input_tokens + self.cache_creation_input_tokens + self.cache_read_input_tokens
    }

    /// 端點是否回報了用量；只有 `stop_reason` 時 token 全為 0。
    pub fn has_tokens(&self) -> bool {
        self.total_input_tokens() + self.output_tokens > 0
    }

    /// Anthropic Messages API 格式的 `usage` 物件（transcript 與 `assistant` 事件）。
    pub fn to_api_json(&self) -> Value {
        let mut usage = serde_json::json!({
            "input_tokens": self.input_tokens,
            "cache_creation_input_tokens": self.cache_creation_input_tokens,
            "cache_read_input_tokens": self.cache_read_input_tokens,
            "output_tokens": self.output_tokens,
            "api_duration_ms": self.api_duration_ms,
        });
        if !self.cache_creation.is_empty() {
            usage["cache_creation"] = serde_json::json!(self.cache_creation);
        }
        usage
    }
}

/// The response from a model generation.
#[derive(Debug, Clone, Default)]
pub struct Generation {
    /// D-089：thinking block（依端點回傳順序）；沒有時為空。
    pub thinking: Vec<crate::thinking::ThinkingBlock>,
    /// The text response from the model.
    pub text: String,
    /// Any tool calls that the model wants to execute.
    pub tool_calls: Vec<ToolCall>,
    /// Token usage as reported by the endpoint, when available (SA-012).
    pub usage: Option<Usage>,
}

/// A chunk of a streaming response.
#[derive(Debug, Clone, Default)]
pub struct GenerationChunk {
    /// D-089：此片段的 thinking 文字。
    pub thinking: Option<String>,
    /// The text chunk from the model.
    pub text: Option<String>,
    /// Any tool calls in this chunk.
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// A tool call that the model wants to execute.
#[derive(Debug, Clone)]
pub struct ToolCall {
    /// The ID of the tool call.
    pub id: String,
    /// The name of the tool to call.
    pub name: String,
    /// The arguments to pass to the tool, as a JSON object.
    pub args: Value,
}
