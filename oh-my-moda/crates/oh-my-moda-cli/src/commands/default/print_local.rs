//! `-p` 在本機回答、不送模型的斜線指令：`/debug`、`/output-style`、`/permissions`。

use super::{print_debug, print_output_style, print_permissions};
use oh_my_moda_agent::agent::Agent;
use std::io::Write;

/// 指令的輸出（`Err` 為失敗原因）；不是這些指令時回傳 `None`。
pub(super) fn answer(prompt: &str, agent: &Agent) -> Option<Result<String, String>> {
    print_debug::answer(prompt)
        .map(Ok)
        .or_else(|| print_output_style::answer(prompt, agent))
        .or_else(|| print_permissions::answer(prompt, agent).map(Ok))
}

/// 印出結果並結束行程：成功 0，失敗 1（原因在 stderr）；不是這些指令或 `disabled` 時直接返回。
pub(super) fn handle(prompt: &str, disabled: bool, agent: &Agent) {
    if disabled {
        return;
    }
    let Some(answer) = answer(prompt, agent) else { return };
    let code = match answer {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(reason) => {
            eprintln!("ommd: {reason}");
            1
        }
    };
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}
