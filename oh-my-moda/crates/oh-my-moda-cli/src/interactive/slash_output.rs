//! 印出斜線命令的結果。技能說明、檔案內容、路徑等外部文字會併入輸出，因此預設整段過濾（D-186）。

use oh_my_moda_agent::terminal_text::{for_stderr, for_stdout};
use std::fmt::Display;

/// 輸出只含 ommd 自己的文字，並帶有自己的顏色或清除畫面的命令；新增的命令不要列入，除非符合這個條件。
const OWN_SEQUENCES: [&str; 4] = ["/clear", "/context", "/new", "/reset"];

pub(super) fn print(input: &str, result: Result<String, impl Display>) {
    let name = input.split_whitespace().next().unwrap_or_default();
    match result {
        Ok(output) if OWN_SEQUENCES.contains(&name) => println!("{output}"),
        Ok(output) => println!("{}", for_stdout(&output)),
        Err(e) => eprintln!("Error: {}", for_stderr(&e.to_string())),
    }
}
