//! SA-347（REQ-310 批次 4）壓縮期間的畫面、排隊與中斷後還原輸入（FR-310-25、FR-310-26）。
//!
//! 在 PTY 上執行真正的 ommd。模型是本機 stub，摘要請求掛住到測試放行，不靠固定時間。
#![cfg(target_os = "linux")]

use crate::d214_support::{flat, idle, is_divider, screen::Screen, Term};
use crate::d217_support::{Sandbox, CTRL_C, ESC, NOTE};
use crate::sa347_overflow_interactive::Stub;
use std::sync::atomic::Ordering;
use std::sync::Arc;

const SIZE: (u16, u16) = (120, 40);
const LABEL: &str = "Compacting conversation… (";
/// 端點不回報窗口時以 128K 計；這個用量會在下一回合開始時自動壓縮。
const NEARLY_FULL: u64 = 96_000;

/// 啟動並完成第一回合；之後的摘要請求會掛住。
fn start(sb: &Sandbox, first_usage: u64) -> (Arc<Stub>, Term) {
    let (stub, port) = Stub::start(vec![], vec![]);
    stub.first_usage.store(first_usage, Ordering::SeqCst);
    stub.hold_summary.store(true, Ordering::SeqCst);
    let mut term = Term::start(sb, port, SIZE, &[]);
    term.send("first-question\r");
    term.wait_done(1);
    (stub, term)
}

fn release(stub: &Stub) {
    stub.hold_summary.store(false, Ordering::SeqCst);
}

/// 輸入列（兩條分隔線之間）的各列，不含提示符。
fn input(screen: &Screen) -> Vec<String> {
    let lines = screen.lines();
    let Some(top) = lines.iter().position(|l| is_divider(l)) else { return Vec::new() };
    let rows = lines[top + 1..].iter().take_while(|l| !is_divider(l));
    rows.map(|l| l.trim_start_matches('❯').trim().to_string()).collect()
}

fn wait_input(term: &Term, want: &[&str]) {
    term.wait(&format!("輸入列 {want:?}"), |s| idle(s) && input(s) == want);
}

/// 等摘要請求送出，而且進度列已顯示壓縮中。
fn wait_compacting(stub: &Stub, term: &Term, summaries: usize) {
    term.wait("壓縮中的進度列", |s| {
        let lines = s.lines();
        stub.counts().1 == summaries
            && lines.iter().any(|l| l.contains(LABEL))
            && lines.iter().any(|l| l.contains("esc to interrupt"))
    });
}

/// 對話區與捲動紀錄是否出現過 `text`。
fn shows(term: &Term, text: &str) -> bool {
    let want: String = text.split_whitespace().collect();
    flat(&term.screen().all()).contains(&want)
}

fn wait_shown(term: &Term, text: &str) {
    let want: String = text.split_whitespace().collect();
    term.wait(text, |s| idle(s) && flat(&s.all()).contains(&want));
}

/// 會話紀錄；先等第一回合寫完。
fn transcript(sb: &Sandbox, term: &Term) -> String {
    let read = || std::fs::read_to_string(sb.transcript()).unwrap();
    term.wait("第一回合寫入紀錄", |_| read().contains("END"));
    read()
}

#[test]
fn manual_compaction_shows_progress_and_clears_it() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, 1);
    term.send("/compact\r");
    wait_compacting(&stub, &term, 1);
    assert!(!shows(&term, "Compacted"));
    release(&stub);
    wait_shown(&term, "Compacted");
    assert!(!shows(&term, "Compacting conversation"), "進度列要清除，不留在對話區");
    let done = term.screen().all().iter().filter(|l| l.contains(" · done ")).count();
    assert_eq!(done, 1, "手動壓縮不印耗時摘要");
}

#[test]
fn automatic_compaction_shows_the_same_progress_and_leaves_no_message() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, NEARLY_FULL);
    term.send("second-question\r");
    wait_compacting(&stub, &term, 1);
    assert_eq!(stub.counts().0, 1, "壓縮完成前不送主請求");
    release(&stub);
    term.wait_done(2);
    assert_eq!(stub.counts(), (2, 1, 0));
    assert!(!shows(&term, "Compacted") && !shows(&term, "Compacting conversation"));
}

#[test]
fn a_message_typed_while_compacting_is_sent_once_afterwards() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, 1);
    term.send("/compact\r");
    wait_compacting(&stub, &term, 1);
    term.send("queued-question\r");
    // 排隊中的訊息顯示在輸入列的上方。
    term.wait("排隊中的訊息", |s| s.lines().iter().take_while(|l| !is_divider(l)).any(|l| l.contains("queued-question")));
    assert_eq!(stub.counts().0, 1, "壓縮完成前不送出");
    release(&stub);
    term.wait_done(2);
    assert_eq!(stub.counts(), (2, 1, 0));
    let sent = stub.main_request(2);
    assert_eq!(sent.matches("queued-question").count(), 1, "{sent}");
    assert!(sent.contains("SUMMARY-I") && !sent.contains("first-question"), "{sent}");
}

