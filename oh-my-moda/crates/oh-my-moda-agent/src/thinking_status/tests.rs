use super::*;

#[test]
fn duration_under_a_minute() {
    assert_eq!(format_duration(0), "0s");
    assert_eq!(format_duration(59), "59s");
}

#[test]
fn duration_minutes_and_seconds() {
    assert_eq!(format_duration(60), "1m 0s");
    assert_eq!(format_duration(125), "2m 5s");
}

#[test]
fn tokens_in_thousands_one_decimal() {
    assert_eq!(format_tokens(0), "0.0k");
    assert_eq!(format_tokens(2100), "2.1k");
    assert_eq!(format_tokens(12_345), "12.3k");
}

#[test]
fn status_text_matches_req_207_format() {
    assert_eq!(status_text(125, 2100, true), "✻ Thinking… (2m 5s · ↓ 2.1k tokens)");
    assert_eq!(status_text(3, 0, false), "* Thinking... (3s - v 0.0k tokens)");
}

#[test]
fn completed_text_matches_req_207_format() {
    assert_eq!(completed_text(Duration::from_secs(125)), "Completed in 2m 5s");
    assert_eq!(completed_text(Duration::from_millis(4_900)), "Completed in 4s");
}
