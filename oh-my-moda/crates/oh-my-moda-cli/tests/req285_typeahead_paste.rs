//! REQ-285 AC-285-04／05：type-ahead 與 bracketed paste。
//! AC-04 由 d018_input_echo.rs 的 d018_pretyped_input_not_double_echoed 改寫；
//! 進入 raw 前就打好的預先輸入（核心已回顯）另以 req285_pretyped_before_raw_echoed_once 保留。
#![cfg(unix)]

mod req285_pty;
use req285_pty::*;
use std::time::Duration;

/// AC-285-04：回應期間（端點延遲）打 `2+3=?` 不按 Enter → 回應期間不回顯；下一個提示
/// 出現後畫進輸入列；Enter 後第二次請求含它；整段輸出與重建畫面都只出現一次。
/// 再於回應期間打兩行（各自 Enter）→ 依序成為第 3、4 次請求。
#[test]
fn req285_ac04_type_ahead_during_response() {
    let (url, bodies) = start_mock(Duration::from_millis(1500));
    let mut s = PtySession::spawn("ac04", &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    s.write_all(b"first\r");
    assert!(wait_bodies(&bodies, 1, WAIT), "first request never arrived");
    // 回應尚未回來（端點延遲中）：type-ahead。
    s.write_all(b"2+3=?");
    assert!(s.wait_for(ANSWER, WAIT), "output: {:?}", s.text());
    let at_answer = s.text();
    assert!(s.wait_for("2+3=?", WAIT), "type-ahead must be drawn at the next prompt: {:?}", s.text());
    assert!(!at_answer.contains("2+3=?") || at_answer.find("2+3=?") > at_answer.find(ANSWER), "no echo during the response: {at_answer:?}");
    s.write_all(b"\r");
    assert!(wait_bodies(&bodies, 2, WAIT), "second request never arrived");
    assert!(bodies.lock().unwrap()[1].contains("2+3=?"));
    assert!(s.wait_count(ANSWER, 2, WAIT), "output: {:?}", s.text());
    assert_eq!(s.text().matches("2+3=?").count(), 1, "type-ahead shown exactly once: {:?}", s.text());
    assert_eq!(screen(&s.out).iter().filter(|r| r.contains("2+3=?")).count(), 1);

    // 兩行 type-ahead：先送第三個請求，在其回應期間打兩行。兩行分兩次寫入
    // （間隔讓讀鍵執行緒分兩次讀到，否則同一次讀取的多行會被當成貼上，REQ-201 AC-201-05）。
    s.write_all(b"third\r");
    assert!(wait_bodies(&bodies, 3, WAIT));
    s.write_all(b"line-four\r");
    std::thread::sleep(Duration::from_millis(300));
    s.write_all(b"line-five\r");
    assert!(wait_bodies(&bodies, 5, Duration::from_secs(20)), "bodies: {:?}", bodies.lock().unwrap().len());
    {
        let b = bodies.lock().unwrap();
        assert!(b[3].contains("line-four") && !b[3].contains("line-five"), "4th: {}", b[3]);
        assert!(b[4].contains("line-five"), "5th: {}", b[4]);
    }
    assert!(s.wait_count(ANSWER, 5, WAIT));
    s.write_all(b"/exit\r");
    assert_eq!(s.finish().0, Exit::Code(0));
}

/// FR-154-04/05：啟動前就寫入（cooked 模式下核心已回顯）的多行預先輸入各自提交，
/// 行編輯器不重複回顯。
#[test]
fn req285_pretyped_before_raw_echoed_once() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn("pre", &["--interactive"], Some(&url), &[]);
    s.write_all(b"2+3=?\n/exit\n");
    let (exit, out) = s.finish();
    let text = String::from_utf8_lossy(&out).replace('\r', "");
    assert_eq!(exit, Exit::Code(0), "output: {text}");
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call");
    assert!(b[0].contains("2+3=?"));
    assert_eq!(text.matches("2+3=?").count(), 1, "pre-typed line echoed exactly once:\n{text}");
}

/// AC-285-05：進入提示時開 bracketed paste；`ESC[200~a\nb\nc\nd\nESC[201~` 再 Enter →
/// 只送出 1 次請求，內容含 `a\nb\nc\nd`。
#[test]
fn req285_ac05_bracketed_paste_single_submission() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn("ac05", &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    assert!(s.out.windows(8).any(|w| w == b"\x1b[?2004h"), "ESC[?2004h must be emitted");
    s.write_all(b"\x1b[200~a\nb\nc\nd\n\x1b[201~");
    assert!(s.wait_for("[Pasted text +4 lines]", WAIT), "paste must stay in the input line: {:?}", s.text());
    assert!(bodies.lock().unwrap().is_empty(), "newlines inside a paste must not submit");
    s.write_all(b"\r");
    assert!(s.wait_for(ANSWER, WAIT), "output: {:?}", s.text());
    s.write_all(b"/exit\r");
    assert_eq!(s.finish().0, Exit::Code(0));
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "one submission only: {b:?}");
    assert!(b[0].contains("a\\nb\\nc\\nd"), "body: {}", b[0]);
}
