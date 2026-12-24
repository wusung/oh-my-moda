//! D-249（REQ-189 FR-189-26、AC-189-32）：`-p` 的 plan、dontAsk、auto 模式不得未經核准就捨棄變更。
//!
//! 互動模式在 `d249_exit_approval.rs`；`run_streaming` 在 agent 的 `d249_discard_needs_approval.rs`。
#![cfg(unix)]

mod d114_support;
mod d235_support;

use d235_support::*;

const X: &str = "d2490000-0000-4000-8000-000000000003";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const B1: &str = "worktree-n1";
const FORMATS: [&str; 2] = ["text", "stream-json"];

/// n1 有一個未追蹤的檔案，或一個 commit。
fn changed(commit: bool) -> Repos {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    if commit {
        r.git(N1, &["commit", "-q", "--allow-empty", "-m", "work"]);
    } else {
        r.write(&format!("{N1}/new.txt"), "x");
    }
    r
}

/// 在 n1 恢復會話，捨棄變更後執行 `pwd`。
#[track_caller]
fn discard_in(r: &Repos, mode: &str, format: &str, verdict: &'static str) -> Out {
    let args = ["--resume", X, "--allowedTools", "Bash(pwd)", "--output-format", format, "--verbose"];
    let out = r.session_judged(verdict, mode, N1, &args, vec![discard(), pwd()]);
    assert_eq!(out.results.len(), 2, "{mode} {format}：{}", out.stderr);
    out
}

#[track_caller]
fn assert_kept(r: &Repos, commit: bool, case: &str) {
    if commit {
        assert_eq!(r.subject(B1), "work", "{case}");
    } else {
        assert_eq!(std::fs::read_to_string(r.path(&format!("{N1}/new.txt"))).unwrap(), "x", "{case}");
    }
    assert!(r.has_branch(B1) && r.worktrees("proj").contains(&N1.to_string()), "{case}");
}

#[test]
fn plan_and_dont_ask_never_discard() {
    for commit in [false, true] {
        for mode in ["plan", "dontAsk"] {
            for format in FORMATS {
                let case = format!("{mode} {format} commit={commit}");
                let r = changed(commit);
                let out = discard_in(&r, mode, format, "done");
                out.err(0);
                out.at(1, &r, N1);
                assert_kept(&r, commit, &case);
            }
        }
    }
}

/// 分類器拒絕，或沒有可用的審查結果：保留。
#[test]
fn auto_keeps_changes_unless_the_review_allows() {
    for commit in [false, true] {
        for format in FORMATS {
            for (verdict, reason) in [("deny", "classifier denied"), ("done", "classifier unavailable")] {
                let r = changed(commit);
                let out = discard_in(&r, "auto", format, verdict);
                assert!(out.err(0).contains(reason), "{verdict}：{:?}", out.results);
                assert_kept(&r, commit, &format!("auto {format} {verdict}"));
            }
        }
    }
}

/// 對照：同樣的呼叫在審查允許或 bypassPermissions 時會移除，證明上面的保留來自權限判定。
#[test]
fn the_same_call_discards_when_approved() {
    for (mode, verdict) in [("auto", "allow"), ("bypassPermissions", "done")] {
        for format in FORMATS {
            let r = changed(true);
            let out = discard_in(&r, mode, format, verdict);
            out.ok(0);
            out.at(1, &r, "proj");
            assert!(!r.exists(N1) && !r.has_branch(B1), "{mode} {format}");
        }
    }
}
