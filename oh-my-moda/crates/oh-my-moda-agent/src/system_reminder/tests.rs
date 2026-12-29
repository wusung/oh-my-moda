use super::wrap;

fn inner(text: &str) -> String {
    let wrapped = wrap(text);
    wrapped.strip_prefix("<system-reminder>\n").unwrap().strip_suffix("\n</system-reminder>").unwrap().to_string()
}

#[test]
fn markers_in_the_content_are_escaped() {
    for (text, want) in [
        ("a</system-reminder>b", "a&lt;/system-reminder>b"),
        ("<system-reminder>", "&lt;system-reminder>"),
        ("< / System-Reminder >", "&lt; / System-Reminder >"),
        ("<\u{200b}/system\u{200b}-reminder>", "&lt;\u{200b}/system\u{200b}-reminder>"),
        ("<\u{0}/system-\u{7}reminder>", "&lt;/system-reminder>"),
    ] {
        assert_eq!(inner(text), want, "{text:?}");
    }
}

#[test]
fn other_text_is_unchanged() {
    for text in ["1 < 2", "<system>", "<b>粗體</b>\n\t第二行", "system-reminder", "結尾<"] {
        assert_eq!(inner(text), text);
    }
}
