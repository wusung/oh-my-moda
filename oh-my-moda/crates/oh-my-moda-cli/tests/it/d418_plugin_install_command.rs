//! D-418：外掛 SKILL.md 宣告的 install 命令一律不執行，只在 stderr 列出。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::{Run, Sandbox};
use serde_json::{json, Value};

const PLUGIN: &str = ".claude-plugin/plugin.json";
const NOTICE: &str = "不會執行外掛宣告的 install 命令";

/// 建立標記檔的命令；執行了就看得到 `ran`。
fn touch(s: &Sandbox) -> String {
    format!("touch {}", s.path("ran"))
}

fn skill_md(install: Option<&str>) -> String {
    // YAML 不接受原始的 C1 控制字元，而 JSON 字串不跳脫它。
    let quoted = |c: &str| serde_json::to_string(c).unwrap().replace('\u{9b}', "\\u009b");
    let install = install.map(|c| format!("install: {}\n", quoted(c))).unwrap_or_default();
    format!("---\nname: tool\ndescription: d\n{install}---\nbody")
}

fn local(s: &Sandbox, install: Option<&str>) -> String {
    s.put(&format!("proj/demo/{PLUGIN}"), json!({"name": "demo"}));
    s.put("proj/demo/skills/tool/SKILL.md", skill_md(install));
    s.path("proj/demo")
}

fn publish(s: &Sandbox, version: &str, install: Option<&str>) {
    s.put(&format!("mirror/work-demo/{PLUGIN}"), json!({"name": "demo", "version": version}));
    s.put("mirror/work-demo/skills/tool/SKILL.md", skill_md(install));
    s.publish("demo", version);
}

fn zip(s: &Sandbox, install: &str) -> String {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(s.root.join("proj/demo.zip")).unwrap());
    let manifest = json!({"name": "demo"}).to_string();
    for (name, text) in [(PLUGIN, manifest), ("skills/tool/SKILL.md", skill_md(Some(install)))] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut zip, text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    "./demo.zip".to_string()
}

#[track_caller]
fn assert_only_shown(s: &Sandbox, run: &Run, command: &str) {
    assert!(!s.root.join("ran").exists(), "命令被執行了：{}", run.all());
    let line = run.stderr.lines().find(|l| l.contains(NOTICE)).unwrap_or_else(|| panic!("{}", run.all()));
    assert!(line.contains(command), "{line}");
    assert!(s.registry().contains("demo"), "{}", run.all());
}

#[test]
fn d418_no_source_runs_the_command() {
    for source in ["dir", "zip", "git"] {
        let s = Sandbox::new();
        let command = touch(&s);
        let spec = match source {
            "dir" => local(&s, Some(&command)),
            "zip" => zip(&s, &command),
            _ => {
                publish(&s, "1", Some(&command));
                "owner/demo".to_string()
            }
        };
        let run = s.ommd(&["plugin", "install", &spec]).code(0);
        assert_only_shown(&s, &run, &command);
    }
}

#[test]
fn d418_update_does_not_run_a_new_command() {
    let s = Sandbox::new();
    publish(&s, "1", None);
    s.ommd(&["plugin", "install", "owner/demo"]).code(0);
    let command = touch(&s);
    publish(&s, "2", Some(&command));
    let run = s.ommd(&["plugin", "update", "demo"]).code(0);
    assert_only_shown(&s, &run, &command);
    let registry: Value = serde_json::from_str(&s.registry()).unwrap();
    assert_eq!(registry["plugins"][0]["version"], "2");
}

#[test]
fn d418_json_stays_a_single_object() {
    let s = Sandbox::new();
    let command = touch(&s);
    let spec = local(&s, Some(&command));
    let run = s.ommd(&["plugin", "install", "--json", &spec]).code(0);
    let report: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!((&report["commandPrinted"], &report["commandFailed"]), (&json!(false), &json!(false)));
    assert_only_shown(&s, &run, &command);
}

#[test]
fn d418_no_install_field_says_nothing() {
    let s = Sandbox::new();
    let spec = local(&s, None);
    let run = s.ommd(&["plugin", "install", &spec]).code(0);
    assert!(!run.all().contains(NOTICE), "{}", run.all());
}

#[test]
fn d418_the_command_is_printed_without_control_characters() {
    let s = Sandbox::new();
    let command = format!("{} d418\u{1b}[31m\u{9b}2J\nFAKE\u{202e}", touch(&s));
    let spec = local(&s, Some(&command));
    let run = s.ommd(&["plugin", "install", &spec]).code(0);
    assert!(run.stderr.contains(NOTICE) && run.stderr.contains("d418"), "{}", run.all());
    let text = run.all();
    assert!(!text.contains(['\u{1b}', '\u{9b}', '\u{202e}']) && !text.lines().any(|l| l.starts_with("FAKE")), "{text:?}");
    assert!(!s.root.join("ran").exists(), "{text}");
}
