use super::greeting::{answer, parse_answer, parse_request, request};
use super::*;
use oh_my_moda_agent::history::HistoryEntry;

fn say(lease: &Lease, text: &str) {
    lease.slot().recorder().record(HistoryEntry::User { text: text.to_string() });
}

fn said(slot: &Slot) -> Vec<String> {
    let entries = slot.recorder().full_snapshot().into_iter();
    entries.filter_map(|e| if let HistoryEntry::User { text } = e { Some(text) } else { None }).collect()
}

/// 以代號接回後內容相同、代號不變；沒有代號或代號錯誤時是新的對話。
#[tokio::test]
async fn a_code_brings_the_conversation_back() {
    let all = Arc::new(Conversations::default());
    let first = all.open(None).await;
    say(&first, "alpha");
    let code = first.code().to_string();
    assert!(code.len() == 32 && code.bytes().all(|b| b.is_ascii_hexdigit()), "{}", code.len());
    assert_eq!(first.origin(), Origin::New);
    drop(first);

    let other = all.open(None).await;
    assert_eq!((other.origin(), said(other.slot())), (Origin::New, vec![]));
    assert_ne!(other.code(), code);
    let wrong = all.open(Some(&"0".repeat(32))).await;
    assert_eq!((wrong.origin(), said(wrong.slot())), (Origin::Lost, vec![]));
    assert_ne!(wrong.code(), "0".repeat(32), "不採用用戶端指定的代號");

    let back = all.open(Some(&code)).await;
    assert_eq!((back.origin(), back.code(), said(back.slot())), (Origin::Resumed, code.as_str(), vec!["alpha".to_string()]));
    back.slot().clear();
    drop(back);
    assert_eq!(said(all.open(Some(&code)).await.slot()), Vec::<String>::new(), "清除之後接回的是新對話");
}

/// 接管：舊連線放手之前，新連線拿不到對話。
#[tokio::test]
async fn a_takeover_waits_for_the_old_connection() {
    let all = Arc::new(Conversations::default());
    let old = all.open(None).await;
    say(&old, "alpha");
    let code = old.code().to_string();
    let next = tokio::spawn({
        let (all, code) = (Arc::clone(&all), code.clone());
        async move { all.open(Some(&code)).await }
    });
    old.taken_over().await;
    assert!(!next.is_finished());
    say(&old, "bravo");
    drop(old);
    let next = next.await.unwrap();
    assert_eq!((next.origin(), next.code()), (Origin::Resumed, code.as_str()));
    assert_eq!(said(next.slot()), ["alpha", "bravo"]);
}

/// 保留 10 分鐘、最多 8 段，先丟最早斷線的。
#[test]
fn parked_conversations_expire_and_are_limited() {
    let start = Instant::now();
    let mut state = State::default();
    for i in 0..9 {
        state.park(i.to_string(), Slot::empty(), start + Duration::from_secs(i));
    }
    let codes = |state: &State| state.parked.iter().map(|p| p.code.clone()).collect::<Vec<_>>().join("");
    assert_eq!(codes(&state), "12345678");
    state.drop_expired(start + Duration::from_secs(600));
    assert_eq!(codes(&state), "12345678", "最早的一段才 599 秒");
    state.drop_expired(start + Duration::from_secs(602));
    assert_eq!(codes(&state), "345678");
}

#[test]
fn greeting_lines_round_trip() {
    assert_eq!(parse_request(&request(None)), Some(None));
    assert_eq!(parse_request(&request(Some("c0de"))), Some(Some("c0de")));
    for input in ["hi", "conversation c0de", "", "\u{4}", "\u{4}conversations"] {
        assert_eq!(parse_request(input), None, "{input:?}");
    }
    for origin in [Origin::New, Origin::Resumed, Origin::Lost] {
        assert_eq!(parse_answer(&answer(origin, "c0de")), Some((origin, "c0de")));
    }
    for line in ["", "OK", "\u{4}conversation", "\u{4}conversation new", "\u{4}conversation other c0de"] {
        assert_eq!(parse_answer(line), None, "{line:?}");
    }
}
