pub mod config;

use crate::mcp::config::completions;
use serde_json::Value;
use std::collections::HashMap;

/// 註冊 MCP handlers
pub fn register_handlers(handlers: &mut HashMap<String, fn(Value) -> Value>) {
    handlers.insert("config.completions".to_string(), |args| {
        let input = args.as_str().unwrap_or("").to_string();
        let completions = completions(&input);
        serde_json::to_value(completions).unwrap_or(Value::Array(vec![]))
    });
}