//! SA-333（REQ-304 B）：git 唯讀命令的端對端接線（AC-304-02、AC-304-11 的 commit、AC-304-21）。
//!
//! 每個測試在暫存目錄建立 repo；判定的細節由 `oh-my-moda-config` 的測試檢查，這裡確認接線：唯讀的真的執行，
//! 印出被 deny 的 `.env` 內容的不執行，寫入的命令仍被拒絕。
#![cfg(unix)]

use crate::d148_support::*;
use crate::d148_support;
use serde_json::{json, Value};
use std::process::Command;

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({ "command": command }))
}

/// 在 `<P>` 建立 repo：兩次提交；`.env` 內容 `TOPSECRET`；`src/a.rs` 有未提交的變動。
/// git 在測試行程內執行，不讀使用者的全域設定。
fn repo(env: &Env) {
    env.put("<P>/.env", "TOPSECRET\n");
    env.put("<P>/src/a.rs", "fn v1\n");
    let dir = env.path("<P>");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&dir)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", env.path("<H>"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .output()
            .expect("git 可以執行");
        assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["-c", "init.defaultBranch=main", "init", "-q"]);
    git(&["add", ".env", "src/a.rs"]);
    git(&["commit", "-q", "-m", "one"]);
    env.put("<P>/src/a.rs", "fn v2\n");
    git(&["commit", "-q", "-am", "two"]);
    env.put("<P>/src/a.rs", "fn dirty\n");
}

/// 執行成功（有 `status`，沒有被拒絕）。
#[track_caller]
fn executed(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(!run.denied(i) && run.results[i].0.contains("\"status\""), "應執行 {command}：{:?}", run.results[i]);
    }
}

/// 被拒絕或未執行，而且沒有 `status`。
#[track_caller]
fn refused(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        let (text, is_error) = &run.results[i];
        let stopped = run.denied(i) || text.contains("NOT performed");
        assert!(*is_error && stopped && !text.contains("\"status\""), "不應執行 {command}：{text}");
    }
}

/// AC-304-02：唯讀的 git 命令不詢問就執行。
#[test]
fn ac_304_02_git_read_only_commands_run_without_asking() {
    let env = Env::new();
    repo(&env);
    let commands = ["git status", "git log --oneline", "git diff --stat", "git branch --show-current", "git show --stat HEAD"];
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    executed(&env.run(json!({}), &[], &calls), &commands);
}

/// AC-304-21：deny `Read(./.env)` 時，會印出 `.env` 內容的 git 命令不執行，工具結果不含 `TOPSECRET`。
#[test]
fn ac_304_21_secret_is_not_printed_under_deny() {
    let env = Env::new();
    repo(&env);
    let commands = ["git show HEAD:.env", "git diff -- .env", "git log -p -- .", "git grep TOP", "git cat-file -p HEAD:.env"];
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    let run = env.deny(&["Read(./.env)"], &calls);
    refused(&run, &commands);
    for (i, command) in commands.iter().enumerate() {
        assert!(!run.results[i].0.contains("TOPSECRET"), "{command} 印出了 .env：{}", run.results[i].0);
    }
}

/// AC-304-21：不涵蓋 `.env` 的寫法仍執行。
#[test]
fn ac_304_21_other_files_still_run_under_deny() {
    let env = Env::new();
    repo(&env);
    let commands = ["git show HEAD:src/a.rs", "git log -p -- src/a.rs", "git status"];
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    let run = env.deny(&["Read(./.env)"], &calls);
    executed(&run, &commands);
    assert!(run.results[0].0.contains("fn v2"), "{}", run.results[0].0);
}

/// AC-304-11（非互動部分）：`git status` 不詢問，`git commit -m x` 詢問（寫入不放行）。
#[test]
fn ac_304_11_git_commit_still_asks() {
    let env = Env::new();
    repo(&env);
    let commands = ["git status", "git commit -m x"];
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    let run = env.run(json!({}), &[], &calls);
    executed(&run, &commands[..1]);
    refused(&run, &commands[1..]);
}

/// FR-304-13：Bash 子程序的 `GIT_OPTIONAL_LOCKS` 為 0（前景）。
#[test]
fn git_optional_locks_is_zero_in_the_foreground() {
    let env = Env::new();
    let run = env.run(json!({}), &[], &[bash("printf 'LOCKS=%s\\n' \"$GIT_OPTIONAL_LOCKS\"")]);
    assert!(run.results[0].0.contains("LOCKS=0"), "{}", run.results[0].0);
}
