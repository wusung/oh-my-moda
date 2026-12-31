//! `-p` 回合失敗時的輸出（AC-168-39）。從 `default::run` 拆出，避免單一函式超過模組化上限。

use std::io::{self, Write};

/// json／stream-json：`result` 事件印 stdout。text：續寫用完時的最後一段文字印 stdout，
/// 通知印 stderr（不混入 stdout）。
pub(super) fn print_failure(
    output_format: &str,
    e: &anyhow::Error,
    msg: &str,
    make_result: &dyn Fn(bool, &str, &str) -> serde_json::Value,
) {
    if super::print_budget::print(e, output_format, make_result) {
        let _ = io::stdout().flush();
        return;
    }
    match output_format {
        "json" | "stream-json" => {
            // D-390：API 錯誤照 Claude Code 為 `success`＋`is_error`；須先於文字比對，端點訊息可能含任何字串。
            let subtype = if oh_my_moda_agent::api_error::is_api_error(e) {
                "success"
            } else if msg.contains("maximum iterations") {
                "error_max_turns"
            } else {
                "error_during_execution"
            };
            println!("{}", make_result(true, subtype, msg));
        }
        _ => {
            if let Some(out) = e.downcast_ref::<oh_my_moda_agent::InterruptedOutput>() {
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&out.text));
            }
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(msg));
        }
    }
    let _ = io::stdout().flush();
}
