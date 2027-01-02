//! D-346（REQ-309 FR-309-13）：`--permission-prompts none`、`denyInsteadOfPrompting`、`auto` 模式有詢問時，
//! `PermissionRequest` hook 照常執行並可核准；沒有核准照原本方式拒絕。
#![cfg(target_os = "linux")]

use crate::d196_support::{run_marker, tool, Case, Run};
use serde_json::{json, Value};
use std::process::Command;

const EVENT: &str = "PermissionRequest";
const ONLY_USER: &str = "only the user can approve it";

fn output(decision: Value) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": EVENT, "decision": decision}})
}

fn allow() -> Value {
    output(json!({"behavior": "allow"}))
}

/// 三種沒有人回答、但仍有詢問的情況；`ask` 為真時詢問來自 ask 規則。
fn situations() -> Vec<(&'static str, Box<dyn Fn() -> Case>)> {
    let ask = json!({"ask": ["Bash(touch *)"]});
    let instead = json!({"ask": ["Bash(touch *)"], "denyInsteadOfPrompting": true});
    let case = |mode: &str| Case::new(mode).call("bash", json!({"command": "touch m1"})).event(EVENT, "*");
    let none = &["--permission-prompts", "none"];
    let (a, b) = (ask.clone(), ask.clone());
    vec![
        ("none", Box::new(move || case("default").args(none))),
        ("none＋ask 規則", Box::new(move || case("default").args(none).permissions(a.clone()))),
        ("denyInsteadOfPrompting", Box::new(move || case("default").permissions(json!({"denyInsteadOfPrompting": true})))),
        ("denyInsteadOfPrompting＋ask 規則", Box::new(move || case("default").permissions(instead.clone()))),
        ("auto＋ask 規則", Box::new(move || case("auto").permissions(b.clone()))),
        ("auto＋ask 規則＋none", Box::new(move || case("auto").args(none).permissions(ask.clone()))),
    ]
}

fn check(case: Case, label: &str, want: &[&str], runs: usize) -> Run {
    let run = case.expect(label, want);
    assert_eq!(case.runs(0), runs, "{label}：hook 執行次數；{}", run.stderr);
    run
}

#[test]
fn the_hook_approves_and_otherwise_the_call_is_still_refused() {
    for (label, case) in situations() {
        let refused = check(case(), &format!("{label}、沒有 hook"), &[], 0);
        check(case().hook(&allow()), &format!("{label}、核准"), &["m1"], 1);
        let undecided = check(case().hook_with("", 0, json!({})), &format!("{label}、不作決定"), &[], 1);
        // FR-309-13 只要求沒有核准時拒絕。命中 ask 規則的三種情況，有無 hook 走不同的拒絕路徑，文字不同。
        match label {
            // `none` 有 hook 時是固定訊息，拒絕與否已由 `check` 驗證。
            "none＋ask 規則" | "auto＋ask 規則＋none" => {}
            "denyInsteadOfPrompting＋ask 規則" => {
                refused_with(&refused, label, "Bash(touch *)");
                refused_with(&undecided, label, "denyInsteadOfPrompting");
            }
            "auto＋ask 規則" => {
                refused_with(&refused, label, "Bash(touch *)");
                refused_with(&undecided, label, "Bash(touch *)");
            }
            _ => assert_eq!(undecided.result, refused.result, "{label}"),
        }
    }
}

fn refused_with(run: &Run, label: &str, reason: &str) {
    assert!(run.result.contains("\"is_error\":true") && run.result.contains(reason), "{label}：{}", run.result);
}

/// 關鍵路徑刪除不能由 hook 核准。目標是本測試的暫存工作目錄。
#[test]
fn a_critical_removal_stays_refused() {
    for (label, case) in situations() {
        let base = case();
        let command = format!("rm -rf '{}'", base.path("work").display());
        let case = base.call("bash", json!({"command": command})).hook(&allow());
        case.put("work/keep", "");
        let run = case.run();
        assert!(case.exists("keep"), "{label}：{}", run.stderr);
    }
}

/// `auto` 模式一律詢問的內容（進入 `.claude/worktrees/` 外的 worktree）不能由 hook 核准。
#[test]
fn an_always_ask_loss_in_auto_mode_stays_with_the_user() {
    let case = Case::new("auto").permissions(json!({"allow": ["Bash(touch *)"]})).event(EVENT, "*").hook(&allow());
    let outside = case.path("outside");
    for args in [
        vec!["init", "-q"],
        vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "c"],
        vec!["worktree", "add", "-q", "--detach", outside.to_str().unwrap()],
    ] {
        let status = Command::new("git").current_dir(case.path("work")).args(&args).status().unwrap();
        assert!(status.success(), "git {args:?}");
    }
    let enter = tool("EnterWorktreeTool", json!({"path": outside}));
    let case = case.replies(vec![enter, tool("bash", json!({"command": "touch m1"}))]);
    let run = case.run();
    assert!(run.stderr.contains(ONLY_USER), "{}", run.stderr);
    assert!(!outside.join("m1").exists(), "{}", run.stderr);
}

/// `auto` 模式改寫後的參數重新判定：分類器沒有給出結果時不執行。
#[test]
fn a_rewrite_in_auto_mode_is_classified_again() {
    let rewritten = output(json!({"behavior": "allow", "updatedInput": run_marker("m2")}));
    let case = Case::new("auto")
        .permissions(json!({"ask": ["Bash(touch *)"]}))
        .call("bash", json!({"command": "touch m1"}))
        .event(EVENT, "*")
        .hook(&rewritten);
    let run = check(case, "改寫後分類失敗", &[], 1);
    assert!(run.stderr.contains("classifier") || run.result.contains("分類器"), "{}\n{}", run.result, run.stderr);
}
