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
    assert!(report.unbound.contains(&("Chat".to_string(), "ctrl+s".to_string())));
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
    // Claude Code：`ctrl+ k` 讀成 `ctrl+` 與 `k` 的 chord，永不觸發 → 略過並警告。
    let f = file(vec![block("Global", &[("ctrl+ k", Some("app:toggleTodos"))])]);
    let report = validate(&f);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("parsed as chord")));
    assert!(!report.index.contains_key(&("Global".to_string(), "ctrl+k".to_string())));
    assert!(report.index.is_empty());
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

// ---------------------------------------------------------------------------
// 修飾鍵別名、特殊鍵別名、修飾鍵順序（對標 Claude Code 語法）
// ---------------------------------------------------------------------------

#[test]
fn test_meta_opt_option_are_alt() {
    for raw in ["meta+p", "opt+p", "option+p", "Alt+P"] {
        assert_eq!(normalize_key(raw).unwrap(), "alt+p", "{raw}");
    }
    for raw in ["cmd+k", "command+k", "super+k", "win+k"] {
        assert_eq!(normalize_key(raw).unwrap(), "cmd+k", "{raw}");
    }
    assert_eq!(normalize_key("control+k").unwrap(), "ctrl+k");
}

#[test]
fn test_modifier_order_and_aliases_normalized() {
    assert_eq!(normalize_key("Shift+Ctrl+C").unwrap(), "ctrl+shift+c");
    assert_eq!(normalize_key("esc").unwrap(), "escape");
    assert_eq!(normalize_key("ctrl+x Return").unwrap(), "ctrl+x enter");
    assert_eq!(normalize_key("ctrl+k   ctrl+s").unwrap(), "ctrl+k ctrl+s");
    assert_eq!(normalize_key("caps_lock").unwrap(), "capslock");
}

#[test]
fn test_reserved_key_in_chord_blocked_and_null_reserved_reported() {
    let f = file(vec![block(
        "Chat",
        &[("ctrl+x ctrl+c", Some("chat:submit")), ("ctrl+d", None)],
    )]);
    let report = validate(&f);
    assert!(report.index.is_empty());
    assert!(report.unbound.is_empty());
    assert_eq!(report.warnings.iter().filter(|w| w.contains("reserved key")).count(), 2);
}

#[test]
fn test_unknown_action_skipped_default_kept() {
    // AC：未知 action 被略過，該鍵的預設綁定保留。
    let f = file(vec![block("Chat", &[("ctrl+s", Some("chat:stashh"))])]);
    let report = validate(&f);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("unknown action 'chat:stashh'")));
    let eff = EffectiveBindings::from_report(&report);
    assert_eq!(eff.get("Chat", "ctrl+s").map(|a| a.to_string()).as_deref(), Some("chat:stash"));
}

#[test]
fn test_duplicate_after_normalization_reported() {
    let f = file(vec![
        block("Chat", &[("ctrl+K", Some("chat:stash"))]),
        block("Chat", &[("Control+k", Some("chat:submit"))]),
    ]);
    let report = validate(&f);
    assert!(report.warnings.iter().any(|w| w.contains("duplicate binding")));
    assert_eq!(report.index.len(), 1);
}

#[test]
fn test_terminal_conflict_hint_is_not_error() {
    let f = file(vec![block("Chat", &[("ctrl+b", Some("chat:stash"))])]);
    let report = validate(&f);
    assert!(!report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("tmux prefix")));
    assert!(report.index.contains_key(&("Chat".to_string(), "ctrl+b".to_string())));
}

#[test]
fn test_permission_prompt_context_known() {
    let f = file(vec![block("PermissionPrompt", &[("ctrl+x r", None)])]);
    assert!(!validate(&f).has_errors);
}

#[test]
fn test_invalid_json_lenient_reports_and_uses_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keybindings.json");
    std::fs::write(&path, "{ not json").unwrap();
    let (_f, report) = load_keybindings_lenient(&path);
    assert!(report.warnings.iter().any(|w| w.contains("invalid JSON")));
    let (eff, _) = load_effective(&path);
    assert_eq!(eff.len(), EffectiveBindings::defaults().len());
}

