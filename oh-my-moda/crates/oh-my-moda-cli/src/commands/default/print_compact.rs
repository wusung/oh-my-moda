//! REQ-310 FR-310-03、裁決 11：`-p "/compact [指示]"`。
//! - text：成功輸出一個空行；失敗錯誤印在 stdout。
//! - json：成功 `result` 為空字串；失敗 `result` 為錯誤文字，`is_error: false`。
//! - stream-json：`status: "compacting"` → `status: null` 加 `compact_result` → `compact_boundary` → 摘要訊息 → `result`。
//! 結束碼一律 0。摘要請求的用量加入 `stats`，`result` 的 usage 與花費因此包含它。

use super::PrintStats;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::Mutex;

/// prompt 是 `/compact` 時執行並結束行程；否則（或 `disabled`）直接返回。
pub(super) async fn handle(
    prompt: &str,
    disabled: bool,
    agent: &Agent,
    format: &str,
    session_id: &str,
    stats: &Mutex<PrintStats>,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
) {
    let is_compact = registry::from_prompt(prompt).is_some_and(|c| c.print == PrintKind::Compact);
    if disabled || !is_compact {
        return;
    }
    let stream = format == "stream-json";
    let event = |v: Value| {
        if stream {
            println!("{v}");
            let _ = std::io::stdout().flush();
        }
    };
    let instructions = prompt.trim()["/compact".len()..].trim();
    let instructions = (!instructions.is_empty()).then_some(instructions);
    event(json!({"type": "system", "subtype": "status", "status": "compacting", "session_id": session_id}));
    match oh_my_moda_cli::compact_run::run(agent, instructions, session_id.to_string(), false).await {
        Ok(out) => {
            if let Some(u) = out.usage {
                let mut s = stats.lock().unwrap_or_else(|e| e.into_inner());
                s.input_tokens += u.input_tokens;
                s.output_tokens += u.output_tokens;
            }
            event(json!({"type": "system", "subtype": "status", "status": null, "compact_result": "success", "session_id": session_id}));
            event(json!({
                "type": "system",
                "subtype": "compact_boundary",
                "trigger": "manual",
                "pre_tokens": out.pre_tokens,
                "post_tokens": out.post_tokens,
                "duration_ms": out.duration_ms,
                "session_id": session_id,
            }));
            event(json!({
                "type": "user",
                "isCompactSummary": true,
                "session_id": session_id,
                "message": {"role": "user", "content": [{"type": "text", "text": out.summary}]},
            }));
            match format {
                "json" | "stream-json" => println!("{}", make_result(false, "success", "")),
                _ => println!(),
            }
        }
        Err(e) => {
            event(json!({"type": "system", "subtype": "status", "status": null, "compact_result": "failed", "session_id": session_id}));
            match format {
                "json" | "stream-json" => println!("{}", make_result(false, "success", &e.to_string())),
                _ => println!("{e}"),
            }
        }
    }
    std::process::exit(0)
}
