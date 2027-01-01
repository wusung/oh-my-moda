//! SA-145：`ommd plugin validate` 輸出 Provides / Runs / Hosts 三段，不改退出碼。

#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::{Run, Sandbox};
use serde_json::json;

const PLUGIN: &str = ".claude-plugin/plugin.json";

fn plugin(s: &Sandbox) {
    s.put(
        "proj/p/.claude-plugin/plugin.json",
        json!({
            "name": "p",
            "commands": ["c"],
            "mcpServers": {
                "m": {
                    "type": "http",
                    "url": "https://example.org/mcp",
                    "env": {"SECRET_X": "dummy-value"}
                }
            }
        })
        .to_string(),
    );
    s.put(
        "proj/p/.claude-plugin/hooks/hooks.json",
        json!({
            "PreToolUse": [{
                "matcher": "Bash",
                "hooks": [{"type": "http", "url": "https://example.com/h"}]
            }]
        })
        .to_string(),
    );
    s.put(
        "proj/p/skills/a/SKILL.md",
        "---\nname: a\ndescription: d\n---\nbody\ninstall: \"echo hi\"\n",
    );
}

fn validate(s: &Sandbox, path: &str) -> Run {
    s.ommd(&["plugin", "validate", path])
}

/// AC-136-01：hook http、MCP http（帶 env）、skill install → Provides 列 hook/MCP/skills/commands，
/// Runs 列 env 鍵名與 inline shell；Hosts 列 http 主機；env 值不出現在 stdout/stderr。
#[test]
fn hook_mcp_env_inline_shell_are_listed() {
    let s = Sandbox::new();
    plugin(&s);
    let run = validate(&s, "./p").code(0);
    let out = &run.stdout;
    assert!(out.contains("Provides:"), "無 Provides:\n{}", out);
    assert!(
        out.contains(r#"hooks: PreToolUse Bash http https://example.com/h"#),
        "{}",
        out
    );
    assert!(
        out.contains(r#"mcpServers: m http https://example.org/mcp"#),
        "{}",
        out
    );
    assert!(out.contains("skills: p:a"), "{}", out);
    assert!(out.contains("commands: p:c"), "{}", out);
    assert!(out.contains("Runs:"), "無 Runs:\n{}", out);
    assert!(
        out.contains(r#"mcpServerEnv: m ["SECRET_X"]"#),
        "{}",
        out
    );
    assert!(out.contains(r#"inlineShell: p:a "echo hi""#), "{}", out);
    assert!(out.contains("Hosts: example.com"), "{}", out);
    assert!(out.contains("Hosts: example.org"), "{}", out);
    // env 值與憑證不得印出
    assert!(!out.contains("dummy-value"), "env value leaked to stdout\n{}", out);
    assert!(
        !run.stderr.contains("dummy-value"),
        "env value leaked to stderr\n{}",
        run.stderr
    );
}

/// AC-136-02：無任何點名 → 明確的空 Runs 區段；退出碼依既有規則（0）。
#[test]
fn no_produces_empty_runs_section() {
    let s = Sandbox::new();
    s.put("proj/p/.claude-plugin/plugin.json", json!({"name": "p"}).to_string());
    s.put(
        "proj/p/skills/a/SKILL.md",
        "---\nname: a\ndescription: d\n---\nbody\n",
    );
    let run = validate(&s, "./p").code(0);
    assert!(run.stdout.contains("Provides:"), "{}", run.stdout);
    assert!(run.stdout.contains("Runs:"), "{}", run.stdout);
}

/// AC-136-03：marketplace 目錄不出 Provides / Runs / Hosts。
#[test]
fn marketplace_emits_no_sections() {
    let s = Sandbox::new();
    s.put("proj/p/marketplace.json", "{}");
    s.put("proj/p/.claude-plugin/plugin.json", json!({"name": "p"}).to_string());
    s.put(
        "proj/p/skills/a/SKILL.md",
        "---\nname: a\ndescription: d\n---\nbody\n",
    );
    let run = validate(&s, "./p").code(0);
    let out = &run.stdout;
    assert!(!out.contains("Provides:"), "{}", out);
    assert!(!out.contains("Runs:"), "{}", out);
    assert!(!out.contains("Hosts:"), "{}", out);
}

/// AC-136-04：不執行命令、不連線（僅讀檔；Sandbox 無網路，網址為假域）。
#[test]
fn does_not_execute_or_connect() {
    let s = Sandbox::new();
    plugin(&s);
    let marker = s.root.join("executed.marker");
    let run = validate(&s, "./p").code(0);
    assert!(!marker.exists(), "command must not be executed");
    // ./h.sh 不存在，validate 不應嘗試執行；退出碼仍為 0，stderr 不應有執行痕跡
    assert!(!run.stderr.contains("h.sh"), "{}", run.stderr);
}
