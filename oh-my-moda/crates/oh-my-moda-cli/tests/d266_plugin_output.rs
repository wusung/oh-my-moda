//! D-266：外掛欄位印到終端機前跳脫控制字元；安裝時記錄清單的版本；`update` 回報失敗的 install 命令。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::{skill, Run, Sandbox};
use serde_json::{json, Value};

const PLUGIN: &str = ".claude-plugin/plugin.json";
/// ESC、C1（CSI）、換行、DEL 與改變文字方向的字元。
const EVIL: &str = "2\u{1b}[31mRED\u{9b}2J\nFAKE\u{7f}\u{202e}\u{2066}\u{61c}\u{200f}";

/// 沒有原始控制字元，也沒有因欄位內的換行多出一列。
fn assert_clean(run: &Run, case: &str) {
    let text = run.all();
    let raw = |c: char| {
        (c.is_control() && c != '\n') || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    assert!(!text.contains(raw), "{case}：{text:?}");
    assert!(!text.lines().any(|l| l.starts_with("FAKE")), "{case}：{text}");
}

fn installed_version(s: &Sandbox) -> Value {
    let registry: Value = serde_json::from_str(&s.registry()).unwrap();
    registry["plugins"][0]["version"].clone()
}

fn publish(s: &Sandbox, manifest: Value, body: &str) {
    s.put(&format!("mirror/work-demo/{PLUGIN}"), manifest);
    s.publish("demo", body);
}

fn line<'a>(run: &'a Run, name: &str) -> &'a str {
    run.stdout.lines().find(|l| l.contains(&format!("- {name}"))).unwrap_or_else(|| panic!("{}", run.stdout))
}

#[test]
fn version_is_escaped_and_recorded_as_is() {
    let s = Sandbox::new();
    publish(&s, json!({"name": "demo", "version": EVIL}), "v1");
    assert_clean(&s.ommd(&["plugin", "install", "owner/demo"]).code(0), "install");
    assert_eq!(installed_version(&s), EVIL);
    let next = format!("3{EVIL}");
    publish(&s, json!({"name": "demo", "version": next}), "v2");
    let update = s.ommd(&["plugin", "update", "demo"]).code(0);
    assert_clean(&update, "update");
    assert!(update.stdout.contains("→") && update.stdout.contains("\\u{1b}[31mRED"), "{}", update.stdout);
    assert_eq!(installed_version(&s), next);
    let list = s.ommd(&["plugin", "list", "--verbose"]).code(0);
    assert_clean(&list, "list");
    assert!(line(&list, "demo").contains("RED"), "{}", list.stdout);
    assert_clean(&s.ommd(&["plugin", "details", "demo"]), "details");
}

/// 目錄名稱就是本機外掛的名稱；清單與技能說明也含控制字元。
#[test]
fn name_and_description_are_escaped() {
    let s = Sandbox::new();
    let name = "de\u{1b}[31mmo\u{202e}";
    let dir = format!("proj/{name}");
    s.put(&format!("{dir}/{PLUGIN}"), json!({"name": EVIL, "description": EVIL, EVIL: 1, "hooks": {"Stop": [{"hooks": [{}]}]}}));
    s.put(&format!("{dir}/bin/x"), "");
    let frontmatter = serde_yaml::to_string(&json!({"name": "a", "description": EVIL})).unwrap();
    s.put(&format!("{dir}/skills/a/SKILL.md"), format!("---\n{frontmatter}---\nbody"));
    let path = s.path(&dir);
    assert_clean(&s.ommd(&["plugin", "install", &path]).code(0), "install");
    let json = s.ommd(&["plugin", "install", "--json", &path]).code(0);
    assert_clean(&json, "install --json");
    let report: Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(report["plugin"], name, "JSON 的值不變");
    assert_clean(&s.ommd(&["plugin", "list"]).code(0), "list");
    let details = s.ommd(&["plugin", "details", &path]).code(0);
    assert_clean(&details, "details");
    assert!(details.stdout.contains("RED"), "{}", details.stdout);
    let validate = s.ommd(&["plugin", "validate", &path]).code(1);
    assert_clean(&validate, "validate");
    assert!(validate.stderr.contains("bin/ directory") && validate.stderr.contains("未知欄位"), "{}", validate.stderr);
    for command in ["disable", "enable", "update", "uninstall"] {
        assert_clean(&s.ommd(&["plugin", command, name]), command);
    }
}

#[test]
fn errors_from_a_manifest_are_escaped() {
    let s = Sandbox::new();
    s.put(&format!("proj/p/{PLUGIN}"), json!({"name": "p", "skills": [format!("./{EVIL}")]}));
    for command in ["install", "validate", "details"] {
        let run = s.ommd(&["plugin", command, "./p"]).code(1);
        assert_clean(&run, command);
        assert!(run.all().contains("RED"), "{command}：{}", run.all());
    }
}

/// 作者與說明只有 `init` 會印。
#[test]
fn init_escapes_author_and_description() {
    let s = Sandbox::new();
    let run = s.ommd(&["plugin", "init", "demo", "--author", EVIL, "--description", EVIL]).code(0);
    assert_clean(&run, "init");
    assert!(run.stdout.matches("RED").count() >= 2, "{}", run.stdout);
    let made: Value = serde_json::from_str(&s.read(&format!("home/.claude/skills/demo/{PLUGIN}"))).unwrap();
    assert_eq!((&made["author"]["name"], &made["description"]), (&json!(EVIL), &json!(EVIL)));
}

