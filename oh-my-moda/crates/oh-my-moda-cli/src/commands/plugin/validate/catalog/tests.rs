//! catalog.rs 的單元測試（SA-145）：驗證 `collect` 的資料收集結果。

use std::fs;
use std::path::Path;

use super::{collect, Catalog};

fn make_plugin(root: &Path) {
    fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    fs::write(
        root.join(".claude-plugin/plugin.json"),
        r#"{"name":"p","commands":["c"],"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"https://example.com/h"}]}]},"mcpServers":{"m":{"type":"http","url":"https://example.org/mcp","env":{"SECRET_X":"dummy"}}}}"#,
    )
    .unwrap();
    fs::create_dir_all(root.join("skills/a")).unwrap();
    fs::write(
        root.join("skills/a/SKILL.md"),
        "---\nname: a\ndescription: d\ninstall: \"echo hi\"\n---\nbody\n",
    )
    .unwrap();
}

#[test]
fn collect_hook_mcp_skill_command_fills_all_fields() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("p");
    fs::create_dir_all(&root).unwrap();
    make_plugin(&root);
    let cat = collect(&root);
    assert!(!cat.is_marketplace);
    assert_eq!(cat.name, "p");
    assert_eq!(
        cat.provides_hooks,
        vec!["hooks: PreToolUse Bash http https://example.com/h"]
    );
    assert_eq!(
        cat.provides_mcp,
        vec!["mcpServers: m http https://example.org/mcp"]
    );
    assert_eq!(cat.provides_skills, vec!["p:a"]);
    assert_eq!(cat.provides_commands, vec!["p:c"]);
    assert_eq!(
        cat.runs_mcp_env,
        vec![("m".to_string(), vec!["SECRET_X".to_string()])]
    );
    assert_eq!(
        cat.runs_inline_shell,
        vec![("p:a".to_string(), "echo hi".to_string())]
    );
    assert_eq!(cat.hosts, vec!["example.com", "example.org"]);
}

#[test]
fn collect_marketplace_returns_empty() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("p");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("marketplace.json"), "{}").unwrap();
    fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    fs::write(root.join(".claude-plugin/plugin.json"), r#"{"name":"p"}"#).unwrap();
    fs::create_dir_all(root.join("skills/a")).unwrap();
    fs::write(root.join("skills/a/SKILL.md"), "---\nname: a\ndescription: d\n---\nbody\n").unwrap();
    let cat = collect(&root);
    assert!(cat.is_marketplace);
    assert!(cat.provides_hooks.is_empty());
    assert!(cat.provides_mcp.is_empty());
    assert!(cat.provides_skills.is_empty());
    assert!(cat.provides_commands.is_empty());
    assert!(cat.runs_mcp_env.is_empty());
    assert!(cat.runs_inline_shell.is_empty());
    assert!(cat.hosts.is_empty());
}
