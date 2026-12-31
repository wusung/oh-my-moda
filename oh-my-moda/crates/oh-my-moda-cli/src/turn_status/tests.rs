use super::format::{compacting, done, duration, progress, thinking_note, tokens};
use super::verbs::VERBS;
use chrono::NaiveTime;
use oh_my_moda_agent::stream_status::{Snapshot, Thinking};
use std::time::Duration;

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

#[test]
fn duration_switches_at_one_minute() {
    let shown: Vec<String> = [0, 12, 59, 60, 65, 76, 3661].map(|s| duration(secs(s))).into();
    assert_eq!(shown, ["0s", "12s", "59s", "1m 0s", "1m 5s", "1m 16s", "61m 1s"]);
    assert_eq!(duration(Duration::from_millis(999)), "0s");
}

#[test]
fn tokens_switch_to_k_at_one_thousand() {
    let shown: Vec<String> = [0, 635, 999, 1000, 3210, 12_345].map(tokens).into();
    assert_eq!(shown, ["0 tokens", "635 tokens", "999 tokens", "1.0k tokens", "3.2k tokens", "12.3k tokens"]);
}

#[test]
fn thinking_note_switches_every_ten_seconds() {
    let at = |s| thinking_note(Thinking::Active(secs(s))).unwrap();
    for (from, to, note) in [(0, 9, "thinking"), (10, 19, "still thinking"), (20, 29, "thinking more"), (30, 35, "thinking some more")] {
        assert_eq!((at(from).as_str(), at(to).as_str()), (note, note));
    }
    assert_eq!(at(600), "thinking some more");
}

#[test]
fn thought_note_is_removed_after_two_seconds() {
    let ended = |ago| thinking_note(Thinking::Ended { lasted: secs(10), ago: Duration::from_millis(ago) });
    assert_eq!(ended(0).as_deref(), Some("thought for 10s"));
    assert_eq!(ended(1999).as_deref(), Some("thought for 10s"));
    assert_eq!(ended(2000), None);
}

/// 先等 8 秒才開始 thinking：切換點依 thinking 的時間，不是整回合時間。
#[test]
fn progress_line_formats() {
    let line = |elapsed, stream| progress(secs(elapsed), "Cruising", &stream);
    let tail = |s: String| s.chars().skip(1).collect::<String>();
    assert_eq!(tail(line(9, Snapshot::default())), " Cruising…");
    let received = Snapshot { received: true, output_tokens: 635, thinking: None };
    assert_eq!(tail(line(12, received)), " Cruising… (12s · ↓ 635 tokens)");
    assert_eq!(tail(line(65, Snapshot { output_tokens: 3210, ..received })), " Cruising… (1m 5s · ↓ 3.2k tokens)");
    let thinking = |s| Snapshot { output_tokens: 80, thinking: Some(Thinking::Active(secs(s))), ..received };
    assert_eq!(tail(line(17, thinking(9))), " Cruising… (17s · ↓ 80 tokens · thinking)");
    assert_eq!(tail(line(18, thinking(10))), " Cruising… (18s · ↓ 80 tokens · still thinking)");
    assert_eq!(tail(line(43, thinking(35))), " Cruising… (43s · ↓ 80 tokens · thinking some more)");
}

#[test]
fn compacting_line_shows_elapsed_time() {
    let tail = |s: String| s.chars().skip(1).collect::<String>();
    assert_eq!(tail(compacting(secs(3))), " Compacting conversation… (3s)");
    assert_eq!(tail(compacting(secs(65))), " Compacting conversation… (1m 5s)");
}

#[test]
fn symbol_rotates_through_all_six() {
    let symbol = |ms| progress(Duration::from_millis(ms), "V", &Snapshot::default()).chars().next().unwrap();
    let seen: String = (0..7).map(|i| symbol(i * 120)).collect();
    assert_eq!(seen, "·✢*✶✻✽·");
}

#[test]
fn done_line_format() {
    let at = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
    assert_eq!(done(secs(36), "Cruised", at(21, 54)), "✻ Cruised for 36s · done 9:54 PM");
    assert_eq!(done(secs(65), "Tuned", at(0, 5)), "✻ Tuned for 1m 5s · done 12:05 AM");
    assert_eq!(done(Duration::ZERO, "Tuned", at(12, 0)), "✻ Tuned for 0s · done 12:00 PM");
}

#[test]
fn verbs_are_single_words_in_order() {
    assert!(VERBS.iter().all(|(now, past)| now.ends_with("ing") && past.ends_with("ed")));
    assert!(VERBS.iter().all(|(now, past)| !format!("{now}{past}").contains(char::is_whitespace)));
    assert!(VERBS.is_sorted() && VERBS.len() > 1);
}
