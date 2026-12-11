use super::*;

/// Serializes tests that mutate process env (HOME / ANTHROPIC_*) so they
/// cannot race each other within the shared test process.
static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn parses_claude_code_hooks_and_missing_permissions_deny() {
    // 貼近真實 ~/.claude/settings.json：頂層含 hooks（Claude Code 格式）、
    // model、env 等未知鍵；permissions 缺 deny（BOOT-3 修復對象）。
    // 注意：不得複製真實 settings.json 內容；以下皆為自建 fixture。
    let json = r#"{
            "env": {"EXAMPLE_FLAG": "1", "EXAMPLE_TOKEN": "not-a-real-token"},
            "model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "not-a-real-key"},
            "permissions": { "allow": ["Bash(cargo *)"] },
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo hi" } ] }
                ],
                "Stop": [
                    { "hooks": [ { "type": "command", "command": "echo stop" } ] }
                ]
            },
            "someUnknownFutureKey": {"nested": true}
        }"#;
    let settings: Settings = serde_json::from_str(json).expect("settings must parse");
    assert_eq!(settings.permissions.allow, vec!["Bash(cargo *)"]);
    assert!(settings.permissions.deny.is_empty(), "missing deny must default to empty");
    let pre = settings.hooks.hooks.get("PreToolUse").expect("PreToolUse present");
    assert_eq!(pre.len(), 1);
    assert_eq!(pre[0].matcher, "Bash");
    assert_eq!(pre[0].hooks[0].kind, "command");
    assert_eq!(pre[0].hooks[0].command, "echo hi");
    // Stop 群組缺 matcher → 預設 "*"
    let stop = settings.hooks.hooks.get("Stop").expect("Stop present");
    assert_eq!(stop[0].matcher, "*");
    assert_eq!(stop[0].hooks[0].command, "echo stop");
}

fn set_env_var(key: &str, value: Option<&str>) -> Option<String> {
    let saved = env::var(key).ok();
    unsafe {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
    saved
}

fn restore_env_var(key: &str, saved: Option<String>) {
    unsafe {
        match saved {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
}

#[test]
fn alias_opus_sonnet_haiku_resolve_from_env() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut saved = [
        set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id")),
        set_env_var("OMMD_DEFAULT_SONNET_MODEL", Some("test-sonnet-id")),
        set_env_var("OMMD_DEFAULT_HAIKU_MODEL", Some("test-haiku-id")),
    ];
    for (alias, var) in [("opus", "test-opus-id"), ("sonnet", "test-sonnet-id"), ("haiku", "test-haiku-id")] {
        let json = format!(r#"{{"model": "{alias}"}}"#);
        let settings: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.model_name(), var, "alias {alias} should resolve from env");
    }
    restore_env_var("OMMD_DEFAULT_OPUS_MODEL", std::mem::take(&mut saved[0]));
    restore_env_var("OMMD_DEFAULT_SONNET_MODEL", std::mem::take(&mut saved[1]));
    restore_env_var("OMMD_DEFAULT_HAIKU_MODEL", std::mem::take(&mut saved[2]));
}

#[test]
fn alias_without_env_falls_back_to_literal() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved = [
        set_env_var("OMMD_DEFAULT_OPUS_MODEL", None),
        set_env_var("OMMD_DEFAULT_SONNET_MODEL", None),
        set_env_var("OMMD_DEFAULT_HAIKU_MODEL", None),
        set_env_var("ANTHROPIC_DEFAULT_OPUS_MODEL", None),
        set_env_var("ANTHROPIC_DEFAULT_SONNET_MODEL", None),
        set_env_var("ANTHROPIC_DEFAULT_HAIKU_MODEL", None),
    ];
    for alias in ["opus", "sonnet", "haiku"] {
        let json = format!(r#"{{"model": "{alias}"}}"#);
        let settings: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.model_name(), alias, "alias {alias} without env must stay literal");
    }
    for (idx, var) in [
        "OMMD_DEFAULT_OPUS_MODEL",
        "OMMD_DEFAULT_SONNET_MODEL",
        "OMMD_DEFAULT_HAIKU_MODEL",
        "ANTHROPIC_DEFAULT_OPUS_MODEL",
        "ANTHROPIC_DEFAULT_SONNET_MODEL",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    ]
    .iter()
    .enumerate()
    {
        set_env_var(var, saved[idx].as_deref());
    }
}

#[test]
fn alias_not_applied_to_object_form() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved = set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id"));
    let settings: Settings =
        serde_json::from_str(r#"{"model": {"name": "opus", "endpoint": "", "api_key": ""}}"#).unwrap();
    assert_eq!(settings.model_name(), "opus");
    set_env_var("OMMD_DEFAULT_OPUS_MODEL", saved.as_deref());
}

#[test]
fn alias_requires_exact_lowercase_match() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved = set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id"));
    for name in ["Opus", "opus ", " opus", "OPUS", "opusplan"] {
        let json = format!(r#"{{"model": {name:?}}}"#);
        let settings: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.model_name(), name, "{name:?} must not be treated as alias");
    }
    set_env_var("OMMD_DEFAULT_OPUS_MODEL", saved.as_deref());
}

#[test]
fn model_as_bare_string_maps_to_name() {
    // Claude Code 真實格式：`"model": "opus"`（字串）。
    // 載入成功、name=="opus"，permissions/deny 與 hooks 仍可讀。
    let json = r#"{
            "model": "opus",
            "permissions": { "deny": ["Bash(git stash*)"] },
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo guard" } ] }
                ]
            }
        }"#;
    let settings: Settings = serde_json::from_str(json).expect("string model must parse");
    assert_eq!(settings.model.name, "opus");
    assert_eq!(settings.model.endpoint, "");
    assert_eq!(settings.model.api_key, "");
    assert_eq!(settings.permissions.deny, vec!["Bash(git stash*)"]);
    let pre = settings.hooks.hooks.get("PreToolUse").expect("PreToolUse present");
    assert_eq!(pre[0].hooks[0].command, "echo guard");
}

#[test]
fn model_as_object_keeps_existing_behavior() {
    let json = r#"{"model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "not-a-real-key"}}"#;
    let settings: Settings = serde_json::from_str(json).expect("object model must parse");
    assert_eq!(settings.model.name, "example-model");
    assert_eq!(settings.model.endpoint, "http://127.0.0.1:9");
    assert_eq!(settings.model.api_key, "not-a-real-key");
}

#[test]
fn model_as_number_is_rejected() {
    // Settings 層直接解析：數字 model → 解析失敗。
    let json = r#"{"model": 123, "permissions": {"deny": ["Bash(rm *)"]}}"#;
    assert!(serde_json::from_str::<Settings>(json).is_err());
}

