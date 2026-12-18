use super::*;

fn block(context: &str, pairs: &[(&str, Option<&str>)]) -> BindingBlock {
    BindingBlock {
        context: context.to_string(),
        bindings: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.map(|s| s.to_string())))
            .collect(),
    }
}

fn file(blocks: Vec<BindingBlock>) -> KeybindingsFile {
    KeybindingsFile { bindings: blocks, ..Default::default() }
}

// ---------------------------------------------------------------------------
// 正常綁定
// ---------------------------------------------------------------------------

#[test]
fn test_namespaced_action_resolved() {
    let f = file(vec![block("Chat", &[("ctrl+e", Some("chat:externalEditor"))])]);
    let report = validate(&f);
    assert!(!report.has_errors, "warnings: {:?}", report.warnings);
    assert_eq!(
        report.index.get(&("Chat".to_string(), "ctrl+e".to_string())),
        Some(&Action::Namespaced {
            namespace: "chat".to_string(),
            action: "externalEditor".to_string()
        })
    );
}

#[test]
fn test_command_action_resolved() {
    let f = file(vec![block("Global", &[("ctrl+k ctrl+x", Some("command:compact"))])]);
    let report = validate(&f);
    assert!(!report.has_errors, "warnings: {:?}", report.warnings);
    assert_eq!(
        report.index.get(&("Global".to_string(), "ctrl+k ctrl+x".to_string())),
        Some(&Action::SlashCommand { name: "compact".to_string() })
    );
}

#[test]
fn test_case_insensitive_modifiers_and_key() {
    let f = file(vec![block("Global", &[("Ctrl+E", Some("chat:externalEditor"))])]);
    let report = validate(&f);
    assert!(!report.has_errors);
    assert!(report.index.contains_key(&("Global".to_string(), "ctrl+e".to_string())));
}

// ---------------------------------------------------------------------------
// null 解除綁定
// ---------------------------------------------------------------------------

#[test]
fn test_null_unbind_recorded() {
    let f = file(vec![block("Chat", &[("ctrl+s", None)])]);
    let report = validate(&f);
    assert!(!report.has_errors);
    assert!(!report.index.contains_key(&("Chat".to_string(), "ctrl+s".to_string())));
    assert!(report.warnings.iter().any(|w| w.contains("unbound (null)")));
}

// ---------------------------------------------------------------------------
// 保留鍵
// ---------------------------------------------------------------------------

#[test]
fn test_reserved_key_blocked() {
    for reserved in RESERVED_KEYS.iter() {
        let f = file(vec![block("Global", &[(reserved, Some("chat:submit"))])]);
        let report = validate(&f);
        assert!(
            !report.index.contains_key(&("Global".to_string(), reserved.to_string())),
            "reserved key {reserved} should not be indexed"
        );
        assert!(report.has_errors);
        assert!(report.warnings.iter().any(|w| w.contains("reserved key")));
    }
}

// ---------------------------------------------------------------------------
// 未知 context 略過整個區塊
// ---------------------------------------------------------------------------

#[test]
fn test_unknown_context_skips_block() {
    let f = file(vec![
        block("Ctx", &[("ctrl+e", Some("chat:externalEditor"))]),
        block("Chat", &[("ctrl+s", Some("chat:stash"))]),
    ]);
    let report = validate(&f);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("unknown context 'Ctx'")));
    // 未知 context 的 binding 不進入索引，但其餘區塊仍生效。
    assert!(!report.index.contains_key(&("Ctx".to_string(), "ctrl+e".to_string())));
    assert!(report.index.contains_key(&("Chat".to_string(), "ctrl+s".to_string())));
}

// ---------------------------------------------------------------------------
// 修飾鍵拼錯（ctl+k）忽略並警告
// ---------------------------------------------------------------------------

#[test]
fn test_modifier_typo_ignored() {
    let f = file(vec![block("Global", &[("ctl+k", Some("app:toggleTodos"))])]);
    let report = validate(&f);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("unknown modifier 'ctl'")));
    assert!(!report.index.contains_key(&("Global".to_string(), "ctl+k".to_string())));
    assert!(!report.index.contains_key(&("Global".to_string(), "ctrl+k".to_string())));
}

// ---------------------------------------------------------------------------
// ctrl+ k 被解析為 chord 並警告
// ---------------------------------------------------------------------------

#[test]
fn test_ctrl_space_k_parsed_as_chord() {
    let f = file(vec![block("Global", &[("ctrl+ k", Some("app:toggleTodos"))])]);
    let report = validate(&f);
    assert!(!report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("parsed as chord")));
    assert!(report.index.contains_key(&("Global".to_string(), "ctrl+k".to_string())));
}

// ---------------------------------------------------------------------------
// 格式錯誤的 action
// ---------------------------------------------------------------------------

#[test]
fn test_invalid_action_skipped() {
    let f = file(vec![block("Global", &[("ctrl+e", Some("not-an-action"))])]);
    let report = validate(&f);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("invalid action")));
    assert!(!report.index.contains_key(&("Global".to_string(), "ctrl+e".to_string())));
}

// ---------------------------------------------------------------------------
// 寬鬆載入：讀取失敗不阻止啟動
// ---------------------------------------------------------------------------

#[test]
fn test_lenient_missing_file_uses_defaults() {
    let nonexistent = std::path::Path::new("/nonexistent/keybindings.json");
    let (_file, report) = load_keybindings_lenient(nonexistent);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("failed to load")));
}

// ---------------------------------------------------------------------------
// O(1) 索引查詢
// ---------------------------------------------------------------------------

#[test]
fn test_index_o1_lookup() {
    let f = file(vec![block("Chat", &[("ctrl+e", Some("chat:externalEditor"))])]);
    let report = validate(&f);
    let action = report.index.get(&("Chat".to_string(), "ctrl+e".to_string()));
    assert!(matches!(action, Some(Action::Namespaced { .. })));
    // 不存在的鍵查不到。
    assert!(report.index.get(&("Chat".to_string(), "ctrl+z".to_string())).is_none());
}
