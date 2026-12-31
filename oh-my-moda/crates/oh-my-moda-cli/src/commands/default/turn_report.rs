//! `-p` 一個回合結束時的輸出；單次執行與 stream-json 多輪共用。

use super::structured_output::{self, StructuredOutput};
use super::{print_failure, unchecked_action};
use oh_my_moda_config::settings::Settings;
use serde_json::Value;

/// 印出回答或失敗原因，回傳是否失敗。
pub(super) fn print(
    turn: anyhow::Result<String>,
    format: &str,
    settings: &Settings,
    structured: &StructuredOutput,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
) -> bool {
    match turn {
        Ok(answer) => unchecked_action::print(format, &structured.answer(answer), make_result),
        Err(e) => {
            if !structured_output::print_exhausted(&e, format, make_result) {
                let msg = crate::commands::setup_token::describe_model_error(&e, settings);
                print_failure::print_failure(format, &e, &msg, make_result);
            }
            true
        }
    }
}
