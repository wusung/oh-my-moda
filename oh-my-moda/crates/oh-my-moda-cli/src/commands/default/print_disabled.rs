//! `-p` 加上 `--disable-slash-commands`（REQ-027 FR-027-04）：內建命令不執行，也不送給模型。
//! 自訂命令、技能、未知名稱與審查指令（Claude Code 歸為技能）不在此處理，原文送給模型。

use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use serde_json::Value;
use std::io::Write;

/// prompt 是內建命令時回傳說明；否則回傳 `None`。
pub(super) fn answer(prompt: &str) -> Option<String> {
    let command = registry::from_prompt(prompt).filter(|c| c.print != PrintKind::ForegroundReview)?;
    Some(format!("{} isn't available in this environment.", command.name))
}

/// prompt 是內建命令而且 `disabled` 時輸出說明並結束行程（結束碼 0）；否則直接返回。
pub(super) fn handle(prompt: &str, disabled: bool, format: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) {
    let Some(text) = answer(prompt).filter(|_| disabled) else { return };
    match format {
        "json" | "stream-json" => println!("{}", make_result(false, "success", &text)),
        _ => println!("{text}"),
    }
    let _ = std::io::stdout().flush();
    std::process::exit(0)
}
