//! 回合失敗時的錯誤列（REQ-315 FR-315-11）。

use oh_my_moda_agent::api_error;
use oh_my_moda_cli::{dialogue, render};
use oh_my_moda_ui::theme::ColorDepth;
use std::io::IsTerminal;

/// 印出錯誤列。模型 API 的錯誤回傳所顯示的文字，供後續訊息引用；
/// 其他錯誤，或 stdin、stdout 不是終端時，沿用原本的文字並回傳 `None`。
pub(super) fn report(err: &anyhow::Error) -> Option<String> {
    let terminal = render::interactive() && std::io::stdout().is_terminal();
    let Some(text) = api_error::text(err).filter(|_| terminal) else {
        eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&err.to_string()));
        return None;
    };
    let cols = crossterm::terminal::size().map_or(80, |(cols, _)| cols as usize);
    let depth = if std::io::stderr().is_terminal() { dialogue::depth() } else { ColorDepth::None };
    eprintln!("{}", dialogue::error_message(&text, cols, depth));
    api_error::log(err);
    Some(text)
}
