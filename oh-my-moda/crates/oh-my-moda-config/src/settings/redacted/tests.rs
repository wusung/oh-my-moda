use super::*;

#[test]
fn secret_hides_the_value() {
    assert_eq!(secret(""), "");
    assert_eq!(secret("D339-FAKE-REDACTED-KEY-0001"), "<secret>");
}

#[test]
fn url_hides_credentials_and_query() {
    assert_eq!(url(""), "");
    assert_eq!(url("http://h/v1"), "http://h/v1");

    let masked = url("http://u:PASS@h/v1?token=T#f");
    assert!(masked.contains("h/v1"), "{masked}");
    assert!(masked.contains(" (credentials or query hidden)"), "{masked}");
    assert!(!masked.contains("u:"), "{masked}");
    assert!(!masked.contains("PASS"), "{masked}");
    assert!(!masked.contains("token"), "{masked}");
    assert!(!masked.contains("T#f"), "{masked}");

    assert_eq!(url("not a url"), "<invalid URL>");
}
