//! AC-331-14：更新成功後安裝紀錄與 `plugin list` 為新版清單的版本；失敗時版本與檔案都不變。

use super::harness::Sandbox;
use serde_json::json;
use std::fs;

const STANDARD: &str = ".claude-plugin/plugin.json";
const ROOT: &str = "plugin.json";

/// 發布 `owner/demo`，內容與清單都是 `version`。
fn publish(s: &Sandbox, manifest: &str, version: &str) {
    s.put(&format!("mirror/work-demo/{manifest}"), json!({"name": "demo", "version": version}));
    s.publish("demo", &format!("body {version}"));
}

/// 安裝 1.0.0 後發布 1.1.0。
fn outdated(manifest: &str, install_args: &[&str]) -> Sandbox {
    let s = Sandbox::new();
    publish(&s, manifest, "1.0.0");
    s.ommd(&[&["plugin", "install", "owner/demo"], install_args].concat()).code(0);
    publish(&s, manifest, "1.1.0");
    s
}

fn assert_listed(s: &Sandbox, version: &str) {
    let list = s.ommd(&["plugin", "list"]).code(0).stdout;
    let shown = if version.is_empty() { "- demo [".to_string() } else { format!("- demo (v{version}) ") };
    assert!(list.contains(&shown), "應為 {version:?}：{list}");
}

#[test]
fn list_shows_the_new_version() {
    for manifest in [STANDARD, ROOT] {
        for update in [&["plugin", "update", "demo"][..], &["plugin", "update"]] {
            let s = outdated(manifest, &[]);
            let run = s.ommd(update).code(0);
            assert!(run.stdout.contains("1.0.0 → 1.1.0"), "{manifest} {update:?}：{}", run.all());
            assert_listed(&s, "1.1.0");
        }
    }
}

#[test]
fn version_given_at_install_is_replaced() {
    let s = outdated(STANDARD, &["--version", "1.0.0"]);
    assert_listed(&s, "1.0.0");
    s.ommd(&["plugin", "update", "demo"]).code(0);
    assert_listed(&s, "1.1.0");
}

#[test]
fn unchanged_version_is_reported() {
    let s = outdated(STANDARD, &[]);
    s.ommd(&["plugin", "update", "demo"]).code(0);
    let run = s.ommd(&["plugin", "update", "demo"]).code(0);
    assert!(run.stdout.contains("已是同一版本") && run.stdout.contains("1.1.0"), "{}", run.all());
    assert!(!run.stdout.contains('→'), "{}", run.stdout);
    assert_listed(&s, "1.1.0");
}

/// 新版清單沒有 `version` 或不是字串：不得留下舊版本號。
#[test]
fn missing_version_clears_the_old_one() {
    for manifest in [json!({"name": "demo"}), json!({"name": "demo", "version": 2})] {
        let s = outdated(STANDARD, &["--version", "1.0.0"]);
        s.put(&format!("mirror/work-demo/{STANDARD}"), &manifest);
        s.publish("demo", "no version");
        s.ommd(&["plugin", "update", "demo"]).code(0);
        assert_listed(&s, "");
    }
}

/// 取得、驗證、寫入安裝紀錄三個階段失敗。
#[test]
fn failed_update_keeps_version_and_files() {
    let breaks: [(&str, fn(&Sandbox)); 3] = [
        ("PLG_INSTALL_GIT_CLONE", |s| fs::remove_dir_all(s.root.join("mirror/owner/demo.git")).unwrap()),
        ("PLG_INSTALL_GIT_MANIFEST", |s| {
            // 清單列出不存在的技能目錄，驗證不會通過。
            s.put(
                &format!("mirror/work-demo/{STANDARD}"),
                json!({"name": "demo", "version": "1.2.0", "skills": "./missing"}),
            );
            s.publish("demo", "broken");
        }),
        // 暫存檔的位置是目錄，安裝紀錄寫不進去。
        ("PLG_UPDATE_REGISTRY_WRITE", |s| {
            fs::create_dir(s.root.join("home/.ommd/plugins/registry.json.tmp")).unwrap()
        }),
    ];
    for (code, break_it) in breaks {
        let s = outdated(STANDARD, &["--version", "1.0.0"]);
        let before = s.registry();
        break_it(&s);
        let run = s.ommd(&["plugin", "update", "demo"]).code(1);
        assert!(run.stderr.contains(code), "{code}：{}", run.stderr);
        assert!(!run.stdout.contains("已更新"), "{code}：{}", run.stdout);
        assert_eq!(s.registry(), before, "{code}");
        assert!(s.read(&s.installed("demo")).contains("body 1.0.0"), "{code}：檔案應維持舊版");
        assert_listed(&s, "1.0.0");
    }
}
