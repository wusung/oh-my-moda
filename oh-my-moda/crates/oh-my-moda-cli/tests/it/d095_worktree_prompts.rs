//! D-095（REQ-189 FR-189-13、AC-189-32）：互動模式的 worktree 工具只在需要核准時詢問，而且只問一次。
//!
//! `Chat::turn` 遇到詢問會逾時，因此成功就表示沒有詢問。
#![cfg(unix)]

use crate::d235_support::*;
use crate::d251_support::*;
use serde_json::json;
use crate::d235_support;
use crate::d251_support;

const MODES: [&str; 3] = ["default", "plan", "bypassPermissions"];
const USER: &str = "home/.ommd/settings.json";
const N1: &str = "proj/.claude/worktrees/worktree-n1";

fn repos() -> Repos {
    let r = Repos::new();
    r.git("proj", &["worktree", "add", "-q", "-b", "out1", r.path("out1").to_str().unwrap()]);
    r
}

fn start(mode: &str, r: &Repos, args: &[&str]) -> Chat {
    Chat::start_in(mode, r, "proj", &[&["--allowedTools", "Bash(pwd),EnterWorktreeTool"], args].concat())
}

#[track_caller]
fn assert_asked_once(screen: &str, case: &str) {
    assert_eq!((screen.matches(QUESTION).count(), screen.matches("[y/N]").count()), (1, 0), "{case}：{screen}");
}

#[test]
fn l3_exempt_actions_do_not_ask() {
    for mode in MODES {
        let r = repos();
        let mut chat = start(mode, &r, &[]);
        let out = chat.turn(vec![enter("n1"), pwd(), exit(), enter_path(".claude/worktrees/w1"), pwd(), keep(), pwd()]);
        for i in [0, 2, 3, 5] {
            out.ok(i);
        }
        out.at(1, &r, N1);
        out.at(4, &r, "proj/.claude/worktrees/w1");
        out.at(6, &r, "proj");
        assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{mode}");
    }
}

/// 允許規則與 `--permission-prompts auto` 都不能免除；說明會改變什麼。
#[test]
fn l3_an_outside_path_asks_once() {
    for mode in MODES {
        for args in [&[][..], &["--permission-prompts", "auto"]] {
            let case = format!("{mode} {args:?}");
            let r = repos();
            let mut chat = start(mode, &r, args);
            let calls = || vec![enter_path(&r.str("out1")), pwd()];
            let about = ["workingdirectory", "canbewritten", "projectsettings"];
            let check = |answer| {
                let case = case.clone();
                move |screen: &str| {
                    // 折行會切開單字
                    let flat: String = screen.split_whitespace().collect();
                    assert!(about.iter().all(|text| flat.contains(text)), "{case}：{screen}");
                    answer
                }
            };
            let (out, screen) = chat.turn_asked(calls(), check("n"));
            assert!(out.err(0).contains("denied"), "{case}：{:?}", out.results);
            out.at(1, &r, "proj");
            assert_asked_once(&screen, &case);
            assert!(r.state_files().is_empty(), "{case}");

            let (out, screen) = chat.turn_asked(calls(), check("y"));
            out.ok(0);
            out.at(1, &r, "out1");
            assert_asked_once(&screen, &case);
        }
    }
}

/// 核准的是當時的位置：詢問期間 worktree 搬走，原路徑改指向另一個 worktree 時不進入。
#[test]
fn l4_a_path_changed_while_asking_is_not_entered() {
    let r = repos();
    r.git("proj", &["worktree", "add", "-q", "-b", "out2", r.path("out2").to_str().unwrap()]);
    r.link(&r.str("out1"), "link");
    let mut chat = start("default", &r, &[]);
    let (out, _) = chat.turn_asked(vec![enter_path(&r.str("link")), pwd()], |_| {
        std::fs::remove_file(r.path("link")).unwrap();
        r.link(&r.str("out2"), "link");
        "y"
    });
    assert!(out.err(0).contains("changed"), "{:?}", out.results);
    out.at(1, &r, "proj");
    assert!(r.state_files().is_empty());
}

#[test]
fn l3_discarding_changes_asks_once() {
    for mode in ["default", "plan"] {
        let r = repos();
        let mut chat = start(mode, &r, &[]);
        chat.turn(vec![enter("n1")]).ok(0);
        r.write(&format!("{N1}/new.txt"), "x");
        let (out, screen) = chat.turn_asked(vec![discard(), pwd()], |_| "n");
        out.err(0);
        out.at(1, &r, N1);
        assert_asked_once(&screen, mode);
        assert!(screen.contains("1 uncommitted file") && r.exists(&format!("{N1}/new.txt")), "{mode}：{screen}");

        let (out, screen) = chat.turn_asked(vec![discard(), pwd()], |_| "y");
        out.ok(0);
        out.at(1, &r, "proj");
        assert_asked_once(&screen, mode);
        assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{mode}");
    }
}

/// `ask` 規則命中時，免權限的動作也詢問一次。
#[test]
fn l3_ask_rules_prompt_for_exempt_actions() {
    for mode in MODES {
        let r = repos();
        r.write(USER, &json!({"permissions": {"ask": ["EnterWorktree"]}}).to_string());
        let mut chat = start(mode, &r, &[]);
        let (out, screen) = chat.turn_asked(vec![enter("n1"), pwd()], |_| "n");
        out.err(0);
        out.at(1, &r, "proj");
        assert_asked_once(&screen, mode);
        assert!(!r.exists(N1) && !r.has_branch("worktree-n1"), "{mode}");

        let (out, screen) = chat.turn_asked(vec![enter("n1"), pwd()], |_| "y");
        out.ok(0);
        out.at(1, &r, N1);
        assert_asked_once(&screen, mode);
    }
}
