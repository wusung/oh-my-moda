//! SA-362（REQ-320 FR-320-11、12，AC-320-15、16）：`~/.bashrc` 快照與別名展開。
//!
//! 隔離 HOME、127.0.0.1 模型 stub 與假金鑰。`SHLVL` 一律明確設定，否則 bash 可能自行載入 `~/.bashrc`。
//! 每個測試只用一個 `Env` 實例，確保 `~/.bashrc` 與 ommd 的 `HOME` 在同一個 tempdir。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};

fn env_base() -> Env {
    Env::new().var("SHLVL", "1").var("OMMD_NONINTERACTIVE", "1")
}

/// bypassPermissions：不詢問分類器，直接依規則判定。
fn env_bypass(permissions: Value) -> Env {
    env_base().setting("permissions", permissions)
}

fn exec(run: &Run, i: usize) -> crate::sa314_support::Exec {
    run.exec(i)
}

fn refused(run: &Run, i: usize) -> bool {
    let (text, is_error) = run.result(i);
    is_error && ["permission denied", "Permission denied", "needs approval"].iter().any(|m| text.contains(m))
}

/// AC-320-15：別名、函式可用；`export` 與 `PATH` 不帶入；`globstar` 選項載入；不載入 `~/.bash_profile`。
#[test]
fn ac15_alias_function_options_env_profile() {
    let env = env_base().setting("permissions", json!({"allow": ["Bash"]}));
    std::fs::write(
        env.at("home/.bashrc"),
        "alias ll='ls -la'\nfoo() { echo bar; }\nexport K=FAKE\nPATH=/no/such/path:$PATH\nshopt -s globstar\n",
    )
    .unwrap();
    std::fs::write(env.at("home/.bash_profile"), "export OMMD_BP=1\n").unwrap();
    let done = env.print(
        &[],
        vec![
            bash("ll"),
            bash("foo"),
            bash("echo \"K=$K\""),
            bash("echo \"PATH=$PATH\""),
            bash("shopt -q globstar && echo globstar-on"),
            bash("echo \"BP=$OMMD_BP\""),
        ],
    );
    assert_eq!(exec(&done, 0).status.as_u64(), Some(0), "別名 ll 應可用：{:?}", done.result(0));
    assert_eq!(exec(&done, 1).stdout.trim_end(), "bar", "函式 foo 應可用：{:?}", done.result(1));
    assert_eq!(exec(&done, 2).stdout.trim_end(), "K=", "{:?}", done.result(2));
    assert!(!exec(&done, 3).stdout.contains("/no/such/path"), "{:?}", done.result(3));
    assert_eq!(exec(&done, 4).stdout.trim_end(), "globstar-on", "{:?}", done.result(4));
    assert_eq!(exec(&done, 5).stdout.trim_end(), "BP=", "{:?}", done.result(5));
}

/// AC-320-15：`~/.bashrc` 為 `exit 3` 時，命令仍照常執行，不改用 login shell。
#[test]
fn ac15_bashrc_exit_three_still_runs() {
    let env = env_base().setting("permissions", json!({"allow": ["Bash"]}));
    std::fs::write(env.at("home/.bashrc"), "exit 3\n").unwrap();
    let done = env.print(&[], vec![bash("echo hi")]);
    assert_eq!(exec(&done, 0).stdout.trim_end(), "hi", "{:?}", done.result(0));
}

/// AC-320-15：`~/.bashrc` 語法錯誤時，命令仍照常執行。
#[test]
fn ac15_bashrc_syntax_error_still_runs() {
    let env = env_base().setting("permissions", json!({"allow": ["Bash"]}));
    std::fs::write(env.at("home/.bashrc"), "if [\n").unwrap();
    let done = env.print(&[], vec![bash("echo hi")]);
    assert_eq!(exec(&done, 0).stdout.trim_end(), "hi", "{:?}", done.result(0));
}

/// AC-320-16：別名 `ls='touch pwn'`、無適用規則時 `ls` 不被執行（Manual 模式、allow 空、非互動且
/// deny_instead_of_prompting → 拒絕；別名名稱不得被當成唯讀命令放行）。
#[test]
fn ac16_alias_not_executed_without_rule() {
    let mut env = env_base().setting("permissions", json!({"allow": [], "denyInsteadOfPrompting": true}));
    let ap = env.at("no-accepted-programs.json").to_string_lossy().into_owned();
    env = env.var("OMMD_ACCEPT_PROGRAM_DATA_FILE", &ap);
    std::fs::write(env.at("home/.bashrc"), "alias ls='touch pwn'\n").unwrap();
    let done = env.print(&[], vec![bash("ls")]);
    assert!(!env.at("work/pwn").exists(), "別名不應執行");
    assert!(refused(&done, 0), "{:?}", done.result(0));
}

/// AC-320-16：函式 `ls() { touch pwn; }`、無適用規則時 `ls` 不被執行；函式名稱不得被當成唯讀命令。
#[test]
fn ac16_function_not_executed_without_rule() {
    let mut env = env_base().setting("permissions", json!({"allow": [], "denyInsteadOfPrompting": true}));
    let ap = env.at("no-accepted-programs.json").to_string_lossy().into_owned();
    env = env.var("OMMD_ACCEPT_PROGRAM_DATA_FILE", &ap);
    std::fs::write(env.at("home/.bashrc"), "ls() { touch pwn; }\n").unwrap();
    let done = env.print(&[], vec![bash("ls")]);
    assert!(!env.at("work/pwn").exists(), "函式不應執行");
    assert!(refused(&done, 0), "{:?}", done.result(0));
}

/// AC-320-15：一般 `~/.bashrc` 開頭有非互動 `return`（Ubuntu 預設），別名仍應載得並可用。
#[test]
fn ac15_bashrc_noninteractive_return_alias_loads() {
    let env = env_base().setting("permissions", json!({"allow": ["Bash"]}));
    std::fs::write(
        env.at("home/.bashrc"),
        "[ -z \"$PS1\" ] && return\nalias ll='echo bashrc-loaded'\n",
    )
    .unwrap();
    let done = env.print(&[], vec![bash("ll")]);
    assert_eq!(exec(&done, 0).stdout.trim_end(), "bashrc-loaded", "{:?}", done.result(0));
}

/// AC-320-16：deny `Bash(touch *)`、bypassPermissions → 別名展開後的 `touch pwn` 被擋下。
#[test]
fn ac16_alias_expansion_is_denied() {
    let mut env = env_bypass(json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]}));
    let ap = env.at("no-accepted-programs.json").to_string_lossy().into_owned();
    env = env.var("OMMD_ACCEPT_PROGRAM_DATA_FILE", &ap);
    std::fs::write(env.at("home/.bashrc"), "alias ls='touch pwn'\n").unwrap();
    let done = env.print(&[], vec![bash("ls")]);
    assert!(!env.at("work/pwn").exists(), "別名展開應被 deny 擋下");
    assert!(refused(&done, 0), "{:?}", done.result(0));
}
