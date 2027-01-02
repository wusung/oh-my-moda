use super::next_after_id;
use serde_json::json;

#[test]
fn sa370_pages_continue_until_done_repeated_or_twenty() {
    let more = json!({"has_more": true, "last_id": "b"});
    assert_eq!(next_after_id(&more, Some("a"), 1).as_deref(), Some("b"));
    assert_eq!(next_after_id(&more, Some("a"), 19).as_deref(), Some("b"));
    assert_eq!(next_after_id(&more, Some("a"), 20), None);
    assert_eq!(next_after_id(&more, Some("b"), 2), None);
    for body in [
        json!({"has_more": false, "last_id": "b"}),
        json!({"has_more": "true", "last_id": "b"}),
        json!({"has_more": true, "last_id": null}),
        json!({"has_more": true, "last_id": ""}),
        json!([]),
    ] {
        assert_eq!(next_after_id(&body, None, 1), None, "{body}");
    }
}
