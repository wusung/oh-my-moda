//! D-048：模型回應的 `stop_reason`（Anthropic Messages API）。
//!
//! 隨 [`crate::traits::Usage`] 回傳（`Usage` 為 `Copy`，故用列舉而非字串），供 session
//! transcript 記錄（對齊 Claude Code transcript 的 `message.stop_reason`）與錯誤訊息使用。

use serde::{Deserialize, Serialize};

/// 回應結束原因；未知值歸為 [`StopReason::Other`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Refusal,
    Other,
}

impl StopReason {
    /// 由 API 字串解析。
    pub fn parse(s: &str) -> Self {
        match s {
            "end_turn" => Self::EndTurn,
            "max_tokens" => Self::MaxTokens,
            "stop_sequence" => Self::StopSequence,
            "tool_use" => Self::ToolUse,
            "pause_turn" => Self::PauseTurn,
            "refusal" => Self::Refusal,
            _ => Self::Other,
        }
    }

    /// API 字串形式（[`StopReason::Other`] → `"other"`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::Refusal => "refusal",
            Self::Other => "other",
        }
    }
}

impl std::fmt::Display for StopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
