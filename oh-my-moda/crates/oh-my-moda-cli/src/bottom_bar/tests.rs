use super::progress::format_line;
use super::term::release_seq;

#[test]
fn progress_line_format() {
    assert_eq!(format_line(9, 0), "✻ Thinking… (9s · ↓ 0.0k tokens)");
    assert_eq!(format_line(125, 2100), "✻ Thinking… (2m 5s · ↓ 2.1k tokens)");
}

#[test]
fn release_resets_scroll_region_and_cursor() {
    for at_input in [true, false] {
        let seq = release_seq(at_input);
        assert!(seq.contains("\x1b[r") && seq.contains("\x1b[?25h"), "{seq:?}");
    }
}
