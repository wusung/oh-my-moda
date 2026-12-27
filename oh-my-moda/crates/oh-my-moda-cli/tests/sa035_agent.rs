//! SA-035：`--agent` / `--agents` 占位行為黑箱測試。Spawns 真實 `ommd` 二進位檔。
//!
//! AC:
//! - 未提供 `--agent`/`--agents` 時顯示 `Agent type: default`；
//! - `--agent demo --agents <正確 JSON> --print "test"` 顯示 `Agent type: demo`，
//!   不因解析錯誤退出；
//! - `--agents` 壞 JSON 時回報 `Error loading agent definitions: …` 並以非零退出。

use assert_cmd::Command;
use predicates::prelude::*;
mod common;

fn ommd() -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd
}

/// AC：未提供 --agent/--agents 時顯示 `Agent type: default`。
#[test]
fn agent_type_default_when_no_flags() {
    ommd()
        .args(["--print", "test"])
        .assert()
        .stderr(predicate::str::contains("Agent type: default"));
}

/// AC：`--agent demo --agents <正確 JSON> --print "test"` 顯示 `Agent type: demo`，
/// 不因解析錯誤退出（後續模型守門另行判定，此處僅驗證代理類型標記與解析）。
#[test]
fn agent_type_demo_with_valid_agents_json() {
    ommd()
        .args([
            "--agent",
            "demo",
            "--agents",
            r#"{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}"#,
            "--print",
            "test",
        ])
        .assert()
        .stderr(predicate::str::contains("Agent type: demo"));
}

/// AC：`--agents` 壞 JSON 時回報 `Error loading agent definitions: …` 並退出。
#[test]
fn invalid_agents_json_reports_error_and_exits() {
    ommd()
        .args(["--agents", "{bad"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error loading agent definitions:"));
}
