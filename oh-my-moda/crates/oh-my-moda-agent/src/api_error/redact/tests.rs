use super::*;

#[test]
fn credentials_are_masked() {
    for (text, want) in [
        ("see https://user:pa55@host/v1?api_key=abc123&x=1", "see https://[redacted]@host/v1?api_key=[redacted]&x=1"),
        ("https://h/v1?key=abc&sig=def#top", "https://h/v1?key=[redacted]&sig=[redacted]#top"),
        ("Authorization: Bearer abc.def-123", "Authorization: [redacted]"),
        ("authorization=Basic dXNlcjpwYXNz end", "authorization=[redacted] end"),
        ("got Bearer s3cret, expected another", "got Bearer [redacted], expected another"),
        (r#"{"x-api-key":"a b c","n":1}"#, r#"{"x-api-key":[redacted],"n":1}"#),
        (r#"{\"client_secret\": \"zzz\"}"#, r#"{\"client_secret\": [redacted]}"#),
        ("Incorrect API key provided: qwerty.", "Incorrect API key provided: [redacted]"),
        ("Cookie: a=1; b=2", "Cookie: [redacted]"),
        ("bad key sk-fake-0000****0000 used", "bad key [redacted] used"),
        ("password=hunter2;user=x", "password=[redacted]"),
        ("金鑰sk-fake-00000000無效", "金鑰[redacted]無效"),
        ("jwt eyJhbGciOi.eyJzdWIi.c2ln end", "jwt [redacted] end"),
    ] {
        assert_eq!(redact(text), want);
    }
}

#[test]
fn ordinary_messages_are_unchanged() {
    for text in [
        "invalid x-api-key",
        "max_tokens: 4096 > 2048, which is the maximum",
        "prompt is too long: 210000 tokens > 200000 maximum",
        "Bearer token is missing",
        "messages.0.content: Field required, see https://example.com/docs?page=2",
        "Overloaded",
    ] {
        assert_eq!(redact(text), text);
    }
}

/// 沒有固定格式的金鑰也要遮蔽；太短的值不記。
#[test]
fn used_keys_are_masked_verbatim() {
    remember(Some("plainwordkey"));
    remember(Some("plainwordkey-longer"));
    remember(Some("no"));
    remember(None);
    assert_eq!(redact("no plainwordkey-longer or plainwordkey"), "no [redacted] or [redacted]");
}

/// D-119 第 3 點（併入第二段）：`redact("password is incorrect")` 不變（純文本錯誤不碰）。
#[test]
fn redact_password_is_incorrect_unchanged() {
    assert_eq!(redact("password is incorrect"), "password is incorrect");
}

/// D-119 第 3 點（併入第二段）：`redact_for_classifier("password is hunter2")` 會遮罩機密值。
#[test]
fn redact_for_classifier_password_is_hunter2_masked() {
    assert_eq!(
        redact_for_classifier("password is hunter2"),
        "password [redacted]"
    );
}
