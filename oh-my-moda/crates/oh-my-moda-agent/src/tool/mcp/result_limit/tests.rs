use super::*;

#[test]
fn declared_size_replaces_the_defaults() {
    let tool = |n: u64| json!({"_meta": {"anthropic/maxResultSizeChars": n}});
    for (definition, env, chars, tokens) in [
        (json!({}), None, 50_000, Some(25_000)),
        (json!({}), Some("100"), 50_000, Some(100)),
        (json!({}), Some("0"), 50_000, Some(25_000)),
        (json!({}), Some("many"), 50_000, Some(25_000)),
        (tool(200_000), Some("100"), 200_000, None),
        (tool(900_000), None, 500_000, None),
        (tool(0), None, 50_000, Some(25_000)),
    ] {
        assert_eq!(Limits::new(&definition, env), Limits { chars, tokens }, "{definition} {env:?}");
    }
}

#[test]
fn images_are_exempt_from_the_token_limit_only() {
    let limits = Limits { chars: 50_000, tokens: Some(10) };
    assert!(limits.exceeded(1_000, false) && !limits.exceeded(1_000, true));
    assert!(limits.exceeded(50_001, true));
    assert_eq!(limits.excerpt_chars(), 40);
}
