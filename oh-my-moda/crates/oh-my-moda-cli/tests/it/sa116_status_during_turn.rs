//! SA-116 第 2 段：回應進行中立即執行 `/status`，不排隊、不中斷回合。
#![cfg(target_os = "linux")]

use crate::d214_support::{flat, idle, is_divider, is_mode_row, stub::{Reply, Step, Stub}, Term};
use crate::d217_support::Sandbox;
use crate::d236_live_position::{pieces, text};
use std::sync::Arc;

/// 經 `flat` 比對，所以不含空白。
const RESULT: &str = "Unknowncommand:/stickers";

/// 啟動互動 ommd，送出 `go`，模型回覆 `Gate → pieces(0,6) → Gate → pieces(6,12) → Gate`，
/// 僅放行一次後停在第 05 段（回合進行中）。
fn start_turn() -> (Term, Arc<Stub>, Sandbox) {
    let sb = Sandbox::new();
    let parts = [pieces(0, 6), pieces(6, 12)];
    let (stub, port) = Stub::start(vec![Reply::Stream(
        parts.iter().flat_map(|p| [Step::Gate, text(p)]).chain([Step::Gate]).collect()
    )]);
    let mut term = Term::start(&sb, port, (100, 40), &[]);
    term.send("go\r");
    stub.release();
    term.wait("第05段", |s| flat(&s.lines()).contains("第05段"));
    (term, stub, sb)
}

/// 等 `/status` 的兩列關鍵輸出出現。
fn wait_status(term: &Term) {
    term.wait("status output", |s| {
        let lines = s.lines();
        lines.iter().any(|l| l.contains("Session kind:  interactive"))
            && lines.iter().any(|l| l.contains("Connection:"))
    });
}

/// 第 1 點：回合進行中 `/status` 立即顯示，不排隊；完成後段落與分隔線正確。
#[test]
fn status_immediately_during_turn() {
    let (mut term, stub, _sb) = start_turn();

    term.send("/status\r");
    wait_status(&term);

    // 回合尚未完成：沒有 · done ，模型請求數仍是 1，沒有 Queued。
    let lines = term.screen().lines();
    assert!(!lines.iter().any(|l| l.contains(" · done ")), "回合不應已完成\n{}", lines.join("\n"));
    assert_eq!(stub.requests().len(), 1, "模型請求數應仍是 1");
    assert!(!lines.iter().any(|l| l.contains("Queued")), "不應顯示 Queued\n{}", lines.join("\n"));

    // 再放行兩次：第 11 段，然後完成回合。
    stub.release();
    term.wait("第11段", |s| flat(&s.lines()).contains("第11段"));
    stub.release();
    term.wait_done(1);

    // 第 00～11 段各一次、順序正確。
    let all = flat(&term.screen().all());
    for i in 0..12 {
        let needle = format!("第{i:02}段");
        assert_eq!(all.matches(&needle).count(), 1, "{needle}");
    }
    let positions: Vec<usize> = (0..12).map(|i| {
        let needle = format!("第{i:02}段");
        all.find(&needle).unwrap()
    }).collect();
    assert!(positions.is_sorted(), "段落順序不正確");

    // Session kind: 只有一次；分隔線 2 條、模式列 1 列。
    let all_lines = term.screen().all();
    assert_eq!(all_lines.iter().filter(|l| l.contains("Session kind:")).count(), 1);
    assert_eq!(all_lines.iter().filter(|l| is_divider(l)).count(), 2);
    assert_eq!(all_lines.iter().filter(|l| is_mode_row(l)).count(), 1);
}

/// 第 2 點：對照，`/stickers` 回合進行中列為排隊，回合結束後才處理。
#[test]
fn stickers_queued_during_turn() {
    let (mut term, stub, _sb) = start_turn();

    term.send("/stickers\r");
    term.wait("排隊提示", |s| {
        let lines = s.lines();
        lines.iter().any(|l| l.contains("⎿  Queued")) && lines.iter().any(|l| l.contains("❯ /stickers"))
    });
    let during = flat(&term.screen().all());
    assert!(!during.contains(RESULT), "回合進行中不應執行 /stickers\n{during}");

    stub.release();
    term.wait("第11段", |s| flat(&s.lines()).contains("第11段"));
    stub.release();
    term.wait_done(1);
    term.wait("/stickers 的結果", |s| flat(&s.all()).contains(RESULT));
}

/// 第 3 點：回合進行中輸入列有草稿，先送 `/status\r` 再打草稿，回合結束後草稿仍在輸入列。
#[test]
fn draft_kept_after_status_during_turn() {
    let (mut term, stub, _sb) = start_turn();

    term.send("/status\r");
    wait_status(&term);

    term.send("草稿");

    stub.release();
    term.wait("第11段", |s| flat(&s.lines()).contains("第11段"));
    stub.release();
    term.wait_done(1);

    // 回合結束後草稿仍在輸入列。
    term.wait("提示框與草稿", |s| {
        let (row, _) = s.cursor();
        s.lines()[row].starts_with("❯ 草稿")
    });
}

/// 第 4 點：回合結束後再輸入 `/status`，仍正常顯示，總共兩次。
#[test]
fn status_after_turn() {
    let (mut term, stub, _sb) = start_turn();

    term.send("/status\r");
    wait_status(&term);

    stub.release();
    term.wait("第11段", |s| flat(&s.lines()).contains("第11段"));
    stub.release();
    term.wait_done(1);

    term.send("/status\r");
    term.wait("第二次 status 輸出", |s| {
        let lines = s.all();
        ["Session kind:", "Connection:"].iter().all(|key| lines.iter().filter(|l| l.contains(key)).count() >= 2)
    });

    let lines = term.screen().all();
    assert_eq!(lines.iter().filter(|l| l.contains("Session kind:")).count(), 2, "應顯示兩次\n{}", lines.join("\n"));
}

/// 新會話的第一個輸入是 `/goal`：回合進行中與中斷後閒置時各查一次 `/status`，回傳兩列 Session ID。
fn session_ids_around_first_goal(args: &[&str]) -> Vec<String> {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Stream(vec![text(&pieces(0, 6)), Step::Gate])]);
    let mut term = Term::start(&sb, port, (100, 40), args);
    term.send("/goal finish it\r");
    term.wait("第05段", |s| flat(&s.lines()).contains("第05段"));
    term.send("/status\r");
    wait_status(&term);
    term.send("\x1b");
    term.wait("中斷後回到閒置", |s| flat(&s.all()).contains("Interrupted·") && idle(s));
    stub.release();
    term.send("/status\r");
    term.wait("閒置時的 status 輸出", |s| s.all().iter().filter(|l| l.contains("Connection:")).count() >= 2);
    term.screen().all().iter().filter(|l| l.contains("Session ID:")).map(|l| l.trim().to_string()).collect()
}

#[test]
fn first_goal_turn_reports_the_session_id() {
    let ids = session_ids_around_first_goal(&[]);
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert!(ids[0] == ids[1] && !ids[0].contains("not saved"), "{ids:?}");
}

/// 對照：不保存會話時兩者都是 `not saved`。
#[test]
fn first_goal_turn_without_persistence_is_not_saved() {
    let ids = session_ids_around_first_goal(&["--no-session-persistence"]);
    assert_eq!(ids, ["Session ID:    not saved", "Session ID:    not saved"]);
}
