use super::*;

fn step(attempt: u32, max_attempts: u32) -> Option<Step> {
    Some(Step { attempt, max_attempts })
}

#[test]
fn total_is_shared_by_all_kinds() {
    let mut b = Budget::new(3, false);
    assert_eq!(b.take(FailureKind::RateLimit, Output::None), step(1, 3));
    assert_eq!(b.take(FailureKind::Server, Output::None), step(2, 3));
    assert_eq!(b.take(FailureKind::Connection, Output::None), step(3, 3));
    assert_eq!(b.take(FailureKind::RateLimit, Output::None), None);
    assert_eq!(b.used(), 3);
}

#[test]
fn read_timeout_once_and_counts_toward_total() {
    let mut b = Budget::new(10, false);
    for n in 1..=4 {
        assert_eq!(b.take(FailureKind::Server, Output::None), step(n, 10));
    }
    assert_eq!(b.take(FailureKind::ReadTimeout, Output::None), step(5, 5));
    assert_eq!(b.take(FailureKind::ReadTimeout, Output::None), None);
    assert_eq!(b.take(FailureKind::Server, Output::None), step(6, 10));
}

#[test]
fn thinking_twice_and_output_never() {
    let mut b = Budget::new(10, false);
    assert_eq!(b.take(FailureKind::Connection, Output::Started), None);
    assert_eq!(b.take(FailureKind::Connection, Output::Thinking), step(1, 2));
    assert_eq!(b.take(FailureKind::Server, Output::Thinking), step(2, 2));
    assert_eq!(b.take(FailureKind::Connection, Output::Thinking), None);
}

#[test]
fn server_errors_stop_after_two_only_with_fallback() {
    let mut b = Budget::new(10, true);
    assert_eq!(b.take(FailureKind::RateLimit, Output::None), step(1, 10));
    assert_eq!(b.take(FailureKind::Server, Output::None), step(2, 3));
    assert_eq!(b.take(FailureKind::Server, Output::None), step(3, 3));
    assert_eq!(b.take(FailureKind::Server, Output::None), None);
}

/// FR-168-27：部分文字但尚無區塊完成時，只有連線中斷可重送。
#[test]
fn partial_text_only_connection_is_retryable() {
    let mut b = Budget::new(10, false);
    assert_eq!(b.take(FailureKind::Connection, Output::PartialText), step(1, 10));
    // 伺服器錯誤與 read timeout 不重送。
    assert_eq!(b.take(FailureKind::Server, Output::PartialText), None);
    assert_eq!(b.take(FailureKind::ReadTimeout, Output::PartialText), None);
    assert_eq!(b.take(FailureKind::RateLimit, Output::PartialText), None);
    assert_eq!(b.take(FailureKind::RequestTimeout, Output::PartialText), None);
    // 連線中斷仍可繼續重送（受總次數上限）。
    assert_eq!(b.take(FailureKind::Connection, Output::PartialText), step(2, 10));
}
