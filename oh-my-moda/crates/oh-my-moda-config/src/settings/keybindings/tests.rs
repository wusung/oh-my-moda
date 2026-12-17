use super::*;

fn settings_with(json: &str) -> KeybindingsSettings {
    serde_json::from_str(json).expect("keybindings settings must parse")
}

#[test]
fn parses_schema_docs_and_bindings() {
    let json = r#"{
        "$schema": "https://oh-my-moda.dev/schemas/keybindings.json",
        "$docs": "https://oh-my-moda.dev/docs/keybindings",
        "bindings": [
            { "context": "Chat", "bindings": { "ctrl+e": "chat:externalEditor", "ctrl+s": null } }
        ]
    }"#;
    let s = settings_with(json);
    assert_eq!(s.schema.as_deref(), Some("https://oh-my-moda.dev/schemas/keybindings.json"));
    assert_eq!(s.docs.as_deref(), Some("https://oh-my-moda.dev/docs/keybindings"));
    assert_eq!(s.bindings.len(), 1);
    assert_eq!(s.bindings[0].context, "Chat");
    assert_eq!(s.bindings[0].bindings.len(), 2);
}

#[test]
fn null_value_is_unbind() {
    let s = settings_with(r#"{ "bindings": [{ "context": "Chat", "bindings": { "ctrl+s": null } }] }"#);
    let index = KeybindingsIndex::build(&s);
    let chord = parse_key_sequence("ctrl+s").expect("ctrl+s parse");
    let entry = index.lookup("Chat", &chord).expect("ctrl+s must be indexed");
    assert!(entry.unbind, "null binding must be an unbind entry");
}

#[test]
fn reserved_key_emits_warning_and_stays_unindexed_override() {
    let s = settings_with(r#"{ "bindings": [{ "context": "Chat", "bindings": { "ctrl+c": "chat:submit" } }] }"#);
    let index = KeybindingsIndex::build(&s);
    assert!(index.warnings.reserved.iter().any(|w| w.contains("ctrl+c")), "reserved key warning required: {:?}", index.warnings.reserved);
}

#[test]
fn unknown_context_block_is_skipped_rest_takes_effect() {
    let json = r#"{
        "bindings": [
            { "context": "Ctx", "bindings": { "ctrl+e": "chat:externalEditor" } },
            { "context": "Chat", "bindings": { "ctrl+x": "app:toggleTodos" } }
        ]
    }"#;
    let s = settings_with(json);
    let index = KeybindingsIndex::build(&s);
    assert!(index.warnings.unknown_context.iter().any(|w| w.contains("Ctx")));
    let chord = parse_key_sequence("ctrl+x").expect("ctrl+x parse");
    assert!(index.lookup("Chat", &chord).is_some(), "known context binding must remain");
    assert!(index.lookup("Ctx", &chord).is_none(), "unknown context binding must be skipped");
}

#[test]
fn unknown_action_is_skipped_with_warning() {
    let s = settings_with(r#"{ "bindings": [{ "context": "Chat", "bindings": { "ctrl+e": "foo:bar", "ctrl+x": "app:toggleTodos" } }] }"#);
    let index = KeybindingsIndex::build(&s);
    assert!(index.warnings.unknown_action.iter().any(|w| w.contains("foo:bar")), "unknown action warning required: {:?}", index.warnings.unknown_action);
    let chord = parse_key_sequence("ctrl+x").expect("ctrl+x parse");
    assert!(index.lookup("Chat", &chord).is_some(), "known action binding must remain");
}

#[test]
fn typo_modifier_and_plus_space() {
    assert!(parse_key_sequence("ctl+k").is_err(), "ctl must be an unknown modifier");
    assert!(has_plus_space("ctrl+ k"), "plus space must be flagged");
    assert!(has_plus_space("ctrl +k"), "space plus must be flagged");
    assert!(!has_plus_space("ctrl+k"), "normal binding has no plus space");
}

#[test]
fn chord_parsing_and_lookup() {
    let s = settings_with(r#"{ "bindings": [{ "context": "Chat", "bindings": { "ctrl+k ctrl+x": "app:toggleTodos" } }] }"#);
    let index = KeybindingsIndex::build(&s);
    let chord = parse_key_sequence("ctrl+k ctrl+x").expect("chord parse");
    assert_eq!(chord.0.len(), 2);
    let entry = index.lookup("Chat", &chord).expect("chord binding must be indexed");
    assert!(!entry.unbind);
    match &entry.action {
        Action::Namespaced { namespace, action } => {
            assert_eq!(namespace, "app");
            assert_eq!(action, "toggleTodos");
        }
        other => panic!("expected namespaced action, got {other:?}"),
    }
    // 大小寫不敏感：Ctrl+K Ctrl+X 同 ctrl+k ctrl+x。
    let chord_upper = parse_key_sequence("Ctrl+K Ctrl+X").expect("chord upper parse");
    assert!(index.lookup("Chat", &chord_upper).is_some());
}

#[test]
fn command_action_parsing() {
    let s = settings_with(r#"{ "bindings": [{ "context": "Global", "bindings": { "ctrl+o": "command:compact" } }] }"#);
    let index = KeybindingsIndex::build(&s);
    let chord = parse_key_sequence("ctrl+o").expect("ctrl+o parse");
    let entry = index.lookup("Global", &chord).expect("command binding indexed");
    assert!(matches!(&entry.action, Action::Command(cmd) if cmd == "compact"));
    assert!(entry.action.is_known());
}

#[test]
fn duplicate_binding_emits_warning() {
    // JSON 物件中重複鍵以最後一個值為準；此處以兩個 context 區塊驗證 index 重複警告邏輯。
    let json = r#"{
        "bindings": [
            { "context": "Chat", "bindings": { "ctrl+e": "chat:submit" } },
            { "context": "Chat", "bindings": { "ctrl+e": "chat:externalEditor" } }
        ]
    }"#;
    let s = settings_with(json);
    let index = KeybindingsIndex::build(&s);
    assert!(index.warnings.duplicate.iter().any(|w| w.contains("ctrl+e")), "duplicate warning required: {:?}", index.warnings.duplicate);
}

#[test]
fn case_insensitive_modifiers_and_keys() {
    for input in ["ctrl+e", "CTRL+E", "Ctrl+E", "control+e"] {
        let seq = parse_key_sequence(input).expect("parse {input}");
        assert_eq!(seq.0.len(), 1);
        assert!(seq.0[0].ctrl);
        assert_eq!(seq.0[0].key, "e");
    }
    assert!(parse_key_sequence("shift+E").unwrap().0[0].shift);
    assert!(parse_key_sequence("cmd+o").unwrap().0[0].meta);
    assert!(parse_key_sequence("win+o").unwrap().0[0].meta);
}

#[test]
fn special_keys() {
    for input in ["esc", "escape", "enter", "return", "tab", "space", "up", "pageup", "home"] {
        let seq = parse_key_sequence(input).expect("parse {input}");
        assert_eq!(seq.0.len(), 1);
        assert!(!seq.0[0].ctrl && !seq.0[0].shift && !seq.0[0].alt && !seq.0[0].meta);
    }
}

#[test]
fn index_lookup_is_o1_by_context_and_chord() {
    let s = settings_with(r#"{
        "bindings": [
            { "context": "Chat", "bindings": { "ctrl+e": "chat:externalEditor" } },
            { "context": "Global", "bindings": { "ctrl+o": "command:compact" } }
        ]
    }"#);
    let index = KeybindingsIndex::build(&s);
    assert_eq!(index.binding_count(), 2);
    let ce = parse_key_sequence("ctrl+e").expect("ctrl+e");
    assert!(index.lookup("Chat", &ce).is_some());
    assert!(index.lookup("Global", &ce).is_none());
    let co = parse_key_sequence("ctrl+o").expect("ctrl+o");
    assert!(index.lookup("Global", &co).is_some());
}

#[test]
fn empty_settings_yields_empty_index() {
    let s: KeybindingsSettings = serde_json::from_str(r#"{}"#).unwrap();
    let index = KeybindingsIndex::build(&s);
    assert!(index.warnings.reserved.is_empty());
    assert_eq!(index.binding_count(), 0);
    assert!(index.lookup("Chat", &parse_key_sequence("ctrl+e").unwrap()).is_none());
}
