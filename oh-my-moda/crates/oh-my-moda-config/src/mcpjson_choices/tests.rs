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
        layer("managed", json!({"enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["c"]})),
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
        "user",
        json!({"enableAllProjectMcpServers": true, "enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["a"]}),
    )]);
    assert_eq!(c.verdict("a"), SettingsVerdict::Disabled);
    assert_eq!(c.verdict("other"), SettingsVerdict::Enabled);
}

#[test]
fn enable_all_takes_first_layer_that_sets_it() {
    let c = McpjsonChoices::from_layers(&[
        layer("managed", json!({"enableAllProjectMcpServers": false})),
        layer("user", json!({"enableAllProjectMcpServers": true})),
    ]);
    assert!(!c.enable_all);
    let c = McpjsonChoices::from_layers(&[
        layer("custom", json!({"enableAllProjectMcpServers": "yes"})),
        layer("user", json!({"enableAllProjectMcpServers": true})),
    ]);
    assert!(c.enable_all, "型別不符的層略過，往下一層取值");
}

/// D-137：專案內的層只能拒絕，不能核准；也不影響較低層的 `enableAllProjectMcpServers`。
#[test]
fn project_layers_can_only_reject() {
    for name in ["local", "project"] {
        let approve = json!({"enableAllProjectMcpServers": true, "enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["b"]});
        let c = McpjsonChoices::from_layers(&[layer(name, approve)]);
        assert_eq!(c.verdict("a"), SettingsVerdict::Unset, "{name}");
        assert_eq!(c.verdict("b"), SettingsVerdict::Disabled, "{name}");
        for (project, user) in [(false, true), (true, false)] {
            let c = McpjsonChoices::from_layers(&[
                layer(name, json!({"enableAllProjectMcpServers": project})),
                layer("user", json!({"enableAllProjectMcpServers": user})),
            ]);
            assert_eq!(c.enable_all, user, "{name}");
        }
    }
}

#[test]
fn user_record_adds_choices_and_rejection_still_wins() {
    let mut c = McpjsonChoices::from_layers(&[layer("project", json!({"disabledMcpjsonServers": ["b"]}))]);
    c.add_user_record(&json!({"enabledMcpjsonServers": ["a", "b"], "disabledMcpjsonServers": ["c"], "mcpServers": {}}));
    assert_eq!(c.verdict("a"), SettingsVerdict::Enabled);
    assert_eq!(c.verdict("b"), SettingsVerdict::Disabled);
    assert_eq!(c.verdict("c"), SettingsVerdict::Disabled);
}
