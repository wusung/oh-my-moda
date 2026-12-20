use super::format_line;
use serde_json::json;

fn def(name: &str) -> serde_json::Value {
    json!({"type": "function", "function": {"name": name, "description": "", "parameters": {}}})
}

#[test]
fn lists_sent_tool_names_sorted_in_one_line() {
    let defs = vec![def("write"), def("bash"), def("read"), def("edit")];
    assert_eq!(format_line(&defs), "ommd: tools: [bash, edit, read, write]");
}

#[test]
fn empty_tool_set_prints_empty_list() {
    assert_eq!(format_line(&[]), "ommd: tools: []");
}
