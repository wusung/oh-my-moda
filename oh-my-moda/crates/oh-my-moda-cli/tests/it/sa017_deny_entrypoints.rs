//! SA-017／REQ-013、REQ-016 FR-016-06：裸名 `--disallowed-tools Bash` 的內建工具不得送往模型，
//! 包括不走 `-p`／互動主路徑的子命令入口（agent-prompt、forward-subagent）。
//!
//! 每個入口先以對照組確認沒有 deny 時 `bash` 確實在請求中，避免空轉通過。
//! stub 沒有腳本回應，子命令會以「空回應」結束（結束碼非 0）；此處只檢查第 0 次請求的工具清單。
//! agent-prompt 走 OpenAI 相容格式（`function.name`），forward-subagent 走 Anthropic 格式（`name`），兩種都要讀。
#![cfg(unix)]

use crate::d182_support::*;
use serde_json::{json, Value};
use crate::d182_support;

/// 第 0 次請求送出的工具名稱（兩種請求格式）；必須至少有一個工具，否則對照組無意義。
fn offered(run: &Run) -> Vec<String> {
    let req = run.requests.first().unwrap_or_else(|| panic!("無請求：{}", run.stderr));
    let names: Vec<String> = req["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t: &Value| t["name"].as_str().or(t["function"]["name"].as_str()).map(str::to_string))
        .collect();
    assert!(!names.is_empty(), "請求未帶工具清單：{req}");
    names
}

fn has_bash(names: &[String]) -> bool {
    names.iter().any(|n| n.eq_ignore_ascii_case("bash"))
}

#[test]
fn agent_prompt_control_offers_bash_without_deny() {
    let (run, _) = Env::new().command_status(&["agent-prompt", "general-purpose", "hi"], json!({}), vec![], &[]);
    assert!(has_bash(&offered(&run)), "對照組應含 bash：{:?}", offered(&run));
}

#[test]
fn agent_prompt_removes_bare_denied_builtin() {
    let (run, _) = Env::new().command_status(&["--disallowed-tools", "Bash", "agent-prompt", "general-purpose", "hi"], json!({}), vec![], &[]);
    assert!(!has_bash(&offered(&run)), "agent-prompt 仍送出被 deny 的 bash：{:?}", offered(&run));
}

#[test]
fn forward_subagent_control_offers_bash_without_deny() {
    let (run, _) = Env::new().command_status(&["forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi"], json!({}), vec![], &[]);
    assert!(has_bash(&offered(&run)), "對照組應含 bash：{:?}", offered(&run));
}

#[test]
fn forward_subagent_removes_bare_denied_builtin() {
    let (run, _) = Env::new().command_status(
        &["--disallowed-tools", "Bash", "forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi"],
        json!({}),
        vec![],
        &[],
    );
    assert!(!has_bash(&offered(&run)), "forward-subagent 仍送出被 deny 的 bash：{:?}", offered(&run));
}
