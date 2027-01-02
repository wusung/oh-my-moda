use super::parse;

#[test]
fn reads_flags_lists_and_body() {
    let p = parse("---\r\nname: n\r\ndescription: d\r\nwhen_to_use: w\r\ndisable-model-invocation: true\r\nuser-invocable: false\r\nallowed-tools: Bash(git add *), Read\r\n---\r\n\r\nBody\r\n---\r\nmore\r\n").unwrap();
    assert_eq!((p.name.as_deref(), p.description.as_deref(), p.when_to_use.as_deref()), (Some("n"), Some("d"), Some("w")));
    assert!(p.disable_model_invocation && !p.user_invocable);
    assert_eq!(p.allowed_tools, ["Bash(git add *)", "Read"]);
    assert_eq!(p.body, "Body\n---\nmore");
}

#[test]
fn everything_is_optional() {
    for (content, body) in [("just text", "just text"), ("---\n---\nx", "x"), ("---\ndescription: 數字\n---", "")] {
        let p = parse(content).unwrap();
        assert_eq!(p.body, body);
        assert!(p.name.is_none() && p.user_invocable && !p.disable_model_invocation && p.allowed_tools.is_empty());
    }
    assert_eq!(parse("---\nallowed-tools:\n  - Bash\n  - Read\n---\n").unwrap().allowed_tools, ["Bash", "Read"]);
}

/// FR-302-09：清單與空白分隔兩種寫法。
#[test]
fn reads_argument_names() {
    for value in ["[issue, branch]", "issue branch"] {
        assert_eq!(parse(&format!("---\narguments: {value}\n---\nx")).unwrap().arguments, ["issue", "branch"], "{value}");
    }
    assert!(parse("x").unwrap().arguments.is_empty());
}

#[test]
fn broken_frontmatter_is_an_error() {
    for content in ["---\nname: [x\n---\nb", "---\nname: x\n", "---\n- a\n---\n"] {
        assert!(parse(content).is_err(), "{content}");
    }
}

/// D-407：欄位寫了但不是真值（含空值、清單）一律為否；沒寫才用預設。
#[test]
fn d407_boolean_fields() {
    let flags = |value: &str| {
        let p = parse(&format!("---\ndisable-model-invocation: {value}\nuser-invocable: {value}\n---\nx")).unwrap();
        (p.disable_model_invocation, p.user_invocable)
    };
    for value in ["true", "TRUE", "yes", "Yes", "on", "ON", "1", "\"true\"", "\"yes\"", "'on'", "\"1\""] {
        assert_eq!(flags(value), (true, true), "{value}");
    }
    for value in ["false", "no", "off", "0", "", "\"\"", "maybe", "[true]", "{a: 1}", "2"] {
        assert_eq!(flags(value), (false, false), "{value}");
    }
    let unset = parse("---\nname: n\n---\nx").unwrap();
    assert!(!unset.disable_model_invocation && unset.user_invocable);
}
