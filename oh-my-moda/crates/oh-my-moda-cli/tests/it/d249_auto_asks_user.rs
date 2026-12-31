//! AC-189-33（REQ-189 FR-189-13 `auto` 欄）：互動模式的 `auto` 由使用者核准，不經分類器。
#![cfg(unix)]

use crate::d235_support::*;
use crate::d251_support::*;
use crate::d235_support;
use crate::d251_support;

const SIDE: &str = "proj/.ommd-worktrees/side";

fn start(r: &Repos) -> Chat {
    Chat::start_in("auto", r, "proj", &["--worktree", "side", "--allowedTools", "Bash(pwd)"])
}

/// 只詢問一次，而且沒有送出分類器請求。
#[track_caller]
fn asked_once(chat: &Chat, screen: &str) {
    assert_eq!((screen.matches(QUESTION).count(), chat.judged()), (1, 0), "{screen}");
}

/// 去掉空白與折行，比對被終端寬度切開的說明。
fn unwrapped(screen: &str) -> String {
    screen.split_whitespace().collect()
}

/// 對照：一般命令會送分類器，證明 `judged` 數得到。
#[test]
fn other_commands_still_reach_the_classifier() {
    let r = Repos::new();
    let mut chat = start(&r);
    let (out, _) = chat.turn_asked(vec![bash("sh -c 'touch made'")], |_| "n");
    out.err(0);
    assert!(chat.judged() > 0);
}

/// 有變更的 `remove` 不論有無 `discard_changes`：拒絕則保留，同意就移除，不需要再呼叫一次。
#[test]
fn approving_a_removal_removes_it() {
    for call in [exit, discard] {
        let r = Repos::new();
        let mut chat = start(&r);
        r.write(&format!("{SIDE}/new.txt"), "x");
        let (out, screen) = chat.turn_asked(vec![call(), pwd()], |_| "n");
        out.err(0);
        out.at(1, &r, SIDE);
        asked_once(&chat, &screen);
        assert!(r.exists(&format!("{SIDE}/new.txt")) && r.has_branch("side"));

        let (out, screen) = chat.turn_asked(vec![call(), pwd()], |_| "y");
        out.ok(0);
        out.at(1, &r, "proj");
        asked_once(&chat, &screen);
        assert!(unwrapped(&screen).contains("1uncommittedfile"), "{screen}");
        assert!(!r.exists(SIDE) && !r.has_branch("side"));
    }
}

/// 詢問期間內容改變：核准不適用，全部保留。
#[test]
fn changes_made_while_asking_are_not_removed() {
    let r = Repos::new();
    let mut chat = start(&r);
    r.write(&format!("{SIDE}/new.txt"), "x");
    let (out, _) = chat.turn_asked(vec![exit(), pwd()], |_| {
        r.write(&format!("{SIDE}/late.txt"), "x");
        "y"
    });
    assert!(out.err(0).contains("changed after this call was approved"), "{:?}", out.results);
    out.at(1, &r, SIDE);
    assert!(r.exists(&format!("{SIDE}/new.txt")) && r.exists(&format!("{SIDE}/late.txt")));
}

/// 以 `path` 進入庫外登記的 worktree。
#[test]
fn entering_an_outside_worktree_asks_the_user() {
    let r = Repos::new();
    r.git("proj", &["worktree", "add", "-q", "-b", "out1", &r.str("out1")]);
    let mut chat = Chat::start_in("auto", &r, "proj", &["--allowedTools", "Bash(pwd)"]);
    for (answer, dir) in [("n", "proj"), ("y", "out1")] {
        let (out, screen) = chat.turn_asked(vec![enter_path(&r.str("out1")), pwd()], move |_| answer);
        assert_eq!(out.results[0].0, answer == "n", "{:?}", out.results);
        out.at(1, &r, dir);
        asked_once(&chat, &screen);
    }
}

/// 不需要核准的動作直接執行；`turn` 遇到詢問會逾時。
#[test]
fn harmless_calls_do_not_ask() {
    let r = Repos::new();
    let mut chat = start(&r);
    let out = chat.turn(vec![exit(), enter("n1"), keep(), enter_path(".claude/worktrees/w1"), keep()]);
    (0..5).for_each(|i| drop(out.ok(i).len()));
    assert_eq!(chat.judged(), 0);
}
