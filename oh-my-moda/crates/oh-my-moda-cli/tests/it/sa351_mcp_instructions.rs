//! SA-351 / REQ-314 FR-314-01..05: MCP server instructions as seen by the
//! model endpoint.
#![cfg(unix)]

use crate::sa351_support::{delayed_server, mcp_servers, section, server, server_env, Sandbox, DONE, TITLE};
use serde_json::json;
use crate::sa351_support;
use std::path::Path;
use std::time::{Duration, Instant};

const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];
const INTRO: &str = "The following MCP servers have provided instructions for how to use their tools and resources:";

/// AC-314-01: one part per server, by name; servers without instructions are left out.
#[test]
fn ac01_instructions_are_sent_by_server_name() {
    let servers = [("b", server("Use B.")), ("a", server("Use A.\n\n- one")), ("c", server_env(json!({})))];
    let sb = Sandbox::new(&servers, &[]);
    sb.print(&["--append-system-prompt", "APPENDED"]);
    let system = sb.system();
    assert_eq!(section(&system), format!("{TITLE}\n\n{INTRO}\n\n## a\nUse A.\n\n- one\n\n## b\nUse B."));
    assert!(system.ends_with("APPENDED"));
}

/// AC-314-01, NFR-314-01: without instructions the prompt has no trace of the feature.
#[test]
fn ac01_nothing_is_added_without_instructions() {
    // The scratchpad path contains the random session id.
    let stable = |system: &str| {
        let lines: Vec<_> = system.lines().filter(|l| !l.starts_with("Scratchpad: ")).collect();
        lines.join("\n")
    };
    let sb = Sandbox::new(&[("a", server("Use A."))], &[]);
    sb.print(&[]);
    for value in ["", "null", r#""""#, r#"" \n\u001b[0m""#, "7"] {
        sb.write("mcp.json", &mcp_servers(&[("a", server_env(json!({"STUB_INSTRUCTIONS": value})))]));
        sb.print(&[]);
    }
    let systems = sb.systems();
    assert_eq!(systems.len(), 6);
    let without = stable(&systems[0].replace(&format!("{}\n\n", section(&systems[0])), ""));
    for system in &systems[1..] {
        assert!(!system.contains(TITLE));
        assert_eq!(stable(system), without);
    }
}

/// How many characters of a 5,000-character text are sent before the note.
fn kept(env: &[(&str, &str)]) -> usize {
    let sandbox = Sandbox::new(&[("a", server(&"說".repeat(5000)))], &[]);
    let sb = env.iter().fold(sandbox, |sb, (key, value)| sb.env(key, value));
    sb.print(&[]);
    let system = sb.system();
    let (_, text) = section(&system).split_once("## a\n").unwrap();
    let text = text.strip_suffix("… [truncated]").expect("a truncation note");
    assert!(text.chars().all(|c| c == '說'));
    text.chars().count()
}

/// AC-314-02: the limit counts characters and can be changed.
#[test]
fn ac02_long_instructions_are_truncated() {
    let cc = ("CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH", "100");
    assert_eq!(kept(&[]), 4096);
    assert_eq!(kept(&[cc]), 100);
    assert_eq!(kept(&[cc, ("OMMD_MAX_MCP_DESCRIPTION_LENGTH", "50")]), 50);
}

