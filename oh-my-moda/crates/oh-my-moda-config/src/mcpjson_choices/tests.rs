use super::*;
use serde_json::json;

fn layer(name: &str, v: Value) -> (String, Value) {
    (name.to_string(), v)
}

#[test]
fn no_keys_leaves_everything_unset() {
    let c = McpjsonChoices::from_layers(&[layer("user", json!({"model": "x"}))]);
    assert_eq!(c, McpjsonChoices::default());
    assert_eq!(c.verdict("a"), SettingsVerdict::Unset);
}

#[test]
fn enabled_and_disabled_lists_union_across_layers() {
    let c = McpjsonChoices::from_layers(&[
        layer("project", json!({"enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["c"]})),
        layer("user", json!({"enabledMcpjsonServers": ["b", 3]})),
    ]);
    assert_eq!(c.verdict("a"), SettingsVerdict::Enabled);
    assert_eq!(c.verdict("b"), SettingsVerdict::Enabled);
    assert_eq!(c.verdict("c"), SettingsVerdict::Disabled);
    assert_eq!(c.verdict("d"), SettingsVerdict::Unset);
}

#[test]
fn disabled_wins_over_enabled_and_enable_all() {
    let c = McpjsonChoices::from_layers(&[layer(
        "project",
        json!({"enableAllProjectMcpServers": true, "enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["a"]}),
    )]);
    assert_eq!(c.verdict("a"), SettingsVerdict::Disabled);
    assert_eq!(c.verdict("other"), SettingsVerdict::Enabled);
}

#[test]
fn enable_all_takes_first_layer_that_sets_it() {
    let c = McpjsonChoices::from_layers(&[
        layer("managed", json!({"enableAllProjectMcpServers": false})),
        layer("project", json!({"enableAllProjectMcpServers": true})),
    ]);
    assert!(!c.enable_all);
    let c = McpjsonChoices::from_layers(&[
        layer("project", json!({"enableAllProjectMcpServers": "yes"})),
        layer("user", json!({"enableAllProjectMcpServers": true})),
    ]);
    assert!(c.enable_all, "型別不符的層略過，往下一層取值");
}
