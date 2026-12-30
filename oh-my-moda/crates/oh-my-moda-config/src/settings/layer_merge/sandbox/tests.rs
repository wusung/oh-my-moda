//! SA-317／FR-073-09：managed 逐鍵合併（L3～L5）與專案層鎖定。
//! 測試走 `merge_candidates` 與 `overlay_managed` 的真實路徑；候選層為高→低順序。
use super::super::{merge_candidates, overlay_managed};
use crate::settings::hook_policy::HookLayers;
use crate::settings::{Settings, SandboxSettings};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// 合併候選層（高→低）與可選的 managed 層，回傳合併後的 `Settings`。
fn merged(managed: Option<Value>, layers: &[(&str, Value)]) -> Settings {
    let dir = tempfile::tempdir().unwrap();
    let candidates: Vec<(String, PathBuf)> = layers
        .iter()
        .map(|(layer, v)| {
            let path = dir.path().join(format!("{layer}.json"));
            std::fs::write(&path, v.to_string()).unwrap();
            (layer.to_string(), path)
        })
        .collect();
    let managed = managed.map(|v| Settings::from_obj(v.as_object().unwrap().clone(), Path::new("managed.json"), "managed").settings);
    let (mut warnings, mut sources, mut hooks) = (Vec::new(), Vec::new(), HookLayers::default());
    let (file, _, _) = merge_candidates(candidates, managed.as_ref(), false, true, &mut warnings, &mut sources, &mut hooks);
    let file = file.expect("至少一層").2;
    match managed {
        Some(m) => overlay_managed(&file, &m),
        None => file,
    }
}

fn sandbox(managed: Option<Value>, layers: &[(&str, Value)]) -> SandboxSettings {
    merged(managed, layers).sandbox
}

#[test]
fn network_denied_domains_union_across_layers() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"network": {"deniedDomains": ["a.test"]}}})), ("user", json!({"sandbox": {"network": {"deniedDomains": ["b.test"]}}}))]);
    assert_eq!(s.network.denied_domains.len(), 2, "{:?}", s.network.denied_domains);
    assert!(s.network.denied_domains.contains(&"a.test".to_string()));
    assert!(s.network.denied_domains.contains(&"b.test".to_string()));
}

#[test]
fn project_strict_allowlist_is_ignored_and_project_allowed_domains_stay() {
    // 專案層的 strictAllowlist 不生效；沒有使用者層的 true，專案層的 allowedDomains 照常。
    let s = sandbox(None, &[("project", json!({"sandbox": {"network": {"strictAllowlist": true, "allowedDomains": ["p.test"]}}}))]);
    assert!(!s.trusted.strict_allowlist);
    assert_eq!(s.network.allowed_domains, vec!["p.test".to_string()]);
}

#[test]
fn user_strict_allowlist_drops_project_allowed_domains_only() {
    let s = sandbox(
        None,
        &[
            ("project", json!({"sandbox": {"network": {"allowedDomains": ["p.test"]}}})),
            ("user", json!({"sandbox": {"network": {"strictAllowlist": true, "allowedDomains": ["u.test"]}}})),
        ],
    );
    assert!(s.trusted.strict_allowlist);
    assert_eq!(s.network.allowed_domains, vec!["u.test".to_string()]);
}

#[test]
fn managed_only_drops_user_and_project_allowed_domains_keeps_managed() {
    let s = sandbox(
        Some(json!({"sandbox": {"network": {"allowManagedDomainsOnly": true, "allowedDomains": ["m.test"]}}})),
        &[
            ("project", json!({"sandbox": {"network": {"allowedDomains": ["p.test"]}}})),
            ("user", json!({"sandbox": {"network": {"allowedDomains": ["u.test"]}}})),
        ],
    );
    assert!(s.trusted.managed_domains_only);
    assert_eq!(s.network.allowed_domains, vec!["m.test".to_string()]);
}

#[test]
fn locked_project_allow_all_unix_sockets_is_stripped() {
    // FR-073-09 鎖定：--settings 寫 enabled: true 與 allowUnsandboxedCommands: false，專案層的 allowAllUnixSockets 無效。
    let s = sandbox(
        None,
        &[
            ("project", json!({"sandbox": {"network": {"allowAllUnixSockets": true}}})),
            ("custom", json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}})),
        ],
    );
    assert!(s.enabled);
    assert!(!s.network.allow_all_unix_sockets);
}

