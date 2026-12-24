use super::format_line;
use serde_json::json;

/// D-243：沒有百分比時不顯示成 0%。
#[test]
fn unknown_percentage_is_not_shown_as_zero() {
    let line = |used| format_line("~/a", None, &json!({ "context_window": { "used_percentage": used } }));
    assert_eq!(line(json!(null)), "~/a  ctx --");
    assert_eq!(line(json!(0)), "~/a  ctx 0%");
}
