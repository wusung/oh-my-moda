//! SA-333（REQ-304）：權限模式與環境變數的端對端接線。
//!
//! - AC-304-10：`acceptEdits` 下寫入、編輯、`.git/config` 的 shell 重新導向與 `touch` 都不自動核准。
//! - AC-304-12（B）：`auto` 模式執行 `git status`，分類器沒有收到請求，命令有執行。
//! - FR-304-13：Bash 子程序的 `GIT_OPTIONAL_LOCKS`：未設定時為 `0`；行程環境已有值時不覆寫（前景與背景）。
#![cfg(unix)]

use crate::sa314_support::*;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// 工作目錄 `work` 是 repo，並有 `.git/config`（內容 `[core]`）。git 在測試行程內執行，不讀使用者設定。
fn repo_env(permissions: Value) -> Env {
    let env = Env::new().setting("permissions", permissions);
    let work = env.at("work");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&work)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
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
    git(&["commit", "-q", "--allow-empty", "-m", "one"]);
    env
}

fn read_call(path: &Path) -> Call {
    call("read", json!({"path": path.display().to_string()}))
}

fn write_call(path: &Path) -> Call {
    call("write", json!({"path": path.display().to_string(), "content": "x"}))
}

fn edit_call(path: &Path) -> Call {
    call("edit", json!({"path": path.display().to_string(), "old_string": "[core]", "new_string": "[edited]"}))
}

fn bash_call(command: &str) -> Call {
    call("bash", json!({"command": command}))
}

/// AC-304-10：`acceptEdits` 下，寫入與編輯 `.git/config`、以 shell 重新導向與 `touch` 寫 `.git/config` 都不自動核准。
#[test]
fn ac_304_10_accept_edits_does_not_approve_git_internals() {
    // 對照：同一個設定下，工作目錄內的同樣動作都成功。結果：0 read、1 edit、2 write、3 echo、4 touch
    let actions = |path: &Path| {
        let target = path.display().to_string();
        vec![
            read_call(path),
            edit_call(path),
            write_call(path),
            bash_call(&format!("echo x > '{target}'")),
            bash_call(&format!("touch '{target}'")),
        ]
    };
    let control = repo_env(json!({"defaultMode": "acceptEdits"}));
    std::fs::write(control.at("work/a.txt"), "[core]\n").unwrap();
    let run = control.print(&[], actions(&control.at("work/a.txt")));
    for i in 0..5 {
        let (text, is_error) = run.result(i);
        // 訊息單行並以 assertion 開頭：quick_test 只保留含 assertion 的行
        assert!(!is_error, "assertion failed: 對照：工作目錄內的第 {i} 個動作應成功：{}", text.replace('\n', " "));
    }
    // 實驗：`.git/config` 的同樣動作必須是權限拒絕，不能是其他錯誤
    let env = repo_env(json!({"defaultMode": "acceptEdits"}));
    let config = env.at("work/.git/config");
    std::fs::write(&config, "[core]\n").unwrap();
    let run = env.print(&[], actions(&config));
    for i in 1..5 {
        let (text, is_error) = run.result(i);
        // 拒絕的文字：沒有核准工具時是 `… The action was NOT performed; …`；有 deny 時是 `permission denied`
        let denied = text.contains("permission denied") || text.contains("NOT performed");
        assert!(is_error && denied, "assertion failed: acceptEdits 不應自動核准 .git 內的第 {i} 個動作：{}", text.replace('\n', " "));
    }
    assert_eq!(std::fs::read_to_string(&config).unwrap(), "[core]\n", ".git/config 被改動");
}

/// AC-304-12（B）：`auto` 模式執行唯讀的 `git status`，分類器不會收到請求（只有主要對話的兩次請求）。
#[test]
fn ac_304_12_auto_mode_git_status_skips_the_classifier() {
    let env = repo_env(json!({"defaultMode": "auto"}));
    let run = env.print(&[], vec![bash_call("git status")]);
    let (text, is_error) = run.result(0);
    assert!(!is_error && text.contains("\"status\""), "git status 應執行：{text}");
    assert_eq!(run.requests.len(), 2, "分類器不應收到請求；請求數：{}", run.requests.len());
    // 對照：同一個設定下的寫入命令要經過分類器，請求數必須多於 2；否則上面的 2 只是分類器連到別處
    let control = repo_env(json!({"defaultMode": "auto"}));
    let run = control.print(&[], vec![bash_call("git commit --allow-empty -m x")]);
    assert!(run.requests.len() > 2, "assertion failed: 對照：git commit 應經過分類器；請求數：{}", run.requests.len());
}

/// FR-304-13：未設定時，前景與背景的 Bash 子程序 `GIT_OPTIONAL_LOCKS` 都是 `0`。
#[test]
fn fr_304_13_git_optional_locks_is_zero_when_unset() {
    let env = Env::new();
    let run = env.print(&[], vec![bash_call("printf 'LOCKS=%s\\n' \"$GIT_OPTIONAL_LOCKS\"")]);
    assert!(run.result(0).0.contains("LOCKS=0"), "{}", run.result(0).0);
}

/// FR-304-13：行程環境已有 `GIT_OPTIONAL_LOCKS=1` 時不覆寫，前景的子程序看到 `1`。
#[test]
fn fr_304_13_existing_git_optional_locks_is_not_overridden() {
    let env = Env::new().var("GIT_OPTIONAL_LOCKS", "1");
    let run = env.print(&[], vec![bash_call("printf 'LOCKS=%s\\n' \"$GIT_OPTIONAL_LOCKS\"")]);
    assert!(run.result(0).0.contains("LOCKS=1"), "{}", run.result(0).0);
}

/// FR-304-13：背景命令同樣：未設定時為 `0`，已設定時為 `1`。結果寫到工作目錄的檔案。
#[test]
fn fr_304_13_background_command_follows_the_same_rule() {
    for (value, want) in [(None, "LOCKS=0"), (Some("1"), "LOCKS=1")] {
        let mut env = Env::new();
        if let Some(v) = value {
            env = env.var("GIT_OPTIONAL_LOCKS", v);
        }
        let out = env.at("work/bg.txt");
        let command = format!("printf 'LOCKS=%s\\n' \"$GIT_OPTIONAL_LOCKS\" > '{}'", out.display());
        let background = call("bash", json!({"command": command, "run_in_background": true}));
        env.print(&[], vec![background]);
        // 檔案建立後、寫入前可能被讀到空檔：內容以換行結尾才算完成
        let text = wait_for("背景命令的輸出檔", || std::fs::read_to_string(&out).ok().filter(|t| t.ends_with('\n')));
        assert!(text.contains(want), "{value:?}：{text}");
    }
}