#[test]
fn project_strict_false_does_not_cancel_user_strict_true() {
    let s = sandbox(
        None,
        &[
            ("project", json!({"sandbox": {"network": {"strictAllowlist": false}}})),
            ("user", json!({"sandbox": {"network": {"strictAllowlist": true}}})),
        ],
    );
    assert!(s.trusted.strict_allowlist);
}

#[test]
fn project_allow_all_unix_sockets_true_is_kept_without_lock() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"network": {"allowAllUnixSockets": true}}}))]);
    assert!(s.network.allow_all_unix_sockets);
}

#[test]
fn managed_false_fail_if_unavailable_overrides_user_true() {
    // L3：單一值，managed 明寫 false 必須覆寫使用者的 true。
    let s = sandbox(Some(json!({"sandbox": {"failIfUnavailable": false}})), &[("user", json!({"sandbox": {"failIfUnavailable": true}}))]);
    assert!(!s.fail_if_unavailable);
}

#[test]
fn managed_enabled_true_keeps_user_deny_read() {
    // 缺陷情境：managed 寫 enabled 時，使用者的 denyRead 不得消失。
    let user = json!({"sandbox": {"enabled": false, "filesystem": {"denyRead": ["/secret"]}}});
    let s = sandbox(Some(json!({"sandbox": {"enabled": true}})), &[("user", user)]);
    assert!(s.enabled);
    assert_eq!(s.filesystem.deny_read, vec!["/secret".to_string()]);
}

#[test]
fn managed_allow_unsandboxed_false_does_not_disable_user_sandbox() {
    // 缺陷情境：managed 只寫 allowUnsandboxedCommands: false 時，沙箱不得因此停用。
    let user = json!({"sandbox": {"enabled": true, "filesystem": {"denyRead": ["/secret"]}}});
    let s = sandbox(Some(json!({"sandbox": {"allowUnsandboxedCommands": false}})), &[("user", user)]);
    assert!(s.enabled);
    assert!(!s.allow_unsandboxed_commands);
    assert_eq!(s.filesystem.deny_read, vec!["/secret".to_string()]);
}

#[test]
fn managed_empty_array_does_not_clear_user_list() {
    let user = json!({"sandbox": {"filesystem": {"denyRead": ["/secret"]}, "excludedCommands": ["ls"]}});
    let managed = json!({"sandbox": {"filesystem": {"denyRead": []}, "excludedCommands": []}});
    let s = sandbox(Some(managed), &[("user", user)]);
    assert_eq!(s.filesystem.deny_read, vec!["/secret".to_string()]);
    assert_eq!(s.excluded_commands, vec!["ls".to_string()]);
}

#[test]
fn managed_list_merges_and_dedupes_across_layers() {
    let user = json!({"sandbox": {"excludedCommands": ["touch *", "ls"]}});
    let managed = json!({"sandbox": {"excludedCommands": ["mkdir *", "touch *"]}});
    let s = sandbox(Some(managed), &[("user", user)]);
    assert_eq!(s.excluded_commands, vec!["touch *".to_string(), "ls".to_string(), "mkdir *".to_string()]);
}

#[test]
fn managed_snake_case_keys_match_camel_case() {
    // L4：仍受支援的蛇形鍵名，結果與 camelCase 相同。
    let user = json!({"sandbox": {"failIfUnavailable": true, "allowUnsandboxedCommands": true}});
    let snake = sandbox(Some(json!({"sandbox": {"fail_if_unavailable": false, "allow_unsandboxed_commands": false}})), &[("user", user.clone())]);
    let camel = sandbox(Some(json!({"sandbox": {"failIfUnavailable": false, "allowUnsandboxedCommands": false}})), &[("user", user)]);
    assert_eq!(snake, camel);
    assert!(!snake.fail_if_unavailable);
    assert!(!snake.allow_unsandboxed_commands);
}

#[test]
fn managed_without_sandbox_keeps_user_sandbox() {
    // L5：managed 完全沒有 sandbox 時，結果與修改前相同（沿用使用者層）。
    let user = json!({"sandbox": {"enabled": true, "filesystem": {"denyRead": ["/secret"]}}});
    let s = sandbox(Some(json!({"outputStyle": "x"})), &[("user", user.clone())]);
    let plain = sandbox(None, &[("user", user)]);
    assert_eq!(s, plain);
}

const PROJECT_LOOSENS: &str = r#"{"sandbox": {"enabled": false, "excludedCommands": ["touch *"], "filesystem": {"allowWrite": ["/x"], "denyRead": ["/p"]}, "network": {"allowedDomains": ["a.test"]}}, "permissions": {"allow": ["WebFetch(domain:a.test)", "Bash(ls *)"]}}"#;

