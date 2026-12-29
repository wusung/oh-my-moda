//! REQ-124（SA-133）：`-p` 執行結束時，若 auto mode 曾無法核實某個動作，
//! 整次執行以失敗結束——json／stream-json 的 result `is_error: true`、
//! subtype `error_during_execution`、`errors` 帶可辨識訊息；text 輸出把訊息寫到
//! stderr；三種輸出退出碼一律 1（FR-124-01／04、NFR-124-01）。已輸出的
//! partial／stream 事件不受影響（NFR-124-03）。
//! `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` 為真時退回原行為（FR-124-02）。

use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_agent::unchecked_action;
use oh_my_moda_agent::tool::bash::tasks;
use serde_json::Value;
use std::io::{self, Write};

/// 輸出成功回答或無法核實的失敗結果後結束行程。
pub(super) async fn finish(output_format: &str, answer: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) -> ! {
    let failure = unchecked_action::take_failure();
    match (output_format, &failure) {
        ("json" | "stream-json", Some(action)) => {
            let mut result = make_result(true, "error_during_execution", answer);
            result["errors"] = serde_json::json!([action.message()]);
            println!("{result}");
        }
        ("json" | "stream-json", None) => println!("{}", make_result(false, "success", answer)),
        (_, Some(action)) => {
            print_text(answer);
            eprintln!("ommd: {}", action.message());
        }
        (_, None) => print_text(answer),
    }
    let _ = io::stdout().flush();
    // SA-191：等待 Starter::Main 的背景任務結束或到期，再離開（避免孤兒行程）。
    // 到期由 monitor_child 處理；等不到失敗路徑維持 exit(1)，由 atexit 兜底停止。
    tasks::wait_main_background_tasks().await;
    std::process::exit(if failure.is_some() { 1 } else { 0 });
}

/// 回答原樣輸出，結尾沒有換行時才補一個；沒有回答時不輸出（REQ-004 FR-004-15）。
fn print_text(answer: &str) {
    let end = if answer.is_empty() || answer.ends_with('\n') { "" } else { "\n" };
    print!("{}{end}", for_stdout(answer));
}
