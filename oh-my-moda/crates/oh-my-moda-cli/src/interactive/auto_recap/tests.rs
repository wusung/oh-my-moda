//! REQ-092 自動 recap：門檻、never twice in a row、開關、焦點序列解析。

use super::*;

fn with_turns(n: u32, idle: Duration) -> AutoRecap {
    let mut r = AutoRecap::new();
    for _ in 0..n {
        r.note_turn();
    }
    r.last_turn_at = Instant::now().checked_sub(idle);
    r
}

const IDLE_OK: Duration = Duration::from_secs(recap::AUTO_RECAP_IDLE_SECS + 1);

#[test]
fn shows_after_idle_with_three_turns_and_not_twice() {
    let mut r = with_turns(3, IDLE_OK);
    assert!(r.armed(true));
    assert!(r.on_focus_return(true), "AC-092-01：閒置 ≥3 分鐘、≥3 回合，回焦點顯示");
    assert!(!r.on_focus_return(true), "AC-092-01：連續兩次回來不重複顯示");
    assert!(!r.armed(true), "已顯示後不再監看焦點");
}

#[test]
fn new_turn_allows_next_recap() {
    let mut r = with_turns(3, IDLE_OK);
    assert!(r.on_focus_return(true));
    r.note_turn();
    r.last_turn_at = Instant::now().checked_sub(IDLE_OK);
    assert!(r.on_focus_return(true));
}

#[test]
fn fewer_than_three_turns_never_shows() {
    let mut r = with_turns(2, IDLE_OK);
    assert!(!r.armed(true), "AC-092-02");
    assert!(!r.on_focus_return(true), "AC-092-02");
}

#[test]
fn short_idle_does_not_show_but_stays_armed() {
    let mut r = with_turns(5, Duration::from_secs(10));
    assert!(r.armed(true));
    assert!(!r.on_focus_return(true), "AC-092-01：未滿 3 分鐘不顯示");
    assert!(r.armed(true));
}

#[test]
fn disabled_setting_blocks_auto_recap() {
    let mut r = with_turns(5, IDLE_OK);
    assert!(!r.armed(false), "AC-092-04：關閉後不監看");
    assert!(!r.on_focus_return(false), "AC-092-04：關閉後不顯示");
    assert!(r.on_focus_return(true), "AC-092-04：重新開啟後恢復");
}

#[test]
fn no_turn_yet_is_not_armed() {
    assert!(!AutoRecap::new().armed(true));
}

#[test]
fn split_focus_extracts_events_and_keeps_other_bytes() {
    let (ev, rest) = split_focus(b"\x1b[Oa\x1b[I\x1b[Ab");
    assert_eq!(ev, vec![FocusEvent::Lost, FocusEvent::Gained]);
    assert_eq!(rest, b"a\x1b[Ab".to_vec());
}

#[test]
fn echo_text_strips_escape_sequences_and_controls() {
    assert_eq!(echo_text(b"\x1b[200~hi\x01\n\x1b[201~"), "hi\n");
}

#[test]
fn strip_focus_seqs_cleans_input_line() {
    assert_eq!(strip_focus_seqs("\x1b[O\x1b[I/config sessionRecap off\n".into()), "/config sessionRecap off\n");
    assert_eq!(strip_focus_seqs("plain\n".into()), "plain\n");
}