#[test]
fn lock_ignores_project_loosening_and_keeps_project_deny_read() {
    // FR-073-09：使用者 enabled、--settings 寫 allowUnsandboxedCommands: false → 鎖定。
    let custom = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    let user = json!({"sandbox": {"enabled": true, "filesystem": {"denyRead": ["/secret"]}}});
    let project: Value = serde_json::from_str(PROJECT_LOOSENS).unwrap();
    let s = merged(None, &[("custom", custom), ("project", project), ("user", user)]);
    assert!(s.sandbox.enabled);
    assert!(s.sandbox.excluded_commands.is_empty());
    assert!(s.sandbox.filesystem.allow_write.is_empty());
    assert!(s.sandbox.network.allowed_domains.is_empty());
    assert_eq!(s.sandbox.filesystem.deny_read, vec!["/secret".to_string(), "/p".to_string()]);
    // FR-073-03：鎖定時專案層的 WebFetch(domain:…) allow 不得作用於沙箱網域（network_allow 不含該網域）。
    assert!(!s.sandbox.trusted.network_allow.contains(&"a.test".to_string()));
    // 規則本身保留在 permissions.allow，不會被整條刪除（WebFetch 工具允許仍有效）。
    assert!(s.permissions.allow.iter().any(|r| r == "WebFetch(domain:a.test)"));
    assert!(s.permissions.allow.iter().any(|r| r == "Bash(ls *)"));
}

#[test]
fn lock_from_managed_ignores_project_loosening() {
    let managed = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    let user = json!({"sandbox": {"enabled": true}});
    let project: Value = serde_json::from_str(PROJECT_LOOSENS).unwrap();
    let s = sandbox(Some(managed), &[("project", project), ("user", user)]);
    assert!(s.enabled);
    assert!(s.excluded_commands.is_empty());
}

#[test]
fn user_only_false_does_not_lock_project_loosening() {
    // 只寫在使用者設定檔的 false 不鎖定，專案層放寬照常生效。
    let user = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    let project = json!({"sandbox": {"enabled": false}});
    let s = sandbox(None, &[("project", project), ("user", user)]);
    assert!(!s.enabled);
}

#[test]
fn managed_true_overrides_custom_false_so_no_lock() {
    // managed 設 true 時，--settings 的 false 無效，因此不鎖定。
    let managed = json!({"sandbox": {"allowUnsandboxedCommands": true}});
    let custom = json!({"sandbox": {"allowUnsandboxedCommands": false}});
    let user = json!({"sandbox": {"enabled": true}});
    let project = json!({"sandbox": {"enabled": false}});
    let s = sandbox(Some(managed), &[("custom", custom), ("project", project), ("user", user)]);
    assert!(!s.enabled);
}

#[test]
fn lock_is_not_active_when_sandbox_disabled() {
    // 有效的 enabled 為 false 時不構成鎖定，專案層的排除項目照常生效。
    let custom = json!({"sandbox": {"enabled": false, "allowUnsandboxedCommands": false}});
    let project = json!({"sandbox": {"excludedCommands": ["touch *"]}});
    let s = sandbox(None, &[("custom", custom), ("project", project)]);
    assert_eq!(s.excluded_commands, vec!["touch *".to_string()]);
}

#[test]
fn allow_read_unions_across_layers() {
    // SA-340：filesystem.allowRead 各層聯集（deep_merge 串接去重）。
    let user = json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"]}}});
    let project = json!({"sandbox": {"filesystem": {"allowRead": ["~/.gnupg"]}}});
    let s = sandbox(None, &[("project", project), ("user", user)]);
    assert_eq!(s.filesystem.allow_read, ["~/.aws", "~/.gnupg"]);
}

#[test]
fn project_preset_is_ignored_and_user_preset_is_trusted() {
    // SA-340：專案層的 credentials.preset 一律忽略；使用者層的值進入信任清單。
    let user = json!({"sandbox": {"credentials": {"preset": "none"}}});
    let project = json!({"sandbox": {"credentials": {"preset": "standard"}}});
    let s = sandbox(None, &[("project", project), ("user", user)]);
    assert_eq!(s.credentials.preset, Some(crate::settings::sandbox::CredentialsPreset::Off));
    assert_eq!(s.trusted.preset, Some(crate::settings::sandbox::CredentialsPreset::Off));
}