#[test]
fn model_number_section_degrades_via_from_file() {
    // SA-153 生產路徑：section 級降級——model 回退預設、permissions 不受影響、warnings 指明 model。
    let content = r#"{"model": 123, "permissions": {"deny": ["Bash(rm *)"]}}"#;
    let (report, base) = load_isolated(content);
    assert_eq!(report.settings.model.name, "", "model 區段回退預設值");
    assert_eq!(report.settings.permissions.deny, vec!["Bash(rm *)".to_string()]);
    assert!(!report.settings.permissions_fail_closed, "model 失敗不得觸發 fail-closed");
    assert!(
        report.warnings.iter().any(|w| w.contains("model")),
        "warnings 應指出 model 區段，實際: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn alias_opus_resolves_via_from_file() {
    // 生產路徑（load_with_report → from_file → section!）：
    // 字串 model "opus" + env 設 → 解析為 env 值（§3-1 關鍵路徑）。
    // 注意：不可在外層再拿 ENV_LOCK（load_isolated 內部已持鎖，Mutex 不可重入），
    // 故此處以單一臨界區塊自行完成 env 注入與還原。
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved_opus = env::var("OMMD_DEFAULT_OPUS_MODEL").ok();
    // 同 load_isolated 的隔離：HOME/OMMD_SETTINGS_FILE 指向暫存目錄
    let (base, file) = isolated_settings_env("alias-from-file", r#"{"model": "opus"}"#);
    let saved: Vec<(&str, Option<String>)> = ["HOME", "OMMD_SETTINGS_FILE", "OMMD_MANAGED_SETTINGS_FILE"]
        .iter()
        .map(|k| (*k, env::var(k).ok()))
        .collect();
    unsafe {
        std::env::set_var("HOME", base.join("home"));
        std::env::set_var("OMMD_SETTINGS_FILE", &file);
        std::env::set_var("OMMD_DEFAULT_OPUS_MODEL", "test-opus-id-e2e");
        std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE");
    }
    let report = Settings::load_with_report(false);
    let resolved = report.settings.model_name();
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
        match saved_opus {
            Some(v) => std::env::set_var("OMMD_DEFAULT_OPUS_MODEL", v),
            None => std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL"),
        }
    }
    assert_eq!(resolved, "test-opus-id-e2e");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn model_string_loads_via_from_file() {
    // 生產路徑：字串 model 不再觸發 section 失敗，hooks/deny 正常載入且無 model 警告。
    let content = r#"{
            "model": "opus",
            "permissions": {"deny": ["Bash(git stash)"]},
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "echo guard"}]}]}
        }"#;
    let (report, base) = load_isolated(content);
    assert_eq!(report.settings.model.name, "opus");
    assert_eq!(report.settings.permissions.deny, vec!["Bash(git stash)".to_string()]);
    assert!(
        !report.warnings.iter().any(|w| w.contains("model")),
        "字串 model 不應產生 model 警告，實際: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn model_key_missing_uses_default() {
    let settings: Settings = serde_json::from_str(r#"{"permissions": {"deny": ["Bash(rm *)"]}}"#).unwrap();
    assert_eq!(settings.model.name, "");
    assert_eq!(settings.model.endpoint, "");
    assert_eq!(settings.model.api_key, "");
    assert_eq!(settings.permissions.deny, vec!["Bash(rm *)"]);
}

#[test]
fn parses_settings_without_permissions_and_hooks() {
    // 極端情況：完全沒有 permissions / hooks 鍵，整檔仍須可解析。
    let settings: Settings = serde_json::from_str(
        r#"{"model": {"name": "m", "endpoint": "e", "api_key": "k"}}"#,
    )
    .unwrap();
    assert!(settings.permissions.allow.is_empty());
    assert!(settings.permissions.deny.is_empty());
    assert!(settings.hooks.hooks.is_empty());
}

#[test]
fn parses_permissions_with_missing_allow() {
    let settings: Settings =
        serde_json::from_str(r#"{"permissions": {"deny": ["Bash(rm *)"]}}"#).unwrap();
    assert!(settings.permissions.allow.is_empty());
    assert_eq!(settings.permissions.deny, vec!["Bash(rm *)"]);
}

#[test]
fn hook_command_type_defaults_to_command() {
    let json = r#"{"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"command": "echo x"}]}]}}"#;
    let settings: Settings = serde_json::from_str(json).unwrap();
    let pre = &settings.hooks.hooks["PreToolUse"];
    assert_eq!(pre[0].hooks[0].kind, "command");
}

#[test]
fn test_default_settings() {
    let _env_guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Isolate from the developer's shell environment and real ~/.claude/settings.json,
    // which may define ANTHROPIC_* variables (legacy names honored as fallback).
    let keys = [
        "OMMD_BASE_URL",
        "OMMD_MODEL",
        "OMMD_AUTH_TOKEN",
        "OMMD_API_KEY",
        "MODA_API_KEY",
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_MODEL",
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_API_KEY",
        "HOME",
    ];
    let saved: Vec<(&str, Option<String>)> =
        keys.iter().map(|k| (*k, env::var(k).ok())).collect();
    let tmp = std::env::temp_dir().join(format!("ommd-default-test-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        for k in &keys {
            if *k == "HOME" {
                std::env::set_var("HOME", &tmp);
            } else {
                std::env::remove_var(k);
            }
        }
    }

    let settings = Settings::default();
    assert_eq!(settings.model_name(), "moda");
    assert!(settings.model_endpoint().is_none());
    assert_eq!(settings.model_endpoint_or_default(), DEFAULT_MODEL_ENDPOINT);
    assert!(settings.model_api_key().is_none());
    assert_eq!(settings.permissions.prompts, PermissionPrompts::User);

    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_permission_prompts_deserialize() {
    let settings: Settings = serde_json::from_str(r#"{"permissions":{"prompts":"deny","allow":[],"deny":[]}}"#).unwrap();
    assert_eq!(settings.permissions.prompts, PermissionPrompts::Deny);

    let settings: Settings = serde_json::from_str(r#"{"permissions":{"prompts":"auto","allow":[],"deny":[]}}"#).unwrap();
    assert_eq!(settings.permissions.prompts, PermissionPrompts::Auto);

    // Absent key falls back to the default
    let settings: Settings = serde_json::from_str(r#"{"permissions":{"allow":[],"deny":[]}}"#).unwrap();
    assert_eq!(settings.permissions.prompts, PermissionPrompts::User);

    // Invalid value is rejected at the serde layer
    assert!(serde_json::from_str::<Settings>(r#"{"permissions":{"prompts":"bogus"}}"#).is_err());
}

#[test]
fn test_safe_mode_ignores_custom_settings_file() {
    let _env_guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // AC-051-02: a custom settings file on disk must not be applied in safe mode.
    // Isolate from the developer's shell env and real ~/.claude/settings.json,
    // which may define ANTHROPIC_* variables (legacy names honored as fallback).
    let iso_keys = [
        "OMMD_BASE_URL",
        "OMMD_MODEL",
        "OMMD_AUTH_TOKEN",
        "OMMD_API_KEY",
        "MODA_API_KEY",
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_MODEL",
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_API_KEY",
        "HOME",
    ];
    let saved: Vec<(&str, Option<String>)> =
        iso_keys.iter().map(|k| (*k, env::var(k).ok())).collect();
    let fake_home = std::env::temp_dir().join(format!("ommd-safe-mode-home-{}", std::process::id()));
    std::fs::create_dir_all(&fake_home).unwrap();
    unsafe {
        for k in &iso_keys {
            if *k == "HOME" {
                std::env::set_var("HOME", &fake_home);
            } else {
                std::env::remove_var(k);
            }
        }
    }

    let dir = std::env::temp_dir().join(format!("ommd-safe-mode-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let custom = dir.join("custom-settings.json");
    std::fs::write(
        &custom,
        r#"{"permissions":{"prompts":"deny","allow":[],"deny":["rm"]},"model":{"name":"custom-model","endpoint":"https://example.invalid/v1","api_key":"sk-custom"}}"#,
    )
    .unwrap();

    // Sanity check: the custom file is honored in normal mode.
    // SAFETY: single-threaded test binary section; we restore the var afterwards.
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &custom) };
    let normal = Settings::load_with_safe_mode(false).unwrap();
    assert_eq!(normal.permissions.prompts, PermissionPrompts::Deny);
    assert_eq!(normal.model.name, "custom-model");

    // In safe mode the same environment must yield factory defaults.
    let safe = Settings::load_with_safe_mode(true).unwrap();
    assert_eq!(safe.permissions.prompts, PermissionPrompts::User);
    assert_eq!(safe.model.name, "");
    assert_eq!(safe.model_name(), "moda");
    assert!(safe.permissions.deny.is_empty());
    assert!(safe.keybindings.bindings.is_empty());
    assert!(safe.hooks.hooks.is_empty());
    assert!(safe.skills.paths.is_empty());

    unsafe { std::env::remove_var("OMMD_SETTINGS_FILE") };
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
    let _ = std::fs::remove_dir_all(&fake_home);
}

#[test]
fn test_permission_prompts_from_str_value() {
    assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
    assert_eq!(PermissionPrompts::from_str_value("AUTO").unwrap(), PermissionPrompts::Auto);
    assert_eq!(PermissionPrompts::from_str_value("Deny").unwrap(), PermissionPrompts::Deny);
    let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
    assert!(err.contains("user") && err.contains("auto") && err.contains("deny"));
}

// --- REQ-246: webFetchAllowRulesSkipAsk ---

#[test]
fn web_fetch_allow_rules_skip_ask_defaults_false() {
    let settings: Settings = serde_json::from_str(r#"{"permissions": {}}"#).unwrap();
    assert!(!settings.permissions.web_fetch_allow_rules_skip_ask);
}

#[test]
fn web_fetch_allow_rules_skip_ask_parses_true() {
    let settings: Settings =
        serde_json::from_str(r#"{"permissions": {"webFetchAllowRulesSkipAsk": true}}"#).unwrap();
    assert!(settings.permissions.web_fetch_allow_rules_skip_ask);
}

#[test]
fn web_fetch_allow_rules_skip_ask_parses_false() {
    let settings: Settings =
        serde_json::from_str(r#"{"permissions": {"webFetchAllowRulesSkipAsk": false}}"#).unwrap();
    assert!(!settings.permissions.web_fetch_allow_rules_skip_ask);
}

#[test]
fn web_fetch_allow_rules_skip_ask_managed_overrides_file() {
    // REQ-246-04：managed settings 存在時以 managed 為準，使用者不可單方覆寫。
    let mut managed = make_settings(vec![], vec![]);
    managed.permissions.web_fetch_allow_rules_skip_ask = true;

    let mut file = make_settings(vec![], vec![]);
    file.permissions.web_fetch_allow_rules_skip_ask = false;

    let (merged, _issues, _warnings) = merge_and_validate(
        Some((
            "managed".to_string(),
            PathBuf::from("/etc/oh-my-moda/managed-settings.json"),
            managed,
            FallbackParse::default(),
        )),
        Some((
            "project".to_string(),
            PathBuf::from("ommd.json"),
            file,
            FallbackParse::default(),
        )),
    );
    assert!(
        merged.permissions.web_fetch_allow_rules_skip_ask,
        "managed 設為 true 時應為 true，實際: {}",
        merged.permissions.web_fetch_allow_rules_skip_ask
    );
}

fn make_settings(allow: Vec<&str>, deny: Vec<&str>) -> Settings {
    let mut s = Settings::default();
    s.permissions.allow = allow.into_iter().map(String::from).collect();
    s.permissions.deny = deny.into_iter().map(String::from).collect();
    s
}

#[test]
fn merge_and_validate_drops_invalid_rules_and_keeps_valid() {
    // FR-116-04/05：一條無效規則不影響其他有效規則
    let managed = (
        "managed".to_string(),
        PathBuf::from("/etc/oh-my-moda/managed-settings.json"),
        make_settings(vec!["rm -rf"], vec!["Bash(curl * | sh)"]),
        FallbackParse::default(),
    );
    let file = (
        "project".to_string(),
        PathBuf::from("ommd.json"),
        make_settings(
            vec!["Bash(cargo *)", "Frobnicate(x)"],
            vec!["Bash(rm -rf *)", "Bash()"],
        ),
        FallbackParse::default(),
    );
    let (merged, issues, _policy_warnings) = merge_and_validate(Some(managed), Some(file));
    // managed 的有效 deny 排在最前（managed 優先）
    assert_eq!(
        merged.permissions.deny,
        vec!["Bash(curl * | sh)".to_string(), "Bash(rm -rf *)".to_string()]
    );
    assert_eq!(merged.permissions.allow, vec!["Bash(cargo *)".to_string()]);
    // 3 條無效：managed allow `rm -rf`、file allow `Frobnicate(x)`、file deny `Bash()`
    assert_eq!(issues.len(), 3);
    assert!(issues.iter().any(|i| i.rule == "rm -rf" && i.layer == "managed"));
    assert!(issues.iter().any(|i| i.rule == "Frobnicate(x)" && i.layer == "project"));
    assert!(issues.iter().any(|i| i.rule == "Bash()" && i.layer == "project"));
}

#[test]
fn merge_and_validate_without_managed_layer_keeps_file_rules() {
    let file = (
        "custom".to_string(),
        PathBuf::from("custom.json"),
        make_settings(vec!["Read(**/*.rs)"], vec!["Bash(rm -rf *)"]),
        FallbackParse::default(),
    );
    let (merged, issues, _policy_warnings) = merge_and_validate(None, Some(file));
    assert_eq!(merged.permissions.allow, vec!["Read(**/*.rs)".to_string()]);
    assert_eq!(merged.permissions.deny, vec!["Bash(rm -rf *)".to_string()]);
    assert!(issues.is_empty());
}

#[test]
fn warning_lines_name_rule_layer_and_source() {
    // FR-116-06：警告必須含規則、原因與來源
    let report = SettingsReport {
        settings: Settings::default(),
        issues: vec![crate::permission_rules::PermissionRuleIssue {
            rule: "rm -rf".to_string(),
            list: crate::permission_rules::RuleList::Deny,
            layer: "managed".to_string(),
            source: "/etc/oh-my-moda/managed-settings.json".to_string(),
            reason: "規則缺少工具名稱".to_string(),
        }],
        warnings: vec![],
        sources: vec![],
    };
    let lines = report.warning_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("rm -rf"));
    assert!(lines[0].contains("managed"));
    assert!(lines[0].contains("/etc/oh-my-moda/managed-settings.json"));
    assert!(lines[0].contains("規則缺少工具名稱"));
    // D-007：警告必須引述規則原文並明示「不生效」
    assert!(lines[0].contains("not in effect"), "實際：{}", lines[0]);
    assert!(lines[0].contains("不生效"), "實際：{}", lines[0]);
}

/// 建立隔離的 settings 載入環境：暫存 HOME、暫存 OMMD_SETTINGS_FILE，
/// 並移除 managed 層干擾。回傳 (temp_dir, settings_path)；呼叫端負責 remove_dir_all。
fn isolated_settings_env(test_name: &str, content: &str) -> (PathBuf, PathBuf) {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!(
        "ommd-settings-test-{}-{}-{}",
        test_name,
        std::process::id(),
        seq
    ));
    let home = base.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let file = base.join("settings.json");
    std::fs::write(&file, content).unwrap();
    (base, file)
}

/// 以隔離環境呼叫 load_with_report；還原所有 env。
/// ANTHROPIC_MODEL 與 ANTHROPIC_DEFAULT_*_MODEL（以及 OMMD_MODEL／OMMD_DEFAULT_*_MODEL 新名）於 load 期間亦清除，
/// 避免外部環境變數改變 `model_name()`／alias 解析結果使測試不具決定性。
fn load_isolated(content: &str) -> (SettingsReport, PathBuf) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (base, file) = isolated_settings_env("load", content);
    let saved: Vec<(&str, Option<String>)> = [
        "HOME",
        "OMMD_SETTINGS_FILE",
        "OMD_SETTINGS_FILE",
        "OMMD_MANAGED_SETTINGS_FILE",
        "OMD_MANAGED_SETTINGS_FILE",
        "OMMD_MODEL",
        "OMMD_DEFAULT_OPUS_MODEL",
        "OMMD_DEFAULT_SONNET_MODEL",
        "OMMD_DEFAULT_HAIKU_MODEL",
        "ANTHROPIC_MODEL",
        "ANTHROPIC_DEFAULT_OPUS_MODEL",
        "ANTHROPIC_DEFAULT_SONNET_MODEL",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    ]
    .iter()
    .map(|k| (*k, env::var(k).ok()))
    .collect();
    unsafe {
        std::env::set_var("HOME", base.join("home"));
        std::env::set_var("OMMD_SETTINGS_FILE", &file);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE");
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        std::env::remove_var("OMMD_MODEL");
        std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
        std::env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
        std::env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
        std::env::remove_var("ANTHROPIC_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
    }
    let report = Settings::load_with_report(false);
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
    (report, base)
}

#[test]
fn fail_closed_on_truncated_json_ac153_04() {
    // AC-153-04：語法損毀 → fail-closed 啟動警告；非互動環境權限呼叫將被拒（矩陣見 decide 單元測試）
    let (report, base) = load_isolated(r#"{"permissions": {"allow": ["Bash(cargo *)"],"#);
    assert!(report.settings.permissions_fail_closed, "語法損毀必須 fail-closed");
    assert!(report.settings.fail_closed_source.is_some());
    assert!(
        report.warnings.iter().any(|w| w.contains("fail-closed")),
        "warnings 應含 fail-closed 提示，實際: {:?}",
        report.warnings
    );
    // 語法損毀時不得產生任何 allow 效果（permissions 退回預設空清單）
    assert!(report.settings.permissions.allow.is_empty());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fail_closed_permissions_type_error_other_sections_load_ac153_05() {
    // AC-153-05：permissions 區段型別錯誤 → 該區段 fail-closed；其他區段照常載入
    let content = r#"{
            "model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "k"},
            "permissions": {"deny": "not-a-list"}
        }"#;
    let (report, base) = load_isolated(content);
    assert!(report.settings.permissions_fail_closed, "permissions 型別錯誤 → fail-closed");
    assert_eq!(report.settings.model.name, "example-model", "其他區段照常載入");
    assert!(report.settings.permissions.deny.is_empty());
    assert!(report.settings.permissions.allow.is_empty());
    assert!(
        report.warnings.iter().any(|w| w.contains("permissions")),
        "warnings 應指出 permissions 區段，實際: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn non_permissions_type_error_does_not_fail_closed() {
    // 非 permissions/sandbox 區段型別錯誤：fail_closed 保持 false，permissions 正常生效
    let content = r#"{
            "model": {"name": 123},
            "permissions": {"allow": ["Bash(cargo *)"]}
        }"#;
    let (report, base) = load_isolated(content);
    assert!(!report.settings.permissions_fail_closed);
    assert_eq!(report.settings.permissions.allow, vec!["Bash(cargo *)".to_string()]);
    assert_eq!(report.settings.model.name, "", "model 區段回退預設值");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sandbox_section_type_error_fails_closed() {
    // sandbox 區段型別錯誤同樣觸發 fail-closed（其內容與權限決策相關）
    let content = r#"{"sandbox": {"filesystem": {"denyRead": "not-a-list"}}}"#;
    let (report, base) = load_isolated(content);
    assert!(report.settings.permissions_fail_closed);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sandbox_deny_read_parses_and_defaults_empty() {
    let report_src = r#"{"sandbox": {"filesystem": {"denyRead": ["~/.ssh", "/etc/secrets"]}}}"#;
    let (report, base) = load_isolated(report_src);
    assert!(!report.settings.permissions_fail_closed);
    assert_eq!(
        report.settings.sandbox.filesystem.deny_read,
        vec!["~/.ssh".to_string(), "/etc/secrets".to_string()]
    );
    let _ = std::fs::remove_dir_all(&base);

    let (report2, base2) = load_isolated(r#"{"model": {"name": "m"}}"#);
    assert!(report2.settings.sandbox.filesystem.deny_read.is_empty());
    let _ = std::fs::remove_dir_all(&base2);
}

#[test]
fn ask_rules_are_merged_and_validated() {
    let mut file = make_settings(vec!["Bash(cargo *)"], vec![]);
    file.permissions.ask = vec!["Bash(git push *)".to_string(), "not-a-rule".to_string()];
    let (merged, issues, _policy_warnings) = merge_and_validate(None, Some(("project".to_string(), PathBuf::from("ommd.json"), file, FallbackParse::default())));
    // 有效 ask 規則被保留；無效的被剔除並回報
    assert_eq!(merged.permissions.ask, vec!["Bash(git push *)".to_string()]);
    assert!(issues.iter().any(|i| i.list == crate::permission_rules::RuleList::Ask && i.rule == "not-a-rule"));
}

#[test]
fn fail_closed_parse_failure_yields_no_allow_effect() {
    // 直接驗證 from_file：parse 失敗的 sections 一律回退預設值（無 allow 效果）
    let base = std::env::temp_dir().join(format!("ommd-fromfile-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let file = base.join("bad.json");
    std::fs::write(&file, r#"{"permissions": {"allow": 123}}"#).unwrap();
    let parsed = Settings::from_file(&file).expect("整檔仍是合法 JSON，應走 section 級降級");
    assert!(parsed.fail_closed);
    assert!(parsed.settings.permissions.allow.is_empty());
    assert!(parsed.failures.iter().any(|f| f.starts_with("permissions：")));
    let _ = std::fs::remove_dir_all(&base);
}

// ===== REQ-175：模型選擇治理測試 =====

use crate::model_policy::{filter_fallback_chain, MatchMode, ModelPolicy};

/// 隔離環境載入：可同時提供 managed 層與 file 層；OMMD_MODEL 與
/// ANTHROPIC_DEFAULT_*_MODEL 於 load 期間清除（避免外部環境別名相等污染判定）。
/// 注意：還原後斷言階段看得到外部環境，斷言不得依賴這些變數的值。
fn load_policy_isolated(
    file_content: Option<&str>,
    managed_content: Option<&str>,
) -> (SettingsReport, PathBuf) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!(
        "ommd-policy-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(base.join("home")).unwrap();
    let file = base.join("settings.json");
    if let Some(c) = file_content {
        std::fs::write(&file, c).unwrap();
    }
    let managed_path = base.join("managed.json");
    if let Some(c) = managed_content {
        std::fs::write(&managed_path, c).unwrap();
    }
    let saved: Vec<(&str, Option<String>)> = [
        "HOME",
        "OMMD_SETTINGS_FILE",
        "OMMD_MANAGED_SETTINGS_FILE",
        "OMMD_MODEL",
        "OMMD_DEFAULT_OPUS_MODEL",
        "OMMD_DEFAULT_SONNET_MODEL",
        "OMMD_DEFAULT_HAIKU_MODEL",
        "ANTHROPIC_MODEL",
        "ANTHROPIC_DEFAULT_OPUS_MODEL",
        "ANTHROPIC_DEFAULT_SONNET_MODEL",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL",
        "OMD_SETTINGS_FILE",
        "OMD_MANAGED_SETTINGS_FILE",
    ]
    .iter()
    .map(|k| (*k, env::var(k).ok()))
    .collect();
    unsafe {
        std::env::set_var("HOME", base.join("home"));
        match file_content {
            Some(_) => std::env::set_var("OMMD_SETTINGS_FILE", &file),
            None => std::env::remove_var("OMMD_SETTINGS_FILE"),
        }
        match managed_content {
            Some(_) => std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed_path),
            None => std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE"),
        }
        std::env::remove_var("OMMD_MODEL");
        std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
        std::env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
        std::env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
        std::env::remove_var("ANTHROPIC_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
    }
    let report = Settings::load_with_report(false);
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
    (report, base)
}

/// 以隔離環境呼叫 load_with_report（同時設定 managed 層檔案）。
fn load_isolated_with_managed(content: &str, managed_content: &str) -> (SettingsReport, PathBuf) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (base, file) = isolated_settings_env("load-managed", content);
    let managed_file = base.join("managed-settings.json");
    std::fs::write(&managed_file, managed_content).unwrap();
    let saved: Vec<(&str, Option<String>)> = ["HOME", "OMD_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE"]
        .iter()
        .map(|k| (*k, env::var(k).ok()))
        .collect();
    unsafe {
        std::env::set_var("HOME", base.join("home"));
        std::env::set_var("OMD_SETTINGS_FILE", &file);
        std::env::set_var("OMD_MANAGED_SETTINGS_FILE", &managed_file);
    }
    let report = Settings::load_with_report(false);
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
    (report, base)
}

fn policy(available: Option<Vec<&str>>, denied: &[&str], match_mode: MatchMode, enforce: bool) -> ModelPolicy {
    ModelPolicy {
        available: available.map(|v| v.into_iter().map(str::to_string).collect()),
        denied: denied.iter().map(|s| s.to_string()).collect(),
        match_mode,
        enforce,
    }
}

#[test]
fn req175_prefix_blocks_and_allows_by_version() {
    // FR-175-03／AC-175-06：prefix（預設）
    let p = policy(Some(vec!["claude-opus-5"]), &[], MatchMode::Prefix, false);
    assert!(p.is_allowed("claude-opus-5"));
    assert!(p.is_allowed("claude-opus-5-5"));
    assert!(p.is_allowed("claude-opus-5-20250901"));
    assert!(!p.is_allowed("claude-opus-6"));
    assert!(!p.is_allowed("claude-sonnet-5"));
    assert!(!p.is_allowed("claude-opus-50")); // 無 "-" 分隔不成立
}

#[test]
fn req175_exact_dated_exception_ac175_05() {
    // FR-175-04／AC-175-05：exact 模式
    let p = policy(Some(vec!["claude-opus-5"]), &[], MatchMode::Exact, false);
    assert!(!p.is_allowed("claude-opus-5-5"));
    assert!(p.is_allowed("claude-opus-5"));
    assert!(p.is_allowed("claude-opus-5-20250901")); // dated 例外
    assert!(!p.is_allowed("claude-opus-5-20250901x")); // 非 8 位日期
    assert!(!p.is_allowed("claude-opus-5-2025091")); // 7 位
    let q = policy(Some(vec!["claude-opus-4-5"]), &[], MatchMode::Exact, false);
    assert!(q.is_allowed("claude-opus-4-5"));
    assert!(q.is_allowed("claude-opus-4-5-20251101"));
    assert!(!q.is_allowed("claude-opus-4-6"));
}

#[test]
fn req175_family_alias_both_modes() {
    // FR-175-03(c)／FR-175-04：家族別名放行整個家族（prefix 與 exact 皆然）
    for mode in [MatchMode::Prefix, MatchMode::Exact] {
        let p = policy(Some(vec!["opus"]), &[], mode, false);
        assert!(p.is_allowed("opus"));
        assert!(p.is_allowed("claude-opus-5"));
        assert!(p.is_allowed("claude-opus-5-5"));
        assert!(p.is_allowed("claude-opus-5-20250901"));
        assert!(!p.is_allowed("claude-sonnet-5"));
        assert!(!p.is_allowed("claude-haiku-4-5"));
    }
}

#[test]
fn req175_denied_wins_over_allowed() {
    // FR-175-05／FR-175-06：deny 優先於 allow
    let p = policy(Some(vec!["opus"]), &["claude-opus-5-5"], MatchMode::Prefix, false);
    assert!(!p.is_allowed("claude-opus-5-5"));
    assert!(p.is_allowed("claude-opus-5"));
    // 家族 deny 封鎖整族
    let p2 = policy(Some(vec!["opus"]), &["opus"], MatchMode::Prefix, false);
    assert!(!p2.is_allowed("claude-opus-5-5"));
    // deny「無次版本 ID 封鎖後續次版本」
    let p3 = policy(Some(vec!["claude-opus-5-5"]), &["claude-opus-5"], MatchMode::Prefix, false);
    assert!(!p3.is_allowed("claude-opus-5-5"));
    assert!(!p3.is_allowed("claude-opus-5-0"));
}

#[test]
fn req175_denied_not_in_available_list_still_blocks() {
    // FR-175-05：末端 deny 即使 allow 清單未涵蓋也封鎖（防禦）
    let p = policy(Some(vec!["sonnet"]), &["claude-opus-5-5"], MatchMode::Prefix, false);
    assert!(!p.is_allowed("claude-opus-5-5"));
    assert!(p.is_allowed("claude-sonnet-4-5"));
}

#[test]
fn req175_enforce_reroutes_default_to_first_available() {
    // FR-175-07／OQ-6／AC-175-07 對應：enforce + 清單 → Default 改解析為清單首個未 deny 條目
    // 條目用非別名，避免外部 ANTHROPIC_DEFAULT_*_MODEL 環境變數干擾判定
    let p = policy(Some(vec!["claude-haiku-4-5"]), &[], MatchMode::Prefix, true);
    match p.resolve_default("moda") {
        crate::model_policy::DefaultResolution::Rerouted { from, to } => {
            assert_eq!(from, "moda");
            assert_eq!(to, "claude-haiku-4-5");
        }
        other => panic!("expect Rerouted, got {other:?}"),
    }
    // 首個被 deny → 次個可用（用非別名條目，避免環境變數影響判定）
    let p2 = policy(
        Some(vec!["claude-haiku-4-5", "claude-sonnet-4-5"]),
        &["claude-haiku-4-5"],
        MatchMode::Prefix,
        true,
    );
    match p2.resolve_default("moda") {
        crate::model_policy::DefaultResolution::Rerouted { to, .. } => {
            assert_eq!(to, "claude-sonnet-4-5")
        }
        other => panic!("expect Rerouted, got {other:?}"),
    }
}

#[test]
fn req175_enforce_all_denied_blocks_default() {
    // FR-175-05(d)／FR-175-07：全部被 deny → Blocked（非別名條目）
    let p = policy(Some(vec!["claude-haiku-4-5"]), &["claude-haiku-4-5"], MatchMode::Prefix, true);
    assert_eq!(
        p.resolve_default("moda"),
        crate::model_policy::DefaultResolution::Blocked
    );
}

#[test]
fn req175_enforce_false_keeps_default() {
    // FR-175-07／FR-175-14：enforce=false 且 Default 未被 deny → 原樣
    let p = policy(Some(vec!["sonnet"]), &[], MatchMode::Prefix, false);
    assert_eq!(
        p.resolve_default("opus-something"),
        crate::model_policy::DefaultResolution::Unchanged
    );
}

#[test]
fn req175_denied_default_blocked_even_without_enforce() {
    // FR-175-05(d)／OQ-5 fail-closed：Default 被 deny → Blocked，即使 enforce=false
    let p = policy(None, &["moda"], MatchMode::Prefix, false);
    assert_eq!(
        p.resolve_default("moda"),
        crate::model_policy::DefaultResolution::Blocked
    );
}

#[test]
fn req175_fallback_chain_filtering() {
    // FR-175-10：剔除清單外／被 deny 條目，回傳剩餘與剔除數
    let p = policy(Some(vec!["a", "b"]), &[], MatchMode::Prefix, false);
    let (kept, removed) = filter_fallback_chain(
        &["a".to_string(), "b".to_string(), "c".to_string()],
        &p,
    );
    assert_eq!(kept, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(removed, 1);
    let (kept, removed) = filter_fallback_chain(&["x".to_string()], &p);
    assert!(kept.is_empty());
    assert_eq!(removed, 1);
    let denied = policy(Some(vec!["a", "b"]), &["a"], MatchMode::Prefix, false);
    let (kept, removed) =
        filter_fallback_chain(&["a".to_string(), "b".to_string()], &denied);
    assert_eq!(kept, vec!["b".to_string()]);
    assert_eq!(removed, 1);
}

#[test]
fn req175_file_denied_models_ignored_with_warning() {
    // AC-175-04／FR-175-02：file 層 deniedModels 忽略＋恰一條警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
        None,
    );
    assert!(report.settings.model_policy.denied.is_empty());
    let hits: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.contains("deniedModels"))
        .collect();
    assert_eq!(hits.len(), 1, "應恰一條 deniedModels 警告，實際: {:?}", report.warnings);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_managed_denied_applies_and_file_ignored() {
    // FR-175-02：managed deniedModels 生效；file 同名鍵忽略＋警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"deniedModels": ["claude-sonnet-5"]}"#),
        Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
    );
    assert_eq!(report.settings.model_policy.denied, vec!["claude-opus-5-5".to_string()]);
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("deniedModels") && w.contains("忽略")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_managed_denied_overrides_file_available() {
    // AC-175-03：managed deniedModels 勝出；file availableModels 仍生效（兩鍵不互斥），deny 勝出
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["opus"]}"#),
        Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
    );
    assert!(!report.settings.model_allowed("claude-opus-5-5"));
    assert!(report.settings.model_allowed("claude-opus-5"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_file_available_match_ignored_with_warning() {
    // FR-175-02：availableModelsMatch 僅 managed 生效；file 出現 → 忽略＋警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModelsMatch": "exact", "availableModels": ["claude-opus-5"]}"#),
        None,
    );
    assert_eq!(report.settings.model_policy.match_mode, MatchMode::Prefix);
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("availableModelsMatch") && w.contains("忽略")));
    assert!(report.settings.model_allowed("claude-opus-5-5"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_exact_mode_from_managed() {
    // AC-175-05（經 managed 層頒布 exact）
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["claude-opus-5"]}"#),
        Some(r#"{"availableModelsMatch": "exact"}"#),
    );
    assert_eq!(report.settings.model_policy.match_mode, MatchMode::Exact);
    assert!(!report.settings.model_allowed("claude-opus-5-5"));
    assert!(report.settings.model_allowed("claude-opus-5-20250901"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_exact_mode_invalid_value_falls_back_to_prefix() {
    // AC-175-14：availableModelsMatch: "bogus" → prefix＋警告
    let (report, base) = load_policy_isolated(
        None,
        Some(r#"{"availableModelsMatch": "bogus"}"#),
    );
    assert_eq!(report.settings.model_policy.match_mode, MatchMode::Prefix);
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("bogus") && w.contains("prefix")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_enforce_managed_beats_file() {
    // AC-175-08／FR-175-02：managed enforce=true 勝過 file enforce=false＋警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": false}"#),
        Some(r#"{"enforceAvailableModels": true}"#),
    );
    assert!(report.settings.model_policy.enforce);
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("enforceAvailableModels") && w.contains("忽略")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_enforce_from_file_when_no_managed() {
    // FR-175-02：無 managed 層時讀 file
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true}"#),
        None,
    );
    assert!(report.settings.model_policy.enforce);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_available_models_managed_wins_over_file() {
    // FR-175-02：managed availableModels 勝出；file 同鍵忽略＋警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["sonnet"]}"#),
        Some(r#"{"availableModels": ["haiku"]}"#),
    );
    assert_eq!(
        report.settings.model_policy.available.as_deref(),
        Some(&["haiku".to_string()][..])
    );
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("availableModels") && w.contains("忽略")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_empty_available_array_treated_as_unset() {
    // AC-175-09／OQ-2：[] 視同未設＋恰一條警告
    let (report, base) = load_policy_isolated(Some(r#"{"availableModels": []}"#), None);
    assert!(report.settings.model_policy.available.is_none());
    let hits: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.contains("availableModels"))
        .collect();
    assert_eq!(hits.len(), 1, "實際: {:?}", report.warnings);
    // 未設清單：任意模型可用
    assert!(report.settings.model_allowed("claude-opus-5-5"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_wrong_type_available_models_no_panic() {
    // AC-175-13／FR-175-15：型別錯誤視同未設＋警告，不 panic
    let (report, base) = load_policy_isolated(Some(r#"{"availableModels": "sonnet"}"#), None);
    assert!(report.settings.model_policy.available.is_none());
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("availableModels") && w.contains("型別")));
    assert!(report.settings.model_allowed("anything-goes"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_wrong_type_bool_and_array_handled() {
    // FR-175-15：enforce 型別錯 → false＋警告；deniedModels 型別錯 → 視同未設＋警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": "yes", "deniedModels": "not-an-array"}"#),
        None,
    );
    assert!(!report.settings.model_policy.enforce);
    assert!(report.settings.model_policy.denied.is_empty());
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("enforceAvailableModels")));
    assert!(report.warnings.iter().any(|w| w.contains("deniedModels")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_enforce_reroutes_default_and_warns() {
    // AC-175-07／FR-175-07：enforce=true＋清單＋Default 不在清單 → 改解析為首個可用條目＋一條警告
    // 條目用非別名避免外部 ANTHROPIC_DEFAULT_*_MODEL 環境變數干擾判定
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true, "availableModels": ["claude-haiku-4-5"]}"#),
        None,
    );
    assert_eq!(report.settings.model_name(), "claude-haiku-4-5");
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("enforceAvailableModels") && w.contains("moda") && w.contains("claude-haiku-4-5")));
    assert!(report.settings.startup_model_error().is_none());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_enforce_all_denied_blocks_startup() {
    // AC-175-15／FR-175-05(d)／FR-175-07：清單全部被 deny → 啟動失敗訊息（含清單與被 deny 者）
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true, "availableModels": ["haiku"]}"#),
        Some(r#"{"deniedModels": ["haiku"]}"#),
    );
    let err = report
        .settings
        .startup_model_error()
        .expect("應回傳啟動錯誤");
    assert!(err.contains("haiku"), "錯誤訊息應含清單內容：{err}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_model_name_path_rejected() {
    // FR-175-08(a)：settings model.name 不合規 → startup_model_error 回傳 Some
    // 用非別名 model 值，避免外部 ANTHROPIC_DEFAULT_*_MODEL 干擾解析
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["claude-sonnet-4-5"], "model": "claude-opus-5-5"}"#),
        None,
    );
    let err = report
        .settings
        .startup_model_error()
        .expect("model.name 不合規應回傳啟動錯誤");
    assert!(err.contains("claude-sonnet-4-5"), "錯誤訊息應列出允許清單：{err}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_compliant_model_name_ok() {
    // 用非別名 model 值，避免外部 ANTHROPIC_DEFAULT_*_MODEL 干擾解析
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["claude-sonnet-4-5"], "model": "claude-sonnet-4-5"}"#),
        None,
    );
    assert!(report.settings.startup_model_error().is_none());
    assert_eq!(report.settings.model_name(), "claude-sonnet-4-5");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_no_keys_is_fail_open_and_silent() {
    // FR-175-14／AC-175-12（行為面）：未設任何鍵 → 無 policy 警告、全部可用
    let (report, base) = load_policy_isolated(Some(r#"{"model": "some-model"}"#), None);
    assert!(report.settings.model_allowed("anything-at-all"));
    assert!(report.settings.startup_model_error().is_none());
    assert!(!report
        .warnings
        .iter()
        .any(|w| w.contains("availableModels") || w.contains("deniedModels") || w.contains("enforceAvailableModels")));
    assert_eq!(report.settings.model_name(), "some-model");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_reject_message_contains_lists() {
    // FR-175-08／NFR-175-03：拒絕訊息含允許清單與被 deny 者，單行、無機密
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["sonnet"]}"#),
        Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
    );
    let msg = report
        .settings
        .model_reject_message("claude-opus-5-5")
        .expect("deny 命中應回訊息");
    assert!(msg.contains("sonnet"));
    assert!(msg.contains("claude-opus-5-5"));
    assert!(!msg.contains('\n'), "警告/錯誤訊息必須單行");
    // 清單內的模型不拒絕；清單外的模型拒絕（FR-175-08 的兩條路徑）
    assert!(report.settings.model_reject_message("sonnet").is_none());
    assert!(report.settings.model_reject_message("claude-opus-5").is_some());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn req175_reserved_entries_in_available_list_filtered() {
    // FR-175-04：availableModels 中保留字一律忽略（含過濾後為空 → 視同未設）
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["default", "sonnet"]}"#),
        Some(r#"{"deniedModels": ["opusplan"]}"#),
    );
    assert_eq!(
        report.settings.model_policy.available.as_deref(),
        Some(&["sonnet".to_string()][..])
    );
    assert!(report.settings.model_policy.denied.is_empty());
    assert!(report.settings.model_allowed("sonnet"));
    assert!(!report.settings.model_allowed("default"));
    assert!(report.warnings.iter().any(|w| w.contains("default") && w.contains("保留字")));
    assert!(report.warnings.iter().any(|w| w.contains("opusplan")));
    let _ = std::fs::remove_dir_all(&base);

    let (report2, base2) = load_policy_isolated(Some(r#"{"availableModels": ["default"]}"#), None);
    assert!(report2.settings.model_policy.available.is_none());
    assert!(report2.settings.model_allowed("anything"));
    let _ = std::fs::remove_dir_all(&base2);
}
#[test]
fn fallback_model_non_array_is_unset_with_warning() {
    let (report, base) = load_isolated(r#"{"fallbackModel": "gpt-4"}"#);
    assert!(report.settings.fallback_model.is_none());
    assert!(
        report.warnings.iter().any(|w| w.contains("fallbackModel ignored: expected array of strings")),
        "warnings: {:?}",
        report.warnings
    );
    assert!(report.warning_lines().iter().any(|l| l == "warning: fallbackModel ignored: expected array of strings"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_invalid_entries_dropped_with_warnings() {
    let (report, base) = load_isolated(r#"{"fallbackModel": ["a", 1, "", "b"]}"#);
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["a".to_string(), "b".to_string()][..])
    );
    assert!(report.warnings.iter().any(|w| w.contains("non-string")), "warnings: {:?}", report.warnings);
    assert!(report.warnings.iter().any(|w| w.contains("empty string")), "warnings: {:?}", report.warnings);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_dedup_and_cap_at_three() {
    let (report, base) = load_isolated(r#"{"fallbackModel": ["a", "a", "b", "c", "d"]}"#);
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
    );
    assert!(report.warnings.iter().any(|w| w.contains("1 entries ignored (max 3)")), "warnings: {:?}", report.warnings);
    // 全重複：無條目被截斷，不得出現 cap 警告
    let (report2, base2) = load_isolated(r#"{"fallbackModel": ["x", "x", "x", "x"]}"#);
    assert_eq!(
        report2.settings.fallback_model.as_deref(),
        Some(&["x".to_string()][..])
    );
    assert!(report2.warnings.iter().all(|w| !w.contains("entries ignored")));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&base2);
}

#[test]
fn fallback_model_all_invalid_is_unset() {
    let (report, base) = load_isolated(r#"{"fallbackModel": [1, "", false]}"#);
    assert!(report.settings.fallback_model.is_none());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_empty_array_is_unset() {
    let (report, base) = load_isolated(r#"{"fallbackModel": []}"#);
    assert!(report.settings.fallback_model.is_none());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_default_expands_to_model_name() {
    let (report, base) = load_isolated(r#"{"model": {"name": "primary-x", "endpoint": "http://localhost:1", "api_key": "test-key"}, "fallbackModel": ["default", "other"]}"#);
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["primary-x".to_string(), "other".to_string()][..])
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_managed_wins_wholesale() {
    let (report, base) = load_isolated_with_managed(
        r#"{"fallbackModel": ["file-a", "file-b"]}"#,
        r#"{"fallbackModel": ["managed-a"]}"#,
    );
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["managed-a".to_string()][..])
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_file_applies_when_managed_lacks_key() {
    let (report, base) = load_isolated_with_managed(
        r#"{"fallbackModel": ["file-a"]}"#,
        r#"{"model": {"name": "managed-model"}}"#,
    );
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["file-a".to_string()][..])
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_managed_invalid_falls_back_to_file() {
    // managed 鍵存在但非陣列＝視為未設（FR-174-01 非陣列視為未設），file 層生效
    let (report, base) = load_isolated_with_managed(
        r#"{"fallbackModel": ["file-a"]}"#,
        r#"{"fallbackModel": 42}"#,
    );
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["file-a".to_string()][..])
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fallback_model_managed_empty_chain_falls_back_to_file() {
    // managed 全無效（＝未設）時 file 層生效
    let (report, base) = load_isolated_with_managed(
        r#"{"fallbackModel": ["file-a"]}"#,
        r#"{"fallbackModel": [1, ""]}"#,
    );
    assert_eq!(
        report.settings.fallback_model.as_deref(),
        Some(&["file-a".to_string()][..])
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn parse_fallback_model_flag_trims_dedups_caps_and_expands() {
    let (chain, warnings) = parse_fallback_model_flag(" a , b ,,c ", "prim", &ModelPolicy::default());
    assert_eq!(
        chain.as_deref(),
        Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
    );
    assert!(warnings.iter().any(|w| w.contains("empty string")));

    let (chain2, w2) = parse_fallback_model_flag("default", "prim", &ModelPolicy::default());
    assert_eq!(chain2.as_deref(), Some(&["prim".to_string()][..]));
    assert!(w2.is_empty());

    let (chain3, _) = parse_fallback_model_flag(" , ", "prim", &ModelPolicy::default());
    assert!(chain3.is_none());

    let (chain4, w4) = parse_fallback_model_flag("a,a,b,c,d", "prim", &ModelPolicy::default());
    assert_eq!(
        chain4.as_deref(),
        Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
    );
    assert!(w4.iter().any(|w| w.contains("1 entries ignored (max 3)")));
}
