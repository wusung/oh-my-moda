use super::*;

#[test]
fn display_url_drops_credentials_query_and_fragment() {
    for (url, want) in [
        ("http://u:p@h.invalid:81/a?b=c#d", "http://h.invalid:81/a"),
        ("https://h.invalid", "https://h.invalid/"),
        ("ftp://u:p@h.invalid/x", "ftp://h.invalid/x"),
        ("http://h.invalid/\u{1b}[31m\u{202e}", "http://h.invalid/%1B[31m%E2%80%AE"),
    ] {
        assert_eq!(display_url(&Url::parse(url).unwrap()), want);
    }
}

#[test]
fn url_secrets_cover_raw_and_decoded_forms() {
    let mut secrets = Secrets::default();
    secrets.add_url(&Url::parse("http://us%40er-x:pass%3Aword@h.invalid/?key=va%2Flue1&k2=second").unwrap());
    let cleaned = secrets.clean("us%40er-x us@er-x pass%3Aword pass:word va%2Flue1 va/lue1 second h.invalid", 1000);
    assert_eq!(cleaned, format!("{}h.invalid", "[redacted] ".repeat(7)));
}

#[test]
fn short_values_are_not_redacted_and_longer_ones_go_first() {
    let mut secrets = Secrets::default();
    for value in ["", "true", "abcdef", "abcdef-ghi"] {
        secrets.add(value);
    }
    assert_eq!(secrets.clean("true abcdef-ghi abcdef", 100), "true [redacted] [redacted]");
}

#[test]
fn percent_decode_keeps_incomplete_sequences() {
    assert_eq!(percent_decode("%41%2f%zz%4"), "A/%zz%4");
}