#[test]
fn project_allow_read_is_not_trusted_but_user_allow_read_is() {
    // SA-340：信任清單只收使用者層與 --settings；專案層的 allowRead 不進入。
    let user = json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"], "allowWrite": ["~/.aws"]}}});
    let project = json!({"sandbox": {"filesystem": {"allowRead": ["~/.gnupg"], "allowWrite": ["~/.gnupg"]}}});
    let s = sandbox(None, &[("project", project), ("user", user)]);
    assert_eq!(s.trusted.allow_read, ["~/.aws"]);
    assert_eq!(s.trusted.allow_write, ["~/.aws"]);
}

#[test]
fn lock_strips_project_allow_read() {
    // SA-340：FR-073-09 鎖定時專案層的 allowRead 一併移除。
    let custom = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    let project = json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"]}}});
    let s = sandbox(None, &[("custom", custom), ("project", project)]);
    assert!(s.filesystem.allow_read.is_empty());
    assert!(s.trusted.allow_read.is_empty());
}

#[test]
fn managed_only_fills_trusted_from_managed() {
    // SA-340：只有 managed 層時，信任清單也由 managed 自己填入。
    use crate::settings::sandbox::CredentialsPreset;
    let obj = json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"]}, "credentials": {"preset": "none"}}});
    let managed = Settings::from_obj(obj.as_object().unwrap().clone(), Path::new("managed.json"), "managed").settings;
    let s = super::super::managed_only(&managed);
    assert_eq!(s.sandbox.trusted.allow_read, ["~/.aws"]);
    assert_eq!(s.sandbox.trusted.preset, Some(CredentialsPreset::Off));
}

#[test]
fn invalid_preset_does_not_disable_sandbox() {
    // SA-340：preset 型別錯誤或值無效時，整段 sandbox 仍生效，視為 standard。
    use crate::settings::sandbox::CredentialsPreset;
    for bad in [json!(5), json!("x"), json!(["none"])] {
        let user = json!({"sandbox": {"enabled": true, "credentials": {"preset": bad}}});
        let s = sandbox(None, &[("user", user)]);
        assert!(s.enabled, "preset={bad}");
        assert_eq!(s.trusted.preset, Some(CredentialsPreset::Invalid), "preset={bad}");
    }
}

#[test]
fn project_only_preset_is_not_trusted() {
    // SA-340：只有專案層寫 preset 時，既不生效也不進信任清單。
    let project = json!({"sandbox": {"credentials": {"preset": "none"}}});
    let s = sandbox(None, &[("project", project)]);
    assert_eq!(s.credentials.preset, None);
    assert_eq!(s.trusted.preset, None);
}

#[test]
fn failed_sandbox_section_contributes_no_trust() {
    // SA-340：同段另一鍵型別錯誤、整段解析失敗時，allowRead 不進信任清單。
    let user = json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"]}, "excludedCommands": 5}});
    let s = sandbox(None, &[("user", user)]);
    assert!(s.trusted.allow_read.is_empty());
}

/// SA-336：各層都寫同一組規則，網域以層名區分。
fn network_rules(layer: &str) -> Value {
    json!({"permissions": {
        "allow": [format!("SandboxNetworkAccess(domain:{layer}.test:443)"), format!("WebFetch(domain:*.{layer}.test)"), "WebFetch", "Bash(ls *)"],
        "deny": [format!("WebFetch(domain:deny-{layer}.test)")],
    }})
}

fn with_sandbox(mut layer: Value, sandbox: Value) -> Value {
    layer["sandbox"] = sandbox;
    layer
}

fn allowed_by(layers: &[&str]) -> Vec<String> {
    layers.iter().flat_map(|l| [format!("{l}.test:443"), format!("*.{l}.test")]).collect()
}

#[test]
fn network_rules_are_collected_from_every_layer() {
    // 沒有 `sandbox` 區段也要收集。
    let s = sandbox(Some(network_rules("managed")), &[("project", network_rules("project")), ("user", network_rules("user"))]);
    assert_eq!(s.trusted.network_allow, allowed_by(&["user", "project", "managed"]));
    assert_eq!(s.trusted.network_deny, ["deny-user.test", "deny-project.test", "deny-managed.test"]);
}

