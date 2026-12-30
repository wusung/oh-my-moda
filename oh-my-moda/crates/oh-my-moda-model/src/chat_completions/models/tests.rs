use super::*;

#[test]
fn models_url_strips_trailing_slash() {
    assert_eq!(models_url("https://example.com/v1/"), "https://example.com/v1/models");
    assert_eq!(models_url("https://example.com/v1"), "https://example.com/v1/models");
    assert_eq!(models_url("http://127.0.0.1:11434/v1/"), "http://127.0.0.1:11434/v1/models");
}
