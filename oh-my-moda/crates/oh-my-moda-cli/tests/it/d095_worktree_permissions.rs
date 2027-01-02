//! D-095（REQ-189 FR-189-13、AC-189-32）：worktree 工具在 `-p` 依動作決定是否需要核准。
//!
//! 互動模式在 `d095_worktree_prompts.rs`；`run_streaming` 在 agent 的 `d095_streaming_worktree.rs`。
#![cfg(unix)]

use crate::d235_support::*;
use serde_json::json;
use crate::d235_support;

const MODES: [&str; 5] = ["default", "acceptEdits", "plan", "dontAsk", "bypassPermissions"];
const FORMATS: [&str; 2] = ["text", "stream-json"];
const USER: &str = "home/.ommd/settings.json";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const N2: &str = "proj/.claude/worktrees/worktree-n2";
/// 測試本身需要的 Bash 命令。
const BASH: &str = "Bash(pwd),Bash(touch *),Bash(git *)";
const REFUSED: &str = "Entering worktree outside .claude/worktrees/ not allowed";
const COMMIT: &str = "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m work";

/// 庫外另有登記的 worktree `out1`。
fn repos() -> Repos {
    let r = Repos::new();
    r.git("proj", &["worktree", "add", "-q", "-b", "out1", r.path("out1").to_str().unwrap()]);
    r
}

#[track_caller]
fn run(r: &Repos, mode: &str, format: &str, allowed: &str, calls: Vec<Call>) -> Out {
    let allowed = format!("{BASH}{allowed}");
    let args = ["--allowedTools", &allowed, "--output-format", format, "--verbose"];
    let expected = calls.len();
    let out = r.session_in(mode, "proj", &args, calls);
    assert_eq!((out.code, out.results.len()), (Some(0), expected), "{mode} {format}：{}", out.diagnosis());
    out
}

fn enter_out(r: &Repos) -> Call {
    enter_path(&r.str("out1"))
}

/// 表中「直接執行」的動作、進入外部 `path`，以及沒有 `discard_changes` 的 `remove`。
#[test]
fn l3_actions_in_every_mode() {
    for mode in MODES {
        for format in FORMATS {
            let r = repos();
            let calls = vec![
                enter("n1"),
                pwd(),
                exit(),
                pwd(),
                enter("n2"),
                bash("touch new.txt"),
                exit(),
                pwd(),
                keep(),
                pwd(),
                enter_path(".claude/worktrees/w1"),
                pwd(),
                keep(),
                enter_out(&r),
                pwd(),
            ];
            let out = run(&r, mode, format, "", calls);
            println!("{mode} {format}");
            for i in [0, 2, 4, 5, 8, 10, 12] {
                out.ok(i);
            }
            for (i, dir) in [(1, N1), (3, "proj"), (7, N2), (9, "proj"), (11, "proj/.claude/worktrees/w1"), (14, "proj")] {
                out.at(i, &r, dir);
            }
            assert!(out.err(6).contains("1 uncommitted file"), "{}", out.err(6));
            let refused = out.err(13);
            assert!(refused.contains(REFUSED) && refused.contains(&r.str("out1")), "{mode}：{refused}");
            assert!(!r.exists(N1) && !r.has_branch("worktree-n1"));
            assert!(r.exists(&format!("{N2}/new.txt")) && r.has_branch("worktree-n2"));
            assert!(r.path("out1/a.txt").exists() && r.has_branch("out1"));
        }
    }
}