#[test]
fn interrupting_manual_compaction_restores_the_command() {
    for key in [ESC, CTRL_C] {
        let sb = Sandbox::new();
        let (stub, mut term) = start(&sb, 1);
        let before = transcript(&sb, &term);
        term.send("/compact KEEP-NAMES\r");
        wait_compacting(&stub, &term, 1);
        term.send(key);
        wait_input(&term, &["/compact KEEP-NAMES"]);
        assert!(shows(&term, "Compaction interrupted") && !shows(&term, "Compacted"));
        assert_eq!(transcript(&sb, &term), before, "{key:?}：紀錄不變");
        assert_eq!(stub.counts(), (1, 1, 0), "{key:?}：放回後不自動執行");
        // 放回的內容可以直接重送，指示也在。
        release(&stub);
        term.send("\r");
        wait_shown(&term, "Compacted");
        assert!(stub.last_summary().contains("KEEP-NAMES"));
    }
}

#[test]
fn interrupting_compaction_at_turn_start_restores_the_message() {
    for key in [ESC, CTRL_C] {
        let sb = Sandbox::new();
        let (stub, mut term) = start(&sb, NEARLY_FULL);
        let before = transcript(&sb, &term);
        term.send("second-question\r");
        wait_compacting(&stub, &term, 1);
        term.send(key);
        wait_input(&term, &["second-question"]);
        assert_eq!(transcript(&sb, &term), before, "{key:?}：訊息與壓縮標記都不寫入");
        assert_eq!(stub.counts(), (1, 1, 0), "{key:?}：放回後不自動送出");
        // 重送：歷史完整，訊息只有一則。
        release(&stub);
        term.send("\r");
        term.wait_done(2);
        let summary = stub.last_summary();
        assert!(summary.contains("first-question") && !summary.contains("second-question"), "{summary}");
        assert_eq!(stub.main_request(2).matches("second-question").count(), 1);
        assert_eq!(transcript(&sb, &term).matches("second-question").count(), 1);
    }
}

#[test]
fn a_restored_multiline_message_waits_for_enter() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, NEARLY_FULL);
    term.send("\x1b[200~line-one\nline-two\x1b[201~");
    wait_input(&term, &["line-one", "line-two"]);
    term.send("\r");
    wait_compacting(&stub, &term, 1);
    term.send(ESC);
    wait_input(&term, &["line-one", "line-two"]);
    assert_eq!(stub.counts(), (1, 1, 0));
    release(&stub);
    term.send("\r");
    term.wait_done(2);
    assert_eq!(stub.counts().0, 2, "兩行是同一則");
    assert_eq!(stub.main_request(2).matches("line-one\\nline-two").count(), 1);
}

/// 技能展開後才送給模型；放回的是使用者輸入的命令，不是技能內文。
#[test]
fn a_restored_skill_command_is_what_the_user_typed() {
    let sb = Sandbox::new();
    let skills = sb.path("home").join("my-skills");
    let dir = skills.join("note-it");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "---\ndescription: d\n---\nSKILL-BODY").unwrap();
    sb.settings(serde_json::json!({"skills": {"paths": [skills]}}));
    let (stub, mut term) = start(&sb, NEARLY_FULL);
    term.send("/note-it now\r");
    wait_compacting(&stub, &term, 1);
    term.send(ESC);
    wait_input(&term, &["/note-it now"]);
    release(&stub);
    term.send("\r");
    term.wait_done(2);
    assert!(stub.main_request(2).contains("SKILL-BODY"), "重送時照常展開");
}

/// 已輸入其他文字：不覆蓋。手動的命令不放回；自動壓縮的訊息改為寫入紀錄，不遺失。
#[test]
fn text_typed_while_compacting_is_not_replaced() {
    for (usage, sent) in [(1, "/compact"), (NEARLY_FULL, "second-question")] {
        let sb = Sandbox::new();
        let (stub, mut term) = start(&sb, usage);
        term.send(&format!("{sent}\r"));
        wait_compacting(&stub, &term, 1);
        term.send("other-text");
        term.wait("新輸入的文字", |s| input(s) == ["other-text"]);
        term.send(ESC);
        wait_shown(&term, "nterrupted"); // 手動為 Compaction interrupted，自動為 Interrupted ·
        wait_input(&term, &["other-text"]);
        let after = transcript(&sb, &term);
        assert_eq!(after.contains("second-question") && after.contains(NOTE), sent == "second-question", "{after}");
        assert!(!after.contains("compact_"), "沒有壓縮標記");
    }
}

/// 對照：一般回合中斷時，訊息寫入紀錄，不放回輸入列。
#[test]
fn interrupting_a_normal_turn_still_records_the_message() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, 1);
    stub.hold_main.store(true, Ordering::SeqCst);
    term.send("second-question\r");
    term.wait("主請求", |_| stub.counts().0 == 2);
    term.send(ESC);
    wait_shown(&term, "Interrupted ·");
    wait_input(&term, &[""]);
    let after = transcript(&sb, &term);
    assert!(after.contains("second-question") && after.contains(NOTE), "{after}");
}

/// D-188：壓縮期間收到 SIGTERM 時 ommd 結束，無法放回輸入列；訊息要寫入紀錄。
#[test]
fn sigterm_while_compacting_at_turn_start_records_the_message() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, NEARLY_FULL);
    transcript(&sb, &term);
    term.send("second-question\r");
    wait_compacting(&stub, &term, 1);
    // SAFETY: 只對本測試啟動、尚未回收的行程送訊號。
    assert_eq!(unsafe { libc::kill(term.pid() as libc::pid_t, libc::SIGTERM) }, 0);
    term.wait("訊息寫入紀錄", |_| std::fs::read_to_string(sb.transcript()).unwrap().contains("second-question"));
    assert_eq!(stub.counts(), (1, 1, 0));
}
