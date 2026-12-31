//! FR-202-04／AC-202-01：`OMMD_DEBUG`（舊名 `OMD_DEBUG`）開啟時，每回合送出模型前
//! 於 stderr 印出本次 request 實際送出的 tools 名稱清單。
//!
//! `run`（print）與 `run_streaming`（互動）共用本函式，兩條路徑格式一致；
//! 名稱取自送出的工具定義並依字母序排序，一回合只印一行，可機器解析：
//! `ommd: tools: [a, b, c]`。

use serde_json::Value;

/// 印出（若開啟 debug）後原樣回傳工具定義，供呼叫端直接送出。
pub(super) fn announce(defs: Vec<Value>) -> Vec<Value> {
    if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").is_some_and(|v| !v.is_empty()) {
        oh_my_moda_config::terminal_output::print(|| eprintln!("{}", format_line(&defs)));
    }
    defs
}

/// 組出 `ommd: tools: [..]` 行（名稱依字母序）。
pub(super) fn format_line(defs: &[Value]) -> String {
    let mut names: Vec<&str> = defs
        .iter()
        .filter_map(|d| d.pointer("/function/name").and_then(Value::as_str))
        .collect();
    names.sort_unstable();
    format!("ommd: tools: [{}]", names.join(", "))
}

#[cfg(test)]
mod tests;