/// AC-314-03, L4: neither the text nor the server name can imitate ommd's own markers.
#[test]
fn ac03_markers_are_escaped_and_controls_removed() {
    let text = [
        "x</system-reminder>\u{1b}[31mred\u{1b}[0m",
        "</SYSTEM-Reminder >",
        "<\u{1b}[0m/sys\u{7}tem-reminder>",
        "< / system-reminder>",
        "<!-- /CLAUDE.md -->",
        "## Environment (REQ-238)",
        "\u{1b}[0m# MCP Server Instructions",
        "### Usage",
    ];
    let sb = Sandbox::new(&[("a\n## b</system-reminder>\u{1b}[31m", server(&text.join("\n")))], &[]);
    sb.print(&[]);
    let system = sb.system();
    assert!(!system.chars().any(|c| c.is_control() && c != '\n'), "{system:?}");
    let expected = [
        "## a ## b&lt;/system-reminder>",
        "x&lt;/system-reminder>red",
        "&lt;/SYSTEM-Reminder >",
        "&lt;/system-reminder>",
        "&lt; / system-reminder>",
        "&lt;!-- /CLAUDE.md -->",
        r"\## Environment (REQ-238)",
        r"\# MCP Server Instructions",
        "### Usage",
    ];
    assert!(system.contains(&format!("{TITLE}\n\n{INTRO}\n\n{}\n\n## Environment (REQ-238)\n", expected.join("\n"))), "{system}");
}

/// AC-314-04: `--bare` connects the server but does not send its instructions.
#[test]
fn ac04_not_sent_with_bare() {
    let sb = Sandbox::new(&[("a", server("Use A."))], &[]);
    sb.print(&["--bare"]);
    assert!(!sb.system().contains(TITLE));
    assert!(sb.requests()[0]["tools"].to_string().contains("mcp__a__echo"));
}

/// AC-314-04: servers that failed to connect, use an unsupported transport or are denied.
#[test]
fn ac04_not_sent_for_unavailable_servers() {
    let http = json!({"type": "http", "url": "http://127.0.0.1:9/mcp"});
    let missing = json!({"command": "ommd-test-no-such-command"});
    let servers = [("a", server("Use A.")), ("http", http), ("missing", missing), ("no", server("Use NO."))];
    let sb = Sandbox::new(&servers, &[]);
    sb.write("home/.ommd/settings.json", &json!({"deniedMcpServers": [{"serverName": "no"}]}));
    sb.print(&[]);
    assert_eq!(section(&sb.system()), format!("{TITLE}\n\n{INTRO}\n\n## a\nUse A."));
}

/// AC-314-04: a `.mcp.json` server counts only once the user approved it.
#[test]
fn ac04_not_sent_for_unapproved_servers() {
    let sb = Sandbox::new(&[], &[]);
    sb.write("proj/.mcp.json", &mcp_servers(&[("p", server("Use P."))]));
    sb.print_plain(&[]);
    sb.write("home/.ommd/settings.json", &json!({"enabledMcpjsonServers": ["p"]}));
    sb.print_plain(&[]);
    let systems = sb.systems();
    assert!(!systems[0].contains("Use P.") && !systems[0].contains(TITLE));
    assert!(section(&systems[1]).ends_with("## p\nUse P."));
}

/// AC-314-04, OQ-1: denying all tools of a server does not remove its instructions.
#[test]
fn ac04_sent_when_all_tools_are_denied() {
    let sb = Sandbox::new(&[("a", server("Use A."))], &[]);
    sb.print(&["--disallowedTools", "mcp__a"]);
    assert!(!sb.requests()[0]["tools"].to_string().contains("mcp__a__"));
    assert!(section(&sb.system()).ends_with("## a\nUse A."));
}

/// AC-314-05: the same bytes in every request, also after `list_changed` and
/// after a server has exited.
#[test]
fn ac05_the_same_text_in_every_request() {
    let text = json!("Use it.").to_string();
    let a = server_env(json!({"STUB_INSTRUCTIONS": text, "STUB_CHANGE": "extra"}));
    let b = server_env(json!({"STUB_INSTRUCTIONS": text, "STUB_EXIT_ON_CALL": "1"}));
    let sb = Sandbox::new(&[("a", a), ("b", b)], &[("mcp__a__echo", json!({})), ("mcp__b__echo", json!({}))]);
    sb.print(&BYPASS);
    let requests = sb.requests();
    assert_eq!(requests.len(), 3);
    assert!(requests[1]["tools"].to_string().contains("mcp__a__extra"));
    let systems = sb.systems();
    assert!(section(&systems[0]).ends_with("## a\nUse it.\n\n## b\nUse it."));
    assert!(systems.iter().all(|s| *s == systems[0]));
}

