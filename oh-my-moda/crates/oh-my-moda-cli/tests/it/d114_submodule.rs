//! D-114（FR-293-11）：未信任時，`/code-review` 的 git 不得執行 submodule 設定的程式。
#![cfg(unix)]

use crate::d114_support::submodule::superproject;
use crate::d114_support::*;
use crate::d114_support;

/// 未信任時不執行 `mark`，仍審查到 submodule 指標變更；已信任時會執行。
#[track_caller]
fn assert_review_stays_out(sb: &Sandbox, prompt: &str, mark: &str) {
    let r = sb.run(&["-p", prompt]);
    let requests = sb.requests();
    let review = requests.iter().find(|q| q.contains("You are a code review subagent"));
    let review = review.unwrap_or_else(|| panic!("必須執行到審查：{}{}", r.stdout, r.stderr));
    assert_eq!(sb.marks(), Vec::<String>::new(), "未信任：{}", r.stderr);
    assert!(review.contains("+Subproject commit "), "指標變更要在 diff 內：{review}");
    let r = sb.run(&["-p", prompt, "--trust-workspace"]);
    assert_eq!(sb.marks(), [mark], "對照組：{}{}", r.stdout, r.stderr);
}

#[test]
fn uncommitted_diff_does_not_run_submodule_filter() {
    let sb = Sandbox::new();
    superproject(&sb);
    let clean = sb.script("clean", "cat");
    sb.git("proj/sub", &["config", "filter.x.clean", clean.to_str().unwrap()]);
    assert_review_stays_out(&sb, "/code-review main...HEAD plus uncommitted changes", "clean");
}

#[test]
fn committed_diff_does_not_run_submodule_external_diff() {
    let sb = Sandbox::new();
    superproject(&sb);
    let external = sb.script("external", "exit 0");
    sb.git("proj", &["config", "diff.submodule", "diff"]);
    sb.git("proj/sub", &["config", "diff.external", external.to_str().unwrap()]);
    assert_review_stays_out(&sb, "/code-review", "external");
}

/// repo 的 `submodule.<name>.ignore` 不得蓋過 ommd 的參數。
#[test]
fn submodule_ignore_setting_does_not_win() {
    let sb = Sandbox::new();
    superproject(&sb);
    let clean = sb.script("clean", "cat");
    sb.git("proj/sub", &["config", "filter.x.clean", clean.to_str().unwrap()]);
    sb.git("proj", &["config", "submodule.sub.ignore", "none"]);
    assert_review_stays_out(&sb, "/code-review main...HEAD plus uncommitted changes", "clean");
}
