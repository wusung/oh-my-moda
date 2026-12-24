use super::{resize::CLEAR_BELOW, term::release_seq};

#[test]
fn release_resets_scroll_region_and_cursor() {
    for at_input in [true, false] {
        let seq = release_seq(at_input);
        assert!(seq.contains("\x1b[r") && seq.contains("\x1b[?25h"), "{seq:?}");
        assert!(seq.contains(CLEAR_BELOW) && seq.matches("\x1b[J").count() == 1, "{seq:?}");
    }
}
