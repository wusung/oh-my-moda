//! D-220（REQ-153 AC-153-20～27）：Bash 權限規則第二階段的端對端測試。
//!
//! 命令只用 `echo`、`touch`、`tee`、`find` 等；標記檔都在測試的暫存目錄。`PWN` 會換成每個呼叫各自的檔名，檔案存在就代表執行了。
//! 刪除的案例在 `d220_find_removal.rs`。
#![cfg(target_os = "linux")]

use crate::d148_support::{Env, Run};
use serde_json::{json, Value};
use crate::d182_support;
use crate::d148_support;

fn mark(i: usize) -> String {
    format!("pwn{i}")
}

/// 一次執行全部命令。
fn run(env: &Env, permissions: Value, extra: &[&str], commands: &[&str]) -> Run {
    std::fs::create_dir_all(env.path("<P>/.git/hooks")).unwrap();
    env.put("<P>/f.txt", "f\n");
    let calls: Vec<(&str, Value)> =
        commands.iter().enumerate().map(|(i, c)| ("bash", json!({"command": env.fill(c).replace("PWN", &mark(i))}))).collect();
    env.run(permissions, extra, &calls)
}

fn refused(run: &Run, i: usize) -> bool {
    let (text, is_error) = &run.results[i];
    *is_error && ["permission denied", "Permission denied", "needs approval"].iter().any(|m| text.contains(m))
}

fn all_refused(env: &Env, run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(refused(run, i), "應擋下 {command:?}：{:?}", run.results[i]);
        assert!(!env.path(&format!("<P>/{}", mark(i))).exists(), "不應執行 {command:?}");
    }
}

fn all_ran(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(!run.results[i].1, "應執行 {command:?}：{:?}", run.results[i]);
    }
}

fn deny_touch() -> Value {
    json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]})
}

/// AC-153-20、25、26、27。
const INDIRECT: [&str; 26] = [
    "bash -c 'touch PWN'",
    "sh -c \"true; touch PWN\"",
    "timeout 5 bash -lc 'touch PWN'",
    "eval 'touch PWN'",
    "find . -name f.txt -exec touch PWN ';'",
    "trap 'touch PWN' EXIT",
    "source <(echo 'touch PWN')",
    ". <(printf 'touch PWN')",
    "source <<< 'touch PWN'",
    "bash <<< 'touch PWN'",
    "hash -p /bin/echo touch; touch PWN",
    "$x touch PWN",
    "\"$@\" touch PWN",
    "$(true) touch PWN",
    "`true` touch PWN",
    "timeout 5 $x touch PWN",
    "{,} touch PWN",
    "x=env; $x touch PWN",
    "x=touch; $x PWN",
    "x=touch; \"$x\" PWN",
    "x='touch PWN'; $x",
    "x=tou; ${x}ch PWN",
    "x=touch; $y$x PWN",
    "bash -c '$1 PWN' _ touch",
    "{touch,PWN}",
    "touch$x PWN",
];

#[test]
fn ac20_deny_matches_commands_run_indirectly() {
    let env = Env::new();
    all_refused(&env, &run(&env, deny_touch(), &[], &INDIRECT), &INDIRECT);
    let runs = ["bash -c 'echo touch PWN'", "x=echo; $x hi", "find . -name f.txt -exec grep -c touch {} ';' || true", "bash -c 'true'"];
    let done = run(&env, deny_touch(), &[], &runs);
    all_ran(&done, &runs);
    // 沒有帶範圍的 deny、ask 時照常執行
    let done = run(&env, json!({"defaultMode": "bypassPermissions"}), &[], &["bash -c 'touch PWN'"]);
    assert!(!done.results[0].1 && env.path("<P>/pwn0").exists());
}

#[test]
fn ac21_allow_does_not_cover_what_a_program_runs_or_writes() {
    let env = Env::new();
    let allow = json!({"allow": ["Bash(flock *)", "Bash(find *)", "Bash(tee *)", "Bash(echo x *)", "Bash(cat *)"]});
    let blocked = [
        "flock l touch PWN",
        "find . -name zz -delete",
        "find . -name f.txt -exec touch PWN ';'",
        "echo x a | tee <O>/new.txt",
        "echo x a | tee .git/hooks/x",
        "echo x a < <O>/secret.txt",
    ];
    all_refused(&env, &run(&env, allow.clone(), &[], &blocked), &blocked);
    assert!(!env.path("<O>/new.txt").exists() && !env.path("<P>/.git/hooks/x").exists());
    let runs = ["find . -name zz", "echo x a | tee o.txt", "echo x a < f.txt"];
    all_ran(&run(&env, allow, &[], &runs), &runs);
    assert_eq!(env.get("<P>/o.txt").as_deref(), Some("x a\n"));
}

#[test]
fn ac22_accept_edits_judges_each_segment() {
    let env = Env::new();
    let edits = json!({"defaultMode": "acceptEdits"});
    let runs = ["touch a1 && touch a2", "mkdir d1 && touch d1/f"];
    all_ran(&run(&env, edits.clone(), &[], &runs), &runs);
    assert!(env.path("<P>/a2").exists() && env.path("<P>/d1/f").exists());
    let blocked = ["touch PWN && python3 -c pass", "touch PWN && touch <O>/b1", "cd sub && touch PWN", "touch PWN && touch .git/hooks/x"];
    all_refused(&env, &run(&env, edits, &[], &blocked), &blocked);
    assert!(!env.path("<O>/b1").exists() && !env.path("<P>/.git/hooks/x").exists() && !env.path("<P>/sub/pwn2").exists());
}

#[test]
fn ac23_command_line_rules_behave_the_same() {
    let env = Env::new();
    let bypass = json!({"defaultMode": "bypassPermissions"});
    let commands = &INDIRECT[..6];
    all_refused(&env, &run(&env, bypass, &["--disallowedTools", "Bash(touch *)"], commands), commands);
    let blocked = ["find . -name zz -delete", "find . -name f.txt -exec touch PWN ';'"];
    let args = ["--allowedTools", "Bash(find *)"];
    all_refused(&env, &run(&env, json!({}), &args, &blocked), &blocked);
    all_ran(&run(&env, json!({}), &args, &["find . -name zz"]), &["find . -name zz"]);
}

/// auto 模式：deny 先判定，不送分類器。
#[test]
fn auto_mode_checks_indirect_commands_before_the_classifier() {
    use crate::d182_support::{call, Env};
    let env = Env::new();
    let settings = json!({"permissions": {"deny": ["Bash(touch *)"]}});
    let run = env.print(&["--permission-mode", "auto"], settings, vec![vec![call("bash", json!({"command": "x=touch; $x pwn"}))]]);
    let (text, is_error) = run.result(0);
    assert!(is_error && text.contains("Bash(touch *)"), "{text}");
    assert!(env.get("pwn").is_none());
    assert!(!json!(run.requests).to_string().contains("You are a permission classifier"));
}
