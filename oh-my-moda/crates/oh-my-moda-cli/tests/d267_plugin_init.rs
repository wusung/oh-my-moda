//! D-267（REQ-063 FR-063-08；AC-063-04、18）：`plugin init`／`new` 的產物、作者、名稱與覆寫規則。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;
#[path = "d267_plugin_init/overwrite.rs"]
mod overwrite;
#[path = "d267_plugin_init/session.rs"]
mod session;

use harness::{Run, Sandbox};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

const DEMO: &str = "home/.claude/skills/demo";
const FULL: &str = "[user]\n\tname = G\n\temail = g@example.invalid\n";

fn init(s: &Sandbox, args: &[&str]) -> Run {
    s.ommd(&[&["plugin", "init"], args].concat())
}

fn manifest(s: &Sandbox, dir: &str) -> Value {
    serde_json::from_str(&s.read(&format!("{dir}/.claude-plugin/plugin.json"))).unwrap()
}

/// `SKILL.md` 的 frontmatter。
fn frontmatter(s: &Sandbox, dir: &str) -> serde_yaml::Value {
    let text = s.read(&format!("{dir}/SKILL.md"));
    let yaml = text.strip_prefix("---\n").unwrap().split("\n---\n").next().unwrap();
    serde_yaml::from_str(yaml).unwrap()
}