#[test]
fn registry_source_and_marketplace_names_are_escaped() {
    let s = Sandbox::new();
    s.set_registry(json!([
        {"name": EVIL, "version": EVIL, "enabled": true, "source": EVIL, "installed_at": EVIL},
        {"name": "b", "version": "", "enabled": true, "source": format!("managed-redirect:{EVIL}"), "installed_at": "1"},
    ]));
    assert_clean(&s.ommd(&["plugin", "list", "--verbose"]).code(0), "list");
    assert_clean(&s.ommd(&["plugin", "update"]).code(0), "update");
    for args in [&["marketplace", "search", EVIL][..], &["marketplace", "info", EVIL], &["install", EVIL], &["uninstall", EVIL]] {
        assert_clean(&s.ommd(&[&["plugin"], args].concat()), &format!("{args:?}"));
    }
}

#[test]
fn install_records_the_manifest_version() {
    for manifest in [PLUGIN, "plugin.json"] {
        let s = Sandbox::new();
        s.put(&format!("mirror/work-demo/{manifest}"), json!({"name": "demo", "version": "1.2.3"}));
        s.publish("demo", "v1");
        s.ommd(&["plugin", "install", "owner/demo"]).code(0);
        assert_eq!(installed_version(&s), "1.2.3");
        let list = s.ommd(&["plugin", "list"]).code(0);
        assert!(line(&list, "demo").contains("- demo (v1.2.3) [enabled]"), "{}", list.stdout);

        let report = s.ommd(&["plugin", "install", "--json", "owner/demo"]).code(0).stdout;
        assert_eq!(serde_json::from_str::<Value>(&report).unwrap()["version"], "1.2.3");
        s.ommd(&["plugin", "install", "owner/demo", "--version", "9.9"]).code(0);
        assert_eq!(installed_version(&s), "9.9", "--version 優先");
    }
}

/// 本機目錄與 zip。
#[test]
fn local_install_records_the_manifest_version() {
    let s = Sandbox::new();
    let dir = s.plugin("local");
    s.put(&format!("proj/local/{PLUGIN}"), json!({"name": "local", "version": "2.0.0"}));
    s.ommd(&["plugin", "install", &dir]).code(0);
    assert_eq!(installed_version(&s), "2.0.0");

    let s = Sandbox::new();
    let mut zip = zip::ZipWriter::new(std::fs::File::create(s.root.join("proj/z.zip")).unwrap());
    for (name, text) in [(PLUGIN, r#"{"name":"z","version":"3.0.0"}"#.to_string()), ("SKILL.md", skill("z", "body"))] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut zip, text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    s.ommd(&["plugin", "install", "./z.zip"]).code(0);
    assert_eq!(installed_version(&s), "3.0.0");
}

#[test]
fn missing_version_is_not_shown() {
    for manifest in [json!({"name": "demo"}), json!({"name": "demo", "version": ""}), json!({"name": "demo", "version": 2})] {
        let s = Sandbox::new();
        publish(&s, manifest.clone(), "v1");
        s.ommd(&["plugin", "install", "owner/demo"]).code(0);
        assert_eq!(installed_version(&s), "", "{manifest}");
        let list = s.ommd(&["plugin", "list"]).code(0);
        assert!(line(&list, "demo").contains("- demo [enabled]"), "{manifest}：{}", list.stdout);
    }
}

/// 發布 `demo`；`install` 為外掛宣告的命令。
fn publish_with_command(s: &Sandbox, version: &str, install: &str) {
    s.put(&format!("mirror/work-demo/{PLUGIN}"), json!({"name": "demo", "version": version}));
    let install = serde_json::to_string(install).unwrap();
    let text = format!("---\nname: tool\ndescription: d\ninstall: {install}\n---\n{version}");
    s.put("mirror/work-demo/skills/tool/SKILL.md", text);
    s.publish("demo", version);
}

/// 失敗的命令要說明，但更新已完成：結束碼與 `plugin install` 相同，版本與檔案都是新的。
#[test]
fn update_reports_the_failed_install_command() {
    let s = Sandbox::new();
    publish_with_command(&s, "1", "true");
    s.ommd(&["plugin", "install", "owner/demo"]).code(0);
    publish_with_command(&s, "2", "false d266-marker\u{1b}[31m");
    for args in [&["plugin", "update", "demo"][..], &["plugin", "update"]] {
        let run = s.ommd(args).code(0);
        let warning = run.stderr.lines().find(|l| l.contains("false d266-marker")).unwrap_or_else(|| panic!("{}", run.all()));
        assert!(warning.contains("失敗") && warning.contains("demo"), "{warning}");
        assert_clean(&run, "update");
        assert!(run.stdout.contains("已更新"), "{}", run.stdout);
        assert_eq!(installed_version(&s), "2");
    }
    // 對照：同一個外掛以 `plugin install` 安裝的結束碼。
    let report = s.ommd(&["plugin", "install", "--json", "owner/demo"]).code(0).stdout;
    assert_eq!(serde_json::from_str::<Value>(&report).unwrap()["commandFailed"], true);
}

#[test]
fn successful_install_command_is_not_reported() {
    let s = Sandbox::new();
    publish_with_command(&s, "1", "true");
    s.ommd(&["plugin", "install", "owner/demo"]).code(0);
    publish_with_command(&s, "2", "echo noise >&2");
    let run = s.ommd(&["plugin", "update", "demo"]).code(0);
    assert!(!run.stderr.contains("失敗") && !run.stderr.contains("noise"), "{}", run.stderr);
}
