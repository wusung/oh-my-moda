use super::*;

fn config(names: &[&str]) -> McpConfig {
    let servers: serde_json::Map<_, _> =
        names.iter().map(|n| (n.to_string(), serde_json::json!({"command": "true"}))).collect();
    McpConfig::from_str(&serde_json::json!({"mcpServers": servers}).to_string()).unwrap()
}

#[test]
fn normalizes_other_characters_to_underscore() {
    assert_eq!(full_name("my.srv", "get data"), "mcp__my_srv__get_data");
    assert_eq!(full_name("a-b_C9", "工具"), "mcp__a-b_C9____");
}

#[test]
fn splits_by_configured_server() {
    let cfg = config(&["my.srv", "a", "a__b"]);
    assert_eq!(split_configured("mcp__my_srv__ask", &cfg), Some(("my.srv", "ask")));
    assert_eq!(split_configured("mcp__my.srv__ask", &cfg), Some(("my.srv", "ask")));
    assert_eq!(split_configured("mcp__a__b__c", &cfg), Some(("a__b", "c")));
    assert_eq!(split_configured("mcp__a__x", &cfg), Some(("a", "x")));
    assert_eq!(split_configured("mcp__zz__x", &cfg), None);
    assert_eq!(split_configured("mcp__a__", &cfg), None);
}

#[test]
fn exact_server_name_wins_over_a_normalized_one() {
    let cfg = config(&["s.x", "s_x"]);
    assert_eq!(split_configured("mcp__s_x__t", &cfg), Some(("s_x", "t")));
}
