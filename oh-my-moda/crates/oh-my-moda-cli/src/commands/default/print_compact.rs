//! REQ-310 FR-310-03、裁決 11：`-p "/compact [指示]"`。
//! 成功：text 輸出一個空行，json 的 `result` 為空字串，結束碼 0。
//! 失敗（含沒有對話）：錯誤印在 stdout，結束碼 0，`is_error: false`。
//! `stream-json` 的過程事件（compacting、compact_boundary 等）本批未實作，見 PR 說明。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use serde_json::Value;

/// prompt 是 `/compact` 時執行並結束行程；否則（或 `disabled`）直接返回。
pub(super) async fn handle(prompt: &str, disabled: bool, agent: &Agent, format: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) {
    let is_compact = registry::from_prompt(prompt).is_some_and(|c| c.print == PrintKind::Compact);
    if disabled || !is_compact {
        return;
    }
    let instructions = prompt.trim()["/compact".len()..].trim();
    let instructions = (!instructions.is_empty()).then_some(instructions);
    match agent.compact(instructions).await {
        Ok(_) => match format {
            "json" | "stream-json" => println!("{}", make_result(false, "success", "")),
            _ => println!(),
        },
        Err(e) => match format {
            "json" | "stream-json" => println!("{}", make_result(false, "success", &e.to_string())),
            _ => println!("{e}"),
        },
    }
    std::process::exit(0)
}
