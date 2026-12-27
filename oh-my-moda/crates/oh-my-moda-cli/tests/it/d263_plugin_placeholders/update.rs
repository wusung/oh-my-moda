//! L3b（AC-331-14）：`plugin update` 以安裝紀錄判斷，不能更新時不得回報成功。

use super::harness::{Run, Sandbox};
use serde_json::{json, Value};

fn entry(name: &str, source: &str) -> Value {
    json!({"name": name, "version": "", "enabled": true, "source": source, "installed_at": "1"})
}

fn assert_no_placeholder(run: &Run) {
    assert!(!run.all().contains("full implementation"), "{}", run.all());
}

/// 不支援更新的來源：exit 1，說明原因，安裝紀錄不變。
fn assert_not_updated(s: &Sandbox, name: &str) {
    let before = s.registry();
    let run = s.ommd(&["plugin", "update", name]).code(1);
    assert!(run.stderr.contains("尚未支援更新") && run.stderr.contains("版本沒有改變"), "{}", run.stderr);
    assert_no_placeholder(&run);
    assert_eq!(s.registry(), before);
}

#[test]
fn git_source_is_updated() {
    let s = Sandbox::new();
    s.publish("demo", "v1");
    s.ommd(&["plugin", "install", "owner/demo"]).code(0);
    s.publish("demo", "v2");
    let run = s.ommd(&["plugin", "update", "demo"]).code(0);
    assert!(run.stdout.contains("外掛 'demo' 已更新"), "{}", run.all());
    assert_no_placeholder(&run);
    assert!(s.read(&s.installed("demo")).contains("v2"));
}

#[test]
fn local_source_is_not_updated() {
    let s = Sandbox::new();
    s.ommd(&["plugin", "install", &s.plugin("local")]).code(0);
    assert_not_updated(&s, "local");
}

#[test]
fn managed_redirect_is_not_updated() {
    let s = Sandbox::new();
    s.set_registry(json!([entry("copy", "managed-redirect:demo")]));
    assert_not_updated(&s, "copy");
}

#[test]
fn missing_plugin_suggests_install() {
    let run = Sandbox::new().ommd(&["plugin", "update", "nope"]).code(1);
    assert!(run.stderr.contains("沒有安裝") && run.stderr.contains("ommd plugin install"), "{}", run.stderr);
    assert_no_placeholder(&run);
}

#[test]
fn failed_git_update_keeps_the_old_version() {
    let s = Sandbox::new();
    s.publish("demo", "v1");
    s.ommd(&["plugin", "install", "owner/demo"]).code(0);
    std::fs::remove_dir_all(s.root.join("mirror/owner/demo.git")).unwrap();
    let before = s.registry();
    let run = s.ommd(&["plugin", "update", "demo"]).code(1);
    assert!(run.stderr.contains("PLG_INSTALL_GIT_CLONE"), "{}", run.stderr);
    assert!(!run.stdout.contains("已更新"), "{}", run.stdout);
    assert!(s.read(&s.installed("demo")).contains("v1"));
    assert_eq!(s.registry(), before);
}

#[test]
fn broken_registry_is_an_error_and_is_left_alone() {
    let s = Sandbox::new();
    s.put("home/.ommd/plugins/registry.json", "{\"plugins\": [");
    for args in [&["plugin", "update"][..], &["plugin", "update", "demo"]] {
        let run = s.ommd(args).code(1);
        assert!(run.stderr.contains("registry.json"), "{args:?}：{}", run.stderr);
        assert!(!run.all().contains("沒有安裝"), "{args:?}：{}", run.all());
        assert_no_placeholder(&run);
    }
    assert_eq!(s.registry(), "{\"plugins\": [");
}

/// 失敗的外掛排在最前面，其餘仍須更新；沒有失敗時列出未更新項目並 exit 0。
#[test]
fn update_all_continues_after_a_failure() {
    let s = Sandbox::new();
    for name in ["gone", "demo"] {
        s.publish(name, "v1");
        s.ommd(&["plugin", "install", &format!("owner/{name}")]).code(0);
    }
    s.ommd(&["plugin", "install", &s.plugin("local")]).code(0);
    let mut registry: Value = serde_json::from_str(&s.registry()).unwrap();
    registry["plugins"].as_array_mut().unwrap().push(entry("copy", "managed-redirect:x"));
    s.set_registry(registry["plugins"].take());

    s.publish("demo", "v2");
    let bare = s.root.join("mirror/owner/gone.git");
    std::fs::rename(&bare, s.root.join("hidden")).unwrap();
    let run = s.ommd(&["plugin", "update"]).code(1);
    assert!(s.read(&s.installed("demo")).contains("v2"), "失敗後應繼續更新\n{}", run.all());
    assert!(s.read(&s.installed("gone")).contains("v1"));
    let failed = run.stderr.lines().last().unwrap_or_default();
    assert!(failed.contains("gone") && !failed.contains("demo"), "最後應列出失敗項目：{}", run.stderr);
    assert_lists_skipped(&run);

    std::fs::rename(s.root.join("hidden"), &bare).unwrap();
    assert_lists_skipped(&s.ommd(&["plugin", "update"]).code(0));
}

fn assert_lists_skipped(run: &Run) {
    for (name, reason) in [("local", "本機路徑"), ("copy", "受管理")] {
        let listed = run.stdout.lines().any(|l| l.contains(name) && l.contains(reason));
        assert!(listed, "應列出 {name} 與原因：{}", run.stdout);
    }
    assert_no_placeholder(run);
}

#[test]
fn update_all_without_plugins_succeeds() {
    let run = Sandbox::new().ommd(&["plugin", "update"]).code(0);
    assert_no_placeholder(&run);
}
