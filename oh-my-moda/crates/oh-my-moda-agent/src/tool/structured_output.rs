//! `StructuredOutput` 工具（SA-310／REQ-019 FR-019-03、04、06）：模型以它交出符合 `--json-schema` 的結果。
//! 只有 `-p` 搭配 `--json-schema` 時由 CLI 登記；子代理沒有這個工具。

use async_trait::async_trait;
use serde_json::Value;
use std::any::Any;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub const STRUCTURED_OUTPUT_TOOL_NAME: &str = "StructuredOutput";
/// 不符 schema 累計這麼多次就結束，與 Claude Code 相同。
pub const MAX_ATTEMPTS: u32 = 5;
const DESCRIPTION: &str = "Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response to provide the structured output.";
const ACCEPTED: &str = "Structured output provided successfully";

#[derive(Default)]
struct State {
    output: Option<Value>,
    failures: u32,
}

/// 工具與 CLI 共用的結果。
#[derive(Clone, Default)]
pub struct StructuredResult(Arc<Mutex<State>>);

impl StructuredResult {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 最近一次符合 schema 的結果。
    pub fn get(&self) -> Option<Value> {
        self.state().output.clone()
    }

    /// 開始新的回合：清除上一個回合的結果與不符次數。
    pub fn reset(&self) {
        *self.state() = State::default();
    }
}

/// 不符 schema 的次數已達 [`MAX_ATTEMPTS`]；這個回合立即結束。
#[derive(Debug)]
pub struct AttemptsExhausted(String);

impl std::fmt::Display for AttemptsExhausted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to provide valid structured output after {MAX_ATTEMPTS} attempts — last StructuredOutput error: {}", self.0)
    }
}

impl std::error::Error for AttemptsExhausted {}

pub struct StructuredOutputTool {
    schema: Value,
    validator: jsonschema::Validator,
    result: StructuredResult,
}

impl StructuredOutputTool {
    /// `validator` 由 `schema` 編譯而來。
    pub fn new(schema: Value, validator: jsonschema::Validator, result: StructuredResult) -> Self {
        Self { schema, validator, result }
    }
}

#[async_trait]
impl super::Tool for StructuredOutputTool {
    fn name(&self) -> String {
        STRUCTURED_OUTPUT_TOOL_NAME.to_string()
    }

    fn description(&self) -> String {
        DESCRIPTION.to_string()
    }

    /// 只把結果交給 ommd，不改變任何內容。
    fn requires_permission(&self) -> bool {
        false
    }

    /// 使用者的 schema 原樣送出。
    fn input_schema(&self) -> Value {
        self.schema.clone()
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let invalid = super::invalid_args::error(STRUCTURED_OUTPUT_TOOL_NAME, &args);
        let mismatch = invalid.or_else(|| self.validator.validate(&args).err().map(|e| {
            let path = e.instance_path().to_string();
            let path = if path.is_empty() { "/" } else { path.as_str() };
            format!("Output does not match required schema: {path}: {e}")
        }));
        let mut state = self.result.state();
        let Some(mismatch) = mismatch else {
            state.output = Some(args);
            return Ok(Value::from(ACCEPTED));
        };
        state.failures += 1;
        if state.failures >= MAX_ATTEMPTS {
            return Err(AttemptsExhausted(mismatch).into());
        }
        Err(anyhow::anyhow!(mismatch))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

/// 回給模型的文字，與 Claude Code 相同為純文字，不是 JSON。
pub(crate) fn result_text(result: &Value) -> String {
    result.get("error").unwrap_or(result).as_str().map_or_else(|| result.to_string(), str::to_string)
}

#[cfg(test)]
mod tests;