// ---------------------------------------------------------------------------
// 目錄與預設表一致性
// ---------------------------------------------------------------------------

#[test]
fn test_catalogs_sorted_and_unique() {
    assert!(KNOWN_ACTIONS.windows(2).all(|w| w[0] < w[1]), "KNOWN_ACTIONS must be sorted/unique");
    assert!(KNOWN_CONTEXTS.windows(2).all(|w| w[0] < w[1]), "KNOWN_CONTEXTS must be sorted/unique");
    let keys: Vec<(&str, &str)> = DEFAULT_BINDINGS.iter().map(|(c, k, _)| (*c, *k)).collect();
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "DEFAULT_BINDINGS must be sorted/unique");
}

#[test]
fn test_defaults_are_valid() {
    let report = validate(&default_keybindings());
    let errors: Vec<&String> = report
        .warnings
        .iter()
        .filter(|w| !w.contains("may conflict"))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    for (ctx, key, _) in DEFAULT_BINDINGS {
        assert_eq!(normalize_key(key).unwrap(), *key, "default key not normalized: {ctx} {key}");
    }
    assert_eq!(report.index.len(), DEFAULT_BINDINGS.len());
}

#[test]
fn test_effective_user_overrides_and_null_unbinds() {
    // AC-078-01／02：使用者綁定覆寫預設；null 解除預設。
    let f = file(vec![block(
        "Chat",
        &[("ctrl+e", Some("chat:externalEditor")), ("ctrl+s", None)],
    )]);
    let eff = EffectiveBindings::from_report(&validate(&f));
    assert_eq!(
        eff.get("Chat", "ctrl+e").map(|a| a.to_string()).as_deref(),
        Some("chat:externalEditor")
    );
    assert!(eff.get("Chat", "ctrl+s").is_none());
    assert!(EffectiveBindings::defaults().get("Chat", "ctrl+s").is_some());
}

#[test]
fn test_unbinding_all_ctrl_x_chords_frees_prefix() {
    let defaults = EffectiveBindings::defaults();
    assert!(defaults.is_prefix("Task", "ctrl+x"));
    let f = file(vec![block("Task", &[("ctrl+x ctrl+b", None)])]);
    let eff = EffectiveBindings::from_report(&validate(&f));
    assert!(!eff.is_prefix("Task", "ctrl+x"));
    assert!(eff.is_prefix("Chat", "ctrl+x"), "other contexts keep their chords");
}

// ---------------------------------------------------------------------------
// /keybindings 建檔與報告
// ---------------------------------------------------------------------------

#[test]
fn test_report_creates_file_then_reports_reserved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub").join("keybindings.json");
    let out = keybindings_report(&path).unwrap();
    assert!(out.contains("(created)"), "{out}");
    assert!(out.contains("No problems found."), "{out}");
    let parsed: KeybindingsFile = serde_json::from_str(TEMPLATE).unwrap();
    assert!(parsed.schema.is_some() && parsed.docs.is_some());

    // AC-078-04：綁定 ctrl+c 時解析輸出含 reserved 警告。
    std::fs::write(
        &path,
        r#"{"bindings":[{"context":"Chat","bindings":{"ctrl+c":"chat:submit"}}]}"#,
    )
    .unwrap();
    let out = keybindings_report(&path).unwrap();
    assert!(!out.contains("(created)"));
    assert!(out.contains("reserved"), "{out}");
}

// ---------------------------------------------------------------------------
// D-246：綁定僅可在設定檔中驗證，尚未對輸入生效
// ---------------------------------------------------------------------------

#[test]
fn test_report_states_bindings_not_yet_applied_to_input() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keybindings.json");
    let out = keybindings_report(&path).unwrap();
    assert!(out.contains("(created)"), "{out}");
    assert!(
        out.contains("verifiable but not yet applied to input"),
        "{out}"
    );
    assert!(
        !out.contains("changes apply without restart"),
        "{out}"
    );
    assert!(out.contains("No problems found."), "{out}");
}
