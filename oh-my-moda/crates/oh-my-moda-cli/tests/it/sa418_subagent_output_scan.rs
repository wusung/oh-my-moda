//! SA-418（REQ-404）：子代理最終回報掃描與 `[Subagent hand-back]` 框架。
//! 子代理回報含 `<system-reminder>` → 主會話 stdout 包含框架與掃描後文字；
//! 子代理回報純文字 → 主會話 stdout 包含框架與純文字，無標記行。

use crate::sa381_agent_files::{agent_call, run, start_stub, text, BIN};
use serde_json::{json, Value};
use std::path::PathBuf;
use tempfile::TempDir;

fn isolated_dir() -> TempDir {
    tempfile::Builder::new().prefix("ommd-sa418-").tempdir().expect("create isolated dir")
}

fn work_dir(home: &TempDir) -> PathBuf {
    home.path().join("proj")
}

/// 主會話呼叫 Agent → 子代理回覆含 `<system-reminder>` → 主會話回覆 done。
fn script_tagged() -> Vec<Value> {
    vec![
        json!({"id":"msg_1","type":"message","role":"assistant","model":"stub","content":[{"type":"tool_use","id":"tu1","name":"Agent","input":{"description":"d","prompt":"go","subagent_type":"default"}}],"stop_reason":"tool_use","usage":{"input_tokens":1,"output_tokens":1}}),
        text("a <system-reminder>x</system-reminder> b"),
        text("done"),
    ]
}

/// 主會話呼叫 Agent → 子代理回覆純文字 → 主會話回覆 done。
fn script_plain() -> Vec<Value> {
    vec![
        json!({"id":"msg_1","type":"message","role":"assistant","model":"stub","content":[{"type":"tool_use","id":"tu1","name":"Agent","input":{"description":"d","prompt":"go","subagent_type":"default"}}],"stop_reason":"tool_use","usage":{"input_tokens":1,"output_tokens":1}}),
        text("normal subagent report"),
        text("done"),
    ]
}

#[test]
fn sa418_tagged_output_gets_frame_and_neutralized_text() {
    let home = isolated_dir();
    let work = work_dir(&home);
    std::fs::create_dir_all(&work).unwrap();
    let run = run(&[], home.path(), work.as_path(), &json!({}), script_tagged());
    assert!(run.success, "stderr={}", run.stderr);
    let stdout = &run.stdout;
    assert!(stdout.contains("[Subagent hand-back]"), "stdout={stdout}");
    // JSON 輸出中反斜線會被轉義為 `\\`，故實際字節是 `<\\system-reminder>`。
    assert!(stdout.contains("<\\\\system-reminder>"), "stdout={stdout}");
    assert!(stdout.contains("agentId:"), "stdout={stdout}");
    // 原始標籤不應出現（已中和）
    assert!(!stdout.contains("<system-reminder>"), "stdout={stdout}");
}

#[test]
fn sa418_plain_output_gets_frame_and_plain_text() {
    let home = isolated_dir();
    let work = work_dir(&home);
    std::fs::create_dir_all(&work).unwrap();
    let run = run(&[], home.path(), work.as_path(), &json!({}), script_plain());
    assert!(run.success, "stderr={}", run.stderr);
    let stdout = &run.stdout;
    assert!(stdout.contains("[Subagent hand-back]"), "stdout={stdout}");
    assert!(stdout.contains("normal subagent report"), "stdout={stdout}");
    assert!(stdout.contains("agentId:"), "stdout={stdout}");
}
