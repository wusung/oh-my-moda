//! MCP 工具結果的輸出上限（SA-315；REQ-294 FR-294-04、05）。

use crate::history::tokens_for_chars;
use crate::tool::output_limit::excerpt::{head_and_tail, saved_message, unsaved_message, PREVIEW_CHARS};
use crate::tool::output_limit::store::{Saved, ToolResults};
use crate::tool::output_limit::{self, OutputContext};
use serde_json::{json, Value};
use std::io::{self, Write};

const MAX_TOKENS_ENV: &str = "MAX_MCP_OUTPUT_TOKENS";
const DEFAULT_MAX_TOKENS: u64 = 25_000;
const DEFAULT_MAX_CHARS: usize = 50_000;
/// 工具宣告的上限最多採用這個值。
const MAX_DECLARED_CHARS: u64 = 500_000;
/// 每份存檔保留的量，與 Bash 相同。
const MAX_STORED_BYTES: usize = 64 * 1024 * 1024;

/// 多個文字區塊之間空一行。
const BLOCK_SEPARATOR: &str = "\n\n";

/// 成功結果的上限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    chars: usize,
    /// 工具宣告 `anthropic/maxResultSizeChars` 時不看 token 數。
    tokens: Option<u64>,
}

impl Limits {
    fn new(definition: &Value, env: Option<&str>) -> Self {
        let declared = definition["_meta"]["anthropic/maxResultSizeChars"].as_u64().filter(|n| *n > 0);
        if let Some(chars) = declared {
            return Self { chars: chars.min(MAX_DECLARED_CHARS) as usize, tokens: None };
        }
        let env = env.and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0);
        Self { chars: DEFAULT_MAX_CHARS, tokens: Some(env.unwrap_or(DEFAULT_MAX_TOKENS)) }
    }

    /// 含圖片的結果只看字元數。
    fn exceeded(&self, chars: usize, has_image: bool) -> bool {
        let tokens = self.tokens.filter(|_| !has_image);
        chars > self.chars || tokens.is_some_and(|max| tokens_for_chars(chars as u64) > max)
    }

    /// 無法存檔時摘錄的長度上限；token 上限以每 token 4 字元換算。
    fn excerpt_chars(&self) -> usize {
        let tokens = self.tokens.and_then(|n| usize::try_from(n).ok()).unwrap_or(usize::MAX);
        self.chars.min(tokens.saturating_mul(4))
    }
}

/// 錯誤結果的文字：過長時只留頭尾。
pub(super) fn error_text(text: String) -> String {
    head_and_tail(&text).unwrap_or(text)
}

/// 成功結果的文字超過上限時存檔，並以大小、路徑與預覽取代；圖片等其他內容保留。
/// `name` 是工具的完整名稱。沒有 agent 環境時不處理。
pub(super) fn limit_success(name: &str, definition: &Value, result: Value) -> Value {
    let Some(context) = output_limit::current() else { return result };
    let env = std::env::var(MAX_TOKENS_ENV).ok();
    apply(&context, name, Limits::new(definition, env.as_deref()), result)
}

fn is_text(block: &Value) -> bool {
    block["type"] == "text"
}

fn apply(context: &OutputContext, name: &str, limits: Limits, mut result: Value) -> Value {
    let Some(blocks) = result["content"].as_array() else { return result };
    let texts: Vec<&str> = blocks.iter().filter(|b| is_text(b)).filter_map(|b| b["text"].as_str()).collect();
    let text = texts.join(BLOCK_SEPARATOR);
    let chars = text.chars().count();
    if !limits.exceeded(chars, blocks.iter().any(|b| b["type"] == "image")) {
        return result;
    }
    let message = match save(&context.results, name, &text) {
        Ok(saved) => saved_message(&saved, &text, PREVIEW_CHARS.min(limits.excerpt_chars())),
        Err(e) => unsaved_message(text.len() as u64, chars as u64, &e, &text, &text, limits.excerpt_chars()),
    };
    let mut content = vec![json!({"type": "text", "text": message})];
    content.extend(blocks.iter().filter(|b| !is_text(b)).cloned());
    result["content"] = Value::Array(content);
    // 結構化內容與文字重複；保留會把完整內容送給模型。
    if let Some(result) = result.as_object_mut() {
        result.remove("structuredContent");
    }
    result
}

fn save(results: &ToolResults, name: &str, text: &str) -> io::Result<Saved> {
    let stored = &text.as_bytes()[..text.len().min(MAX_STORED_BYTES)];
    let path = results.save(name, |file| file.write_all(stored))?;
    Ok(Saved { path, total_bytes: text.len() as u64, stored_bytes: stored.len() as u64 })
}

#[cfg(test)]
mod tests;
