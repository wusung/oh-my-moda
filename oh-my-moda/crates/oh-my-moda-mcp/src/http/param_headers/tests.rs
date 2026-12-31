use super::*;
use serde_json::json;

fn schema(properties: Value) -> Value {
    json!({"type": "object", "properties": properties})
}

/// 標註在 `a` 上，型別為 string。
fn named(name: Value) -> Value {
    schema(json!({"a": {"type": "string", "x-mcp-header": name}}))
}

#[track_caller]
fn assert_rejected(schema: Value, reason: &str) {
    let error = annotations(&schema).expect_err(&schema.to_string());
    assert!(error.contains(reason), "{schema}：{error}");
}

/// `tools/call` 對 `schema` 送出 `arguments` 時的標頭。
fn sent(schema: Value, arguments: Value) -> Vec<(String, String)> {
    let headers = ToolHeaders::default();
    let mut page = json!({"tools": [{"name": "t", "inputSchema": schema}]});
    assert_eq!(headers.accept_page("tools", &mut page), []);
    let body = json!({"method": "tools/call", "params": {"name": "t", "arguments": arguments}});
    let sent = headers.for_request(&["tools/call"], &body).into_iter();
    sent.map(|(name, value)| (name.to_string(), value.to_str().unwrap().to_string())).collect()
}

#[test]
fn header_names_must_be_tokens() {
    for name in ["Region", "x", "A-b_c.1", "!#$%&'*+-.^_`|~"] {
        assert_eq!(annotations(&named(json!(name))).unwrap().len(), 1, "{name}");
    }
    for name in ["", "a b", "a:b", "a\r\nb", "a\u{7f}", "區域", "a\"b", "a(b)"] {
        assert_rejected(named(json!(name)), "is not a valid header name");
    }
    assert_rejected(named(json!(1)), "is not a string");
}

#[test]
fn header_names_are_unique_ignoring_case() {
    let pair = |second: &str| {
        schema(json!({"a": {"type": "string", "x-mcp-header": "Region"}, "b": {"type": "string", "x-mcp-header": second}}))
    };
    assert_eq!(annotations(&pair("Zone")).unwrap().len(), 2);
    assert_rejected(pair("REGION"), "used twice");
}

#[test]
fn only_primitive_types_are_allowed() {
    let typed = |kind: Value| schema(json!({"a": {"type": kind, "x-mcp-header": "A"}}));
    for kind in [json!("string"), json!("integer"), json!("boolean"), json!(["string", "null"])] {
        assert!(annotations(&typed(kind.clone())).is_ok(), "{kind}");
    }
    for kind in [json!("number"), json!("object"), json!("array"), json!("null"), json!(["string", "integer"]), Value::Null] {
        assert_rejected(typed(kind), "is not a string, integer or boolean");
    }
}

#[test]
fn annotations_are_reachable_through_properties_only() {
    let leaf = json!({"type": "string", "x-mcp-header": "A"});
    let nested = schema(json!({"o": {"type": "object", "properties": {"a": leaf}}}));
    assert_eq!(annotations(&nested).unwrap()[0].path, ["o", "a"]);
    let inner = schema(json!({"a": leaf}));
    for elsewhere in [
        leaf.clone(),
        schema(json!({"list": {"type": "array", "items": leaf}})),
        schema(json!({"list": {"type": "array", "items": inner}})),
        json!({"oneOf": [inner]}),
        json!({"anyOf": [inner]}),
        json!({"allOf": [inner]}),
        json!({"not": inner}),
        json!({"if": inner}),
        json!({"then": inner}),
        json!({"$defs": {"d": leaf}}),
        json!({"additionalProperties": leaf}),
    ] {
        assert_rejected(elsewhere, "reached through 'properties' only");
    }
}

/// 名稱剛好是 `x-mcp-header` 的參數，以及預設值與範例中的同名欄位，都不是標註。
#[test]
fn data_and_property_names_are_not_annotations() {
    let schema = schema(json!({
        "x-mcp-header": {"type": "string"},
        "a": {"type": "object", "default": {"x-mcp-header": 1}, "examples": [{"x-mcp-header": 1}]},
    }));
    assert_eq!(annotations(&schema), Ok(vec![]));
}

#[test]
fn values_are_taken_from_the_exact_path() {
    let schema = schema(json!({
        "region": {"type": "string", "x-mcp-header": "Region"},
        "o": {"type": "object", "properties": {
            "n": {"type": "integer", "x-mcp-header": "N"},
            "b": {"type": "boolean", "x-mcp-header": "B"},
        }},
    }));
    let mut all = sent(schema.clone(), json!({"region": "世界", "o": {"n": -5, "b": false}, "n": 9}));
    all.sort();
    let expected = [("mcp-param-b", "false"), ("mcp-param-n", "-5"), ("mcp-param-region", "=?base64?5LiW55WM?=")];
    assert_eq!(all, expected.map(|(k, v)| (k.to_string(), v.to_string())));
    for missing in [json!({}), json!({"region": null, "o": null}), json!({"region": 1, "o": {"n": "5", "b": "true"}}), json!([])] {
        assert_eq!(sent(schema.clone(), missing.clone()), [], "{missing}");
    }
}

#[test]
fn integers_outside_the_safe_range_are_omitted() {
    let schema = schema(json!({"n": {"type": "integer", "x-mcp-header": "N"}}));
    for n in [9_007_199_254_740_991_i64, -9_007_199_254_740_991] {
        assert_eq!(sent(schema.clone(), json!({"n": n})), [("mcp-param-n".to_string(), n.to_string())]);
    }
    for n in [json!(9_007_199_254_740_992_i64), json!(-9_007_199_254_740_992_i64), json!(u64::MAX), json!(1.5)] {
        assert_eq!(sent(schema.clone(), json!({"n": n.clone()})), [], "{n}");
    }
}

#[test]
fn pages_are_merged_and_invalid_tools_removed() {
    let headers = ToolHeaders::default();
    let tool = |name: &str, header: &str| json!({"name": name, "inputSchema": named(json!(header))});
    let count = |name: &str| {
        let body = json!({"method": "tools/call", "params": {"name": name, "arguments": {"a": "v"}}});
        headers.for_request(&["tools/call"], &body).len()
    };
    let mut first = json!({"tools": [tool("one", "A"), tool("bad", "a b")]});
    let rejected = headers.accept_page("tools", &mut first);
    assert_eq!((rejected.len(), rejected[0].0.as_str()), (1, "bad"));
    assert_eq!(first, json!({"tools": [tool("one", "A")]}));
    assert_eq!(headers.accept_page("tools", &mut json!({"tools": [tool("two", "B")]})), []);
    assert_eq!((count("one"), count("two"), count("bad")), (1, 1, 0));
    // 重新列出時，標註已取消的工具不再加標頭。
    headers.accept_page("tools", &mut json!({"tools": [{"name": "one", "inputSchema": {"type": "object"}}]}));
    assert_eq!((count("one"), count("two")), (0, 1));
    let read = json!({"method": "prompts/get", "params": {"name": "two", "arguments": {"a": "v"}}});
    assert_eq!(headers.for_request(&["tools/call"], &read), []);
}
