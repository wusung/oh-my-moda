use super::*;
use crate::settings::layer_merge::{merge_paths, overlay_managed};
use crate::settings::{HookCommand, Settings};
use serde_json::json;
use std::path::Path;

fn parse(v: Value) -> (HttpHookLimits, Vec<String>) {
    let mut failures = Vec::new();
    (HttpHookLimits::parse(v.as_object().unwrap(), &mut failures), failures)
}

fn list(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| s.to_string()).collect())
}

#[test]
fn handler_fields_load() {
    let hook: HookCommand = serde_json::from_value(json!({
        "type": "http", "url": "http://h/", "headers": {"A": "$B"}, "allowedEnvVars": ["B"], "timeout": 3, "onFailure": "block"
    }))
    .unwrap();
    assert_eq!(hook.http.url, "http://h/");
    assert_eq!(hook.http.headers["A"], "$B");
    assert_eq!(hook.http.allowed_env_vars, ["B"]);
    assert_eq!(hook.on_failure, crate::settings::HookOnFailure::Block);
}

/// 既有的 command hook 即使有同名但型別不同的欄位，仍照常載入。
#[test]
fn other_types_ignore_http_fields() {
    let hook = json!({"command": "x", "url": 1, "headers": [], "allowedEnvVars": "y"});
    assert!(invalid_fields(&hook).is_empty());
    let hook: HookCommand = serde_json::from_value(hook).unwrap();
    assert_eq!(hook, HookCommand { command: "x".to_string(), ..Default::default() });
}

#[test]
fn invalid_http_fields_are_reported_without_values() {
    let fields = |mut v: Value| {
        v["type"] = json!("http");
        invalid_fields(&v).iter().map(|(f, _)| *f).collect::<Vec<_>>()
    };
    for url in [json!(""), json!("  "), json!("/x"), json!("h.example/x"), json!("http://"), json!("http://a b/"), json!(1), json!(null)] {
        assert_eq!(fields(json!({"url": url})), ["url"], "{url}");
    }
    assert_eq!(fields(json!({})), ["url"]);
    // 通訊協定在執行時檢查（同 Claude Code）。
    assert!(fields(json!({"url": "ftp://h/", "headers": {}, "allowedEnvVars": []})).is_empty());
    let bad = json!({"url": "http://h/", "headers": {"A": 1}, "allowedEnvVars": ["B", 1]});
    assert_eq!(fields(bad), ["headers", "allowedEnvVars"]);
}

/// 不合法的 http handler 屬於 PreToolUse 時，同檔 `permissions` 不套用；其他 hook 保留。
#[test]
fn invalid_url_drops_the_hook_and_same_file_permissions() {
    let mut v = json!({"permissions": {"allow": ["Bash"]}, "hooks": {"PreToolUse": [{"hooks": [
        {"type": "http", "url": "MARK"}, {"type": "http", "url": "http://h/"}
    ]}]}});
    let failures = crate::settings::hook_on_failure::drop_invalid(v.as_object_mut().unwrap());
    assert!(failures[0].starts_with("hooks.PreToolUse.0.hooks.0.url：Invalid http hook"), "{failures:?}");
    assert!(failures[1].starts_with("permissions："), "{failures:?}");
    assert!(!failures.concat().contains("MARK"), "{failures:?}");
    assert_eq!(v, json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "http", "url": "http://h/"}]}]}}));
}

#[test]
fn limits_distinguish_unset_from_empty() {
    assert_eq!(parse(json!({})).0, HttpHookLimits::default());
    assert_eq!(parse(json!({"allowedHttpHookUrls": null})).0, HttpHookLimits::default());
    let (limits, failures) = parse(json!({"allowedHttpHookUrls": [], "httpHookAllowedEnvVars": ["A"]}));
    assert_eq!(limits, HttpHookLimits { urls: list(&[]), env_vars: list(&["A"]) });
    assert!(failures.is_empty());
}

#[test]
fn wrong_types_restrict_instead_of_opening() {
    for (value, want) in [(json!("MARK"), &[][..]), (json!({"a": 1}), &[]), (json!(["ok", 1]), &["ok"])] {
        let (limits, failures) = parse(json!({"allowedHttpHookUrls": value}));
        assert_eq!(limits.urls, list(want));
        assert!(failures.len() == 1 && !failures[0].contains("MARK"), "{failures:?}");
    }
}