/// 沙盒內每個項目的內容；不跟隨連結。
fn snapshot(s: &Sandbox) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let (path, kind) = (entry.path(), entry.file_type().unwrap());
            // D-187：ommd 登記目錄（狀態）排除；其祖先目錄只是父層，不列入比對，但仍遞迴
            if path.ends_with(".local/state/oh-my-moda/active") {
                continue;
            }
            let ancestor = path.ends_with(".local") || path.ends_with(".local/state") || path.ends_with(".local/state/oh-my-moda");
            let content = if kind.is_file() { std::fs::read(&path).unwrap() } else { format!("{kind:?}").into_bytes() };
            if !(kind.is_dir() && ancestor) {
                out.insert(path.display().to_string(), content);
            }
            if kind.is_dir() {
                walk(&path, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(&s.root, &mut out);
    out
}

/// `dir` 底下的檔案（相對路徑，已排序）。
fn files(s: &Sandbox, dir: &str) -> Vec<String> {
    let prefix = format!("{}/", s.path(dir));
    let found = snapshot(s).into_keys().filter(|p| Path::new(p).is_file());
    found.filter_map(|p| p.strip_prefix(&prefix).map(str::to_string)).collect()
}

fn assert_valid(s: &Sandbox, dir: &str) {
    let run = s.ommd(&["plugin", "validate", &s.path(dir)]).code(0);
    assert!(run.stdout.contains("Found 1 skill(s)"), "{}", run.all());
}

#[test]
fn creates_the_claude_code_layout() {
    let s = Sandbox::new();
    init(&s, &["demo"]).code(0);
    assert_eq!(files(&s, DEMO), [".claude-plugin/plugin.json", "SKILL.md"]);
    let made = manifest(&s, DEMO);
    assert_eq!((&made["name"], &made["version"], &made["skills"]), (&json!("demo"), &json!("0.1.0"), &json!(["./"])));
    assert!(made["description"].is_string(), "{made}");
    assert_eq!(frontmatter(&s, DEMO)["name"], "demo");
    let skill = s.read(&format!("{DEMO}/SKILL.md"));
    assert!(!skill.to_lowercase().contains("author") && !skill.contains("Unknown"), "{skill}");
    assert!(!made.to_string().contains("Unknown"), "{made}");
    assert_valid(&s, DEMO);
}

/// `new` 與 `--directory` 的結構、內容都與預設相同。
#[test]
fn new_and_directory_create_the_same_files() {
    let s = Sandbox::new();
    s.put("home/.gitconfig", FULL);
    init(&s, &["demo"]).code(0);
    init(&s, &["demo", "--directory", "out"]).code(0);
    s.ommd(&["plugin", "new", "demo", "--directory", "alias"]).code(0);
    for dir in ["proj/out/demo", "proj/alias/demo"] {
        assert_eq!(files(&s, dir), files(&s, DEMO));
        for file in files(&s, dir) {
            assert_eq!(s.read(&format!("{dir}/{file}")), s.read(&format!("{DEMO}/{file}")), "{dir}/{file}");
        }
        assert_valid(&s, dir);
    }
}

/// 清單的作者，以及輸出是否與清單一致。
fn assert_author(s: &Sandbox, args: &[&str], vars: &[(&str, &str)], want: Value) {
    let case = format!("{args:?} {want}");
    let run = s.ommd_with(&[&["plugin", "init", "demo"], args].concat(), vars).code(0);
    let made = manifest(s, DEMO);
    assert_eq!(made.get("author").cloned().unwrap_or(Value::Null), want, "{case}");
    let shown = run.stdout.lines().find(|l| l.contains("Author:")).unwrap_or_else(|| panic!("{case}：{}", run.stdout));
    match want.as_object() {
        None => assert!(shown.contains("沒有寫入"), "{case}：{shown}"),
        Some(author) => {
            assert!(author.values().all(|v| shown.contains(v.as_str().unwrap())), "{case}：{shown}");
            assert_eq!(shown.contains('@'), author.contains_key("email"), "{case}：{shown}");
        }
    }
    assert_valid(s, DEMO);
}

#[test]
fn author_comes_from_the_option_and_git() {
    let both = json!({"name": "G", "email": "g@example.invalid"});
    let me = json!({"name": "Me", "email": "g@example.invalid"});
    let cases: [(&str, &[&str], Value); 8] = [
        (FULL, &[], both),
        (FULL, &["--author", "Me"], me.clone()),
        (FULL, &["--author", ""], Value::Null),
        ("[user]\n\tname = G\n", &[], json!({"name": "G"})),
        ("[user]\n\temail = g@example.invalid\n", &[], Value::Null),
        ("[user]\n\temail = g@example.invalid\n", &["--author", "Me"], me),
        ("", &[], Value::Null),
        ("", &["--author", "Me"], json!({"name": "Me"})),
    ];
    for (config, args, want) in cases {
        let s = Sandbox::new();
        s.put("home/.gitconfig", config);
        assert_author(&s, args, &[], want);
    }
}

#[test]
fn project_git_config_wins_over_global() {
    let s = Sandbox::new();
    s.put("home/.gitconfig", FULL);
    let status = Command::new("git")
        .args(["init", "-q"])
        .arg(s.path("proj"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status();
    assert!(status.unwrap().success());
    let config = s.read("proj/.git/config");
    s.put("proj/.git/config", format!("{config}[user]\n\tname = L\n\temail = l@example.invalid\n"));
    assert_author(&s, &[], &[], json!({"name": "L", "email": "l@example.invalid"}));
}

/// `PATH` 只有 `timeout`（harness 需要），沒有 git。
#[test]
fn missing_git_omits_the_author() {
    let s = Sandbox::new();
    s.put("home/.gitconfig", FULL);
    std::fs::create_dir(s.root.join("bin")).unwrap();
    let paths = std::env::var_os("PATH").unwrap();
    let timeout = std::env::split_paths(&paths).map(|d| d.join("timeout")).find(|p| p.is_file()).unwrap();
    std::os::unix::fs::symlink(timeout, s.root.join("bin/timeout")).unwrap();
    assert_author(&s, &[], &[("PATH", &s.path("bin"))], Value::Null);
}

#[test]
fn special_characters_in_the_description_survive() {
    for text in ["a: b", "say \"hi\" #x", "l1\nl2: x", "a\n---\nb", "- x", "", "back\\slash 'q'"] {
        let s = Sandbox::new();
        init(&s, &["demo", &format!("--description={text}")]).code(0);
        assert_eq!(manifest(&s, DEMO)["description"], text);
        assert_eq!(frontmatter(&s, DEMO)["description"], text);
        assert_valid(&s, DEMO);
    }
}

/// YAML 會當成數字、布林值的名稱仍是字串。
#[test]
fn yaml_like_names_stay_strings() {
    for name in ["123", "true", "null", "1.5"] {
        let s = Sandbox::new();
        init(&s, &[name]).code(0);
        assert_valid(&s, &format!("home/.claude/skills/{name}"));
    }
}

#[test]
fn unsafe_names_are_rejected_before_writing() {
    let s = Sandbox::new();
    s.ommd(&["plugin", "list"]).code(0); // 先讓執行時的附帶檔案都出現
    let before = snapshot(&s);
    let long = "x".repeat(65);
    let names = [
        "../up", "a/b", "a\\b", ".", "..", "a..b", "/abs", "", " ", "my demo", " demo", "a\tb", "a\nb", "a\u{1b}[31mb",
        "a\u{202e}b", "外掛", ".hidden", &long,
    ];
    for name in names {
        for command in [&["init", "--force"][..], &["new", "--directory", "out"]] {
            let run = s.ommd(&[&["plugin"], command, &["--", name]].concat()).code(1);
            assert!(run.stderr.contains("PLG_INIT_NAME"), "{name:?}：{}", run.stderr);
            assert!(!run.all().contains(['\u{1b}', '\u{202e}']), "{name:?}：{:?}", run.all());
        }
        assert_eq!(snapshot(&s), before, "{name:?} 不得新增或改動檔案");
    }
}