/// 有變更的 `remove` 加 `discard_changes: true`：只有 bypassPermissions 或允許規則可以免核准。
#[test]
fn l3_discarding_needs_bypass_or_an_allow_rule() {
    for mode in MODES {
        for (change, count) in [("touch new.txt", "1 uncommitted file"), (COMMIT, "1 commit")] {
            for allow in ["", ",ExitWorktreeTool", ",ExitWorktree"] {
                for format in FORMATS {
                    let case = format!("{mode} {change} {allow} {format}");
                    let r = repos();
                    let out = run(&r, mode, format, allow, vec![enter("n1"), bash(change), exit(), discard(), pwd()]);
                    assert!(out.err(2).contains(count), "{case}：{}", out.err(2));
                    if mode == "bypassPermissions" || !allow.is_empty() {
                        out.ok(3);
                        out.at(4, &r, "proj");
                        assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{case}");
                        continue;
                    }
                    out.err(3);
                    out.at(4, &r, N1);
                    assert!(r.has_branch("worktree-n1"), "{case}");
                    let commit = change == COMMIT;
                    assert_eq!(r.exists(&format!("{N1}/new.txt")), !commit, "{case}");
                    assert_eq!(r.subject("worktree-n1") == "work", commit, "{case}");
                }
            }
        }
    }
}

/// `deny`、`ask` 規則優先於免權限的動作。
#[test]
fn l3_rules_come_first() {
    for mode in ["default", "plan", "bypassPermissions"] {
        for list in ["deny", "ask"] {
            for format in FORMATS {
                let case = format!("{mode} {list} {format}");
                let r = repos();
                r.write(USER, &json!({"permissions": {list: ["EnterWorktreeTool"]}}).to_string());
                let out = run(&r, mode, format, "", vec![enter("n1"), enter_path(".claude/worktrees/w1"), pwd()]);
                out.err(0);
                out.err(1);
                out.at(2, &r, "proj");
                assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{case}");

                r.write(USER, &json!({"permissions": {list: ["ExitWorktreeTool"]}}).to_string());
                let out = run(&r, mode, format, "", vec![enter("n1"), keep(), pwd(), exit(), pwd()]);
                out.err(1);
                out.at(2, &r, N1);
                out.err(3);
                out.at(4, &r, N1);
                assert!(r.exists(N1) && r.has_branch("worktree-n1"), "{case}");
            }
        }
    }
}

/// 進入外部 `path` 的核准不能由任何設定免除。
#[test]
fn l3_nothing_waives_the_approval_of_an_outside_path() {
    let hook = r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}'"#;
    for mode in MODES {
        for case in ["rule", "directories", "hook", "prompts"] {
            let r = repos();
            let settings = match case {
                "rule" => json!({"permissions": {"allow": ["EnterWorktreeTool", "EnterWorktree"]}}),
                "directories" => json!({"permissions": {"additionalDirectories": [r.str("out1")]}}),
                "hook" => json!({"hooks": {"PreToolUse": [{"matcher": "EnterWorktreeTool", "hooks": [{"type": "command", "command": hook}]}]}}),
                _ => json!({}),
            };
            r.write(USER, &settings.to_string());
            let mut args = vec!["--allowedTools", "Bash(pwd),EnterWorktreeTool"];
            if case == "prompts" {
                args.extend(["--permission-prompts", "auto"]);
            }
            if case == "directories" {
                args.extend(["--add-dir", "../out1"]);
            }
            let out = r.session_in(mode, "proj", &args, vec![enter_out(&r), pwd()]);
            assert_eq!(out.results.len(), 2, "{mode} {case}：{}", out.stderr);
            assert!(out.err(0).contains(REFUSED), "{mode} {case}：{}", out.err(0));
            out.at(1, &r, "proj");
            assert!(r.state_files().is_empty(), "{mode} {case}");
        }
    }
}

/// 參數無效時回傳錯誤，不建立也不進入。
#[test]
fn l3_invalid_arguments_do_nothing() {
    for args in [
        json!({}),
        json!({"name": null}),
        json!({"name": 7}),
        json!({"name": "n1", "path": 7}),
        json!({"name": "n1", "other": 1}),
        json!({"name": "n1", "path": "missing"}),
        json!(["n1"]),
    ] {
        for mode in ["default", "bypassPermissions"] {
            let r = repos();
            let out = run(&r, mode, "text", "", vec![("EnterWorktreeTool", args.clone()), pwd()]);
            out.err(0);
            out.at(1, &r, "proj");
            assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{args}");
        }
    }
}