#[test]
fn network_allow_rules_respect_the_allowlist_policy() {
    let layers = |custom: Value| [("custom", with_sandbox(network_rules("custom"), custom)), ("project", network_rules("project")), ("user", network_rules("user"))];
    let strict = json!({"network": {"strictAllowlist": true}});
    let lock = json!({"enabled": true, "allowUnsandboxedCommands": false});
    let managed_only = with_sandbox(network_rules("managed"), json!({"network": {"allowManagedDomainsOnly": true}}));
    for (name, s, want) in [
        ("對照組", sandbox(None, &layers(json!({}))), allowed_by(&["user", "project", "custom"])),
        ("strictAllowlist", sandbox(None, &layers(strict)), allowed_by(&["user", "custom"])),
        ("鎖定", sandbox(None, &layers(lock)), allowed_by(&["user", "custom"])),
        ("allowManagedDomainsOnly", sandbox(Some(managed_only), &layers(json!({}))), allowed_by(&["managed"])),
    ] {
        assert_eq!(s.trusted.network_allow, want, "{name}");
        for layer in ["user", "project", "custom"] {
            assert!(s.trusted.network_deny.contains(&format!("deny-{layer}.test")), "{name}：deny 不受限制");
        }
    }
}

#[test]
fn managed_alone_supplies_network_rules_and_flags() {
    let obj = with_sandbox(network_rules("managed"), json!({"network": {"strictAllowlist": true, "allowManagedDomainsOnly": true}}));
    let managed = Settings::from_obj(obj.as_object().unwrap().clone(), Path::new("managed.json"), "managed").settings;
    let trusted = super::super::managed_only(&managed).sandbox.trusted;
    assert_eq!((trusted.network_allow, trusted.network_deny), (allowed_by(&["managed"]), vec!["deny-managed.test".to_string()]));
    assert!(trusted.strict_allowlist && trusted.managed_domains_only);
}

#[test]
fn only_valid_domain_rules_are_collected() {
    let rules = [
        " WebFetch(domain:Bücher.example) ",
        "WebFetch(domain:*)",
        "SandboxNetworkAccess(domain:[::1])",
        // 以下不收集：無效，或不是網域規則。
        "WebFetch(domain:port.test:443)",
        "SandboxNetworkAccess(domain:path.test/x)",
        "SandboxNetworkAccess(plain.test)",
        "Bash(domain:bash.test)",
    ];
    let s = sandbox(None, &[("user", json!({"permissions": {"deny": rules}}))]);
    assert_eq!(s.trusted.network_deny, ["xn--bcher-kva.example", "*", "[::1]"]);
    assert!(s.trusted.network_allow.is_empty());
}

#[test]
fn unsandboxed_defaults_to_true_when_not_written() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"enabled": true}})), ("user", json!({"sandbox": {"enabled": true}}))]);
    assert!(s.allow_unsandboxed_commands);
}

#[test]
fn user_false_strips_project_true() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"allowUnsandboxedCommands": true}})), ("user", json!({"sandbox": {"allowUnsandboxedCommands": false}}))]);
    assert!(!s.allow_unsandboxed_commands);
}

#[test]
fn custom_false_strips_project_true() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"allowUnsandboxedCommands": true}})), ("custom", json!({"sandbox": {"allowUnsandboxedCommands": false}}))]);
    assert!(!s.allow_unsandboxed_commands);
}

#[test]
fn project_false_is_kept() {
    let s = sandbox(None, &[("project", json!({"sandbox": {"allowUnsandboxedCommands": false}})), ("user", json!({"sandbox": {}}))]);
    assert!(!s.allow_unsandboxed_commands);
}

#[test]
fn managed_false_overrides_user_true() {
    let s = sandbox(Some(json!({"sandbox": {"allowUnsandboxedCommands": false}})), &[("user", json!({"sandbox": {"allowUnsandboxedCommands": true}}))]);
    assert!(!s.allow_unsandboxed_commands);
}

#[test]
fn project_local_true_wins_over_project_shared_false() {
    // 候選層為高→低；層名就是檔名，不可重複。使用者沒寫 `false`，所以 local 的 `true` 有效。
    let (local, project) = (json!({"sandbox": {"allowUnsandboxedCommands": true}}), json!({"sandbox": {"allowUnsandboxedCommands": false}}));
    assert!(sandbox(None, &[("local", local.clone()), ("project", project.clone())]).allow_unsandboxed_commands);
    // 對照：使用者寫 `false` 時，local 的 `true` 也會移除。
    let user = json!({"sandbox": {"allowUnsandboxedCommands": false}});
    assert!(!sandbox(None, &[("local", local), ("project", project), ("user", user)]).allow_unsandboxed_commands);
}