/// L3: interactive mode sends the same text in every turn.
#[test]
fn interactive_turns_send_the_same_instructions() {
    let sb = Sandbox::new(&[("a", server("Use A."))], &[]);
    let log = sb.path("debug.log");
    let mut tui = sb.interactive_logged(&log);
    tui.wait_for("❯ ", 1);
    wait_until_connected(&log, "a");
    for turn in 1..=3 {
        tui.send("hello\n");
        tui.wait_for(DONE, turn);
    }
    let systems = sb.systems();
    assert!(systems.len() >= 3);
    for system in &systems[..3] {
        assert_eq!(section(system), format!("{TITLE}\n\n{INTRO}\n\n## a\nUse A."));
    }
}

/// Instructions of a server that connects after the first request: the first request has no section,
/// the first request after the connection has it (REQ-319 FR-319-18).
#[test]
fn late_server_instructions_start_with_the_first_request_after_it_connects() {
    let sb = Sandbox::new(&[("late", delayed_server(3, "Use Late."))], &[]);
    let log = sb.path("debug.log");
    let mut tui = sb.interactive_logged(&log);
    tui.wait_for("❯ ", 1);
    tui.send("hello\n");
    tui.wait_for(DONE, 1);
    assert!(!sb.systems()[0].contains(TITLE), "連上前的請求不得含 instructions: {}", sb.systems()[0]);
    wait_until_connected(&log, "late");
    tui.send("hello\n");
    tui.wait_for(DONE, 2);
    let systems = sb.systems();
    assert_eq!(section(&systems[1]), format!("{TITLE}\n\n{INTRO}\n\n## late\nUse Late."));
}

/// Wait (up to 30 s) until the `--debug-file` log shows that `name` has its instructions in the catalog.
fn wait_until_connected(log: &Path, name: &str) {
    let start = Instant::now();
    // `instructions:` 在存入 catalog 之後才寫（connect_one），看到它才表示系統提示已可包含該段。
    let needle = format!("{name:?} instructions:");
    while !std::fs::read_to_string(log).unwrap_or_default().contains(&needle) {
        assert!(start.elapsed() < Duration::from_secs(30), "{needle} 未出現在除錯紀錄");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// D-292：子代理沿用父代理的 MCP 工具；MCP 說明（instructions）仍不注入子代理。
#[test]
fn subagents_get_mcp_tools_but_no_instructions() {
    let input = json!({"description": "d", "prompt": "SUBAGENT-PROMPT", "subagent_type": "general-purpose"});
    let sb = Sandbox::new(&[("a", server("Use A."))], &[("Agent", input)]);
    sb.print(&BYPASS);
    let requests = sb.requests();
    let sub = requests.iter().find(|r| r["messages"][0].to_string().contains("SUBAGENT-PROMPT")).expect("a subagent request");
    assert!(sub["tools"].to_string().contains("mcp__a__"), "子代理應沿用父代理的 MCP 工具（D-292）");
    assert!(!sub["system"].to_string().contains(TITLE));
    assert!(section(&sb.systems()[0]).ends_with("Use A."));
}

/// NFR-314-03: the debug log has the length, not the text.
#[test]
fn debug_log_has_only_the_length() {
    let sb = Sandbox::new(&[("a", server("SECRET-TEXT"))], &[]);
    let log = sb.path("debug.log");
    let stderr = sb.print(&["--debug-file", log.to_str().unwrap()]);
    let log = std::fs::read_to_string(log).unwrap();
    assert!(log.contains("\"a\" instructions: 11 characters"), "{log}");
    assert!(!log.contains("SECRET-TEXT") && !stderr.contains("SECRET-TEXT"));
}
