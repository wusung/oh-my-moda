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

#[test]
fn sent_text_covers_everything_but_images() {
    let text = |s: &str| json!({"type": "text", "text": s});
    let image = json!({"type": "image", "data": "aW1n", "mimeType": "image/png"});
    let resource = json!({"type": "resource", "resource": {"uri": "file:///a", "text": "r"}});
    let data = json!({"data": "x"});
    assert_eq!(sent_text(&[text("a")], None), "a");
    assert_eq!(sent_text(&[], Some(&data)), data.to_string());
    assert_eq!(sent_text(&[text(&data.to_string())], Some(&data)), data.to_string());
    assert_eq!(sent_text(&[text("a")], Some(&data)), format!("a{BLOCK_SEPARATOR}{data}"));
    assert_eq!(sent_text(&[resource.clone(), image], None), resource.to_string());
}