/// 各檔案層合併陣列；型別錯誤的層不會使限制消失。
#[test]
fn file_layers_merge() {
    let dir = tempfile::tempdir().unwrap();
    let merge = |high: Value, low: Value| {
        let write = |name: &str, v: Value| {
            std::fs::write(dir.path().join(name), v.to_string()).unwrap();
            (name.to_string(), dir.path().join(name))
        };
        let paths = vec![write("project.json", high), write("user.json", low)];
        merge_paths(paths, &mut Vec::new(), &mut Vec::new()).0.unwrap().2.http_hooks.urls
    };
    let urls = |v: Value| json!({"allowedHttpHookUrls": v});
    assert_eq!(merge(urls(json!(["b"])), urls(json!(["a"]))), list(&["a", "b"]));
    assert_eq!(merge(json!({}), urls(json!([]))), list(&[]));
    assert_eq!(merge(json!({}), urls(json!("bad"))), list(&[]));
    assert_eq!(merge(urls(json!("bad")), json!({})), list(&[]));
    assert_eq!(merge(json!({}), json!({})), None);
    // D-203：`null` 等同沒有設定
    assert_eq!(merge(urls(json!(null)), urls(json!(["a"]))), list(&["a"]));
    assert_eq!(merge(urls(json!(null)), urls(json!([]))), list(&[]));
    assert_eq!(merge(urls(json!(null)), urls(json!("bad"))), list(&[]));
    assert_eq!(merge(urls(json!(null)), urls(json!(null))), None);
}

/// D-203：只處理兩個白名單鍵的 `null`。
#[test]
fn only_null_limits_are_dropped() {
    let mut v = json!({"allowedHttpHookUrls": null, "httpHookAllowedEnvVars": null, "model": null});
    drop_null_limits(v.as_object_mut().unwrap());
    assert_eq!(v, json!({"model": null}));
    let mut v = json!({"allowedHttpHookUrls": [], "httpHookAllowedEnvVars": "bad"});
    drop_null_limits(v.as_object_mut().unwrap());
    assert_eq!(v, json!({"allowedHttpHookUrls": [], "httpHookAllowedEnvVars": "bad"}));
}

#[test]
fn managed_layer_merges_like_other_arrays() {
    let with = |v: Value| {
        let mut settings = Settings::from_obj(v.as_object().unwrap().clone(), Path::new("/x")).settings;
        settings.permissions_fail_closed = false;
        settings
    };
    let merged = |file: Value, managed: Value| overlay_managed(&with(file), &with(managed)).http_hooks;
    let got = merged(json!({"allowedHttpHookUrls": ["a"]}), json!({"allowedHttpHookUrls": ["b", "a"], "httpHookAllowedEnvVars": []}));
    assert_eq!(got, HttpHookLimits { urls: list(&["a", "b"]), env_vars: list(&[]) });
    assert_eq!(merged(json!({"allowedHttpHookUrls": ["a"]}), json!({})).urls, list(&["a"]));
    assert_eq!(merged(json!({}), json!({})), HttpHookLimits::default());
}

#[test]
fn debug_hides_header_values_and_url_password() {
    let hook: HookCommand = serde_json::from_value(serde_json::json!({
        "type": "http",
        "url": "http://user:D339-FAKE-URL-PASSWORD@127.0.0.1:9/hook?t=D339-FAKE-QUERY-0003",
        "headers": { "X-D339-Header": "D339-FAKE-HEADER-0002" },
        "allowedEnvVars": [ "D339-FAKE-ENV-0004" ],
    }))
    .unwrap();
    let rep = format!("{:?}", &hook.http);
    assert!(!rep.contains("D339-FAKE-URL-PASSWORD"), "{rep}");
    assert!(!rep.contains("t=D339-FAKE-QUERY-0003"), "{rep}");
    assert!(!rep.contains("D339-FAKE-HEADER-0002"), "{rep}");
    // allowed_env_vars 是變數名稱，不是金鑰值，照列。
    assert!(rep.contains("D339-FAKE-ENV-0004"), "{rep}");
    assert!(rep.contains("X-D339-Header"), "{rep}");
    assert!(rep.contains("127.0.0.1"), "{rep}");
}
