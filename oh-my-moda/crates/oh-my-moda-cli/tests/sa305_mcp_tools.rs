//! SA-305 / REQ-287: MCP `tools/list` wiring as seen by the model endpoint.
#![cfg(unix)]

mod sa305_support;

use sa305_support::{run, run_timeout, run_with, stub};
use serde_json::json;
use std::time::Duration;

const RESOURCE_TOOLS: [&str; 2] = ["ListMcpResourcesTool", "ReadMcpResourceTool"];
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

fn with_resources(names: &[&str]) -> Vec<String> {
    RESOURCE_TOOLS.iter().chain(names).map(|s| s.to_string()).collect()
}

/// AC-287-01, FR-287-08: individual tools and the two resource tools; no generic `mcp`.
#[test]
fn ac01_individual_tools_replace_the_generic_tool() {
    let r = run(&[("t", stub(json!({"STUB_PAGES": r#"[["echo","slow"]]"#})))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__echo", "mcp__t__slow"]));
    let tools = r.requests[0]["tools"].as_array().unwrap();
    let echo = tools.iter().find(|t| t["name"] == "mcp__t__echo").unwrap();
    assert_eq!(echo["description"], "desc of echo");
    assert_eq!(echo["input_schema"], json!({"type": "object", "properties": {"text": {"type": "string"}}}));
}

/// AC-287-02, AC-287-03: names are normalized, the server gets the original name.
#[test]
fn ac03_names_are_normalized_and_calls_use_the_original() {
    let servers = [("my.srv", stub(json!({"STUB_PAGES": r#"[["get data"]]"#})))];
    let r = run(&servers, &[("mcp__my_srv__get_data", json!({"text": "hi"}))], &BYPASS);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__my_srv__get_data"]));
    let calls = r.received("my.srv", "tools/call");
    assert_eq!(calls.len(), 1, "{}", r.stderr);
    assert_eq!(calls[0]["params"], json!({"name": "get data", "arguments": {"text": "hi"}}));
    assert!(r.tool_result(1).to_string().contains("called get data"));
}

/// AC-287-04: every page is registered.
#[test]
fn ac04_all_pages_are_registered() {
    let r = run(&[("t", stub(json!({"STUB_PAGES": r#"[["a","b"],["c"]]"#})))], &[], &[]);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__a", "mcp__t__b", "mcp__t__c"]));
    assert_eq!(r.received("t", "tools/list")[1]["params"]["cursor"], "p1");
}

/// FR-287-01: a server repeating one cursor does not cause an endless loop.
#[test]
fn repeated_cursor_stops_paging() {
    let env = json!({"STUB_PAGES": r#"[["a"],["b"]]"#, "STUB_SAME_CURSOR": "1"});
    let r = run(&[("t", stub(env))], &[], &[]);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__a", "mcp__t__b"]));
    assert_eq!(r.received("t", "tools/list").len(), 2);
}

/// AC-287-05, AC-287-06: a failing server is reported on stderr and skipped.
#[test]
fn ac05_ac06_failing_servers_are_skipped() {
    let servers = [
        ("bad", json!({"command": "ommd-test-no-such-command"})),
        ("err", stub(json!({"STUB_LIST": "error"}))),
        ("t", stub(json!({}))),
    ];
    let r = run(&servers, &[], &["--debug"]);
    assert!(r.ok && r.stdout.contains("SA305-DONE"), "{}", r.stderr);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__echo"]));
    let line = |name: &str| r.stderr.lines().find(|l| l.starts_with("ommd: MCP server") && l.contains(name)).unwrap_or("");
    assert!(line("'bad'").contains("ommd-test-no-such-command"), "{}", r.stderr);
    assert!(line("'err'").contains("STUB-LIST-ERROR"), "{}", r.stderr);
    assert!(r.stderr.contains("-32050"));
    assert!(!r.stdout.contains("MCP server"));
}

/// AC-287-07: `tools/list` is bounded by MCP_TIMEOUT, not by MCP_TOOL_TIMEOUT (default 600 s).
#[test]
fn ac07_tools_list_is_bounded_by_mcp_timeout() {
    let r = run_timeout(&[("t", stub(json!({"STUB_LIST": "hang"})))], &[], &[], json!({}), 2_000);
    assert!(r.ok && r.elapsed < Duration::from_secs(30), "{:?}", r.elapsed);
    assert_eq!(r.mcp_tools(0), with_resources(&[]));
    assert!(r.stderr.contains("'t'") && r.stderr.contains("timed out"), "{}", r.stderr);
}

/// AC-287-08: denied tools are not offered to the model.
#[test]
fn ac08_denied_tools_are_not_offered() {
    let offered = |rule: &str| {
        let env = json!({"STUB_PAGES": r#"[["echo","slow"]]"#});
        run_with(&[("t", stub(env))], &[], &[], json!({"permissions": {"deny": [rule]}})).mcp_tools(0)
    };
    assert_eq!(offered("mcp__t__slow"), with_resources(&["mcp__t__echo"]));
    for rule in ["mcp__t", "mcp__t__*"] {
        assert_eq!(offered(rule), with_resources(&[]), "{rule}");
    }
    // REQ-016 AC-016-09：`mcp__*` 涵蓋所有 MCP 工具，含資源工具（原斷言為 REQ-287 舊行為，已依 CC 修正）。
    assert_eq!(offered("mcp__*"), Vec::<String>::new(), "mcp__* removes every MCP tool, resources included");
    assert_eq!(offered("mcp"), Vec::<String>::new(), "the old generic tool name still denies all of MCP");
    assert_eq!(offered("ReadMcpResourceTool"), ["ListMcpResourcesTool", "mcp__t__echo", "mcp__t__slow"]);
}

/// Lead ruling 2: a deny written with the original names keeps blocking.
#[test]
fn deny_with_original_names_still_blocks() {
    let pages = json!({"STUB_PAGES": r#"[["get data","x"]]"#});
    let settings = json!({"permissions": {"deny": ["mcp__my.srv__get data"]}});
    let r = run_with(&[("my.srv", stub(pages.clone()))], &[("mcp__my_srv__get_data", json!({}))], &BYPASS, settings);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__my_srv__x"]));
    assert_eq!(r.received("my.srv", "tools/call").len(), 0);

    let deny = ["--disallowedTools", "mcp__my.srv__x", BYPASS[0], BYPASS[1]];
    let r = run(&[("my.srv", stub(pages))], &[("mcp__my_srv__x", json!({}))], &deny);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__my_srv__get_data"]));
    assert_eq!(r.received("my.srv", "tools/call").len(), 0);
}

/// AC-287-09: only anchored allow rules without a specifier approve calls.
#[test]
fn ac09_allow_rules() {
    let calls = |rule: &str| {
        let call = [("mcp__t__echo", json!({"text": "hi"}))];
        run(&[("t", stub(json!({})))], &call, &["--allowedTools", rule]).received("t", "tools/call").len()
    };
    for rule in ["mcp__t__*", "mcp__t", "mcp__t__echo"] {
        assert_eq!(calls(rule), 1, "{rule}");
    }
    for rule in ["mcp__*", "mcp__t__echo(text:hi)"] {
        assert_eq!(calls(rule), 0, "{rule}");
    }
}

/// AC-287-10: parameter-level deny rules (SA-272) apply to individual tools.
#[test]
fn ac10_parameter_level_deny() {
    let args = ["--disallowedTools", "mcp__t__echo(text:secret*)", BYPASS[0], BYPASS[1]];
    let calls = [("mcp__t__echo", json!({"text": "secret1"})), ("mcp__t__echo", json!({"text": "ok"}))];
    let r = run(&[("t", stub(json!({})))], &calls, &args);
    assert_eq!(r.tool_result(1)["is_error"], true);
    let received = r.received("t", "tools/call");
    assert_eq!(received.len(), 1);
    assert_eq!(received[0]["params"]["arguments"]["text"], "ok");
}

/// AC-287-11: tools whose normalized names collide are all left out.
#[test]
fn ac11_colliding_names_are_not_registered() {
    let r = run(&[("t", stub(json!({"STUB_PAGES": r#"[["a.b","a_b","ok"]]"#})))], &[], &[]);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__ok"]));
    let conflict = r.stderr.lines().find(|l| l.contains("mcp__t__a_b")).unwrap_or("");
    assert!(conflict.contains("'a.b'") && conflict.contains("'a_b'"), "{}", r.stderr);

    let servers = [("s.x", stub(json!({}))), ("s_x", stub(json!({})))];
    let r = run(&servers, &[], &[]);
    assert_eq!(r.mcp_tools(0), with_resources(&[]));
    assert!(r.stderr.contains("'s.x'") && r.stderr.contains("'s_x'"), "{}", r.stderr);
}

/// AC-287-12: `list_changed` updates the tools offered in later requests.
#[test]
fn ac12_list_changed_adds_the_new_tool() {
    let calls = [("mcp__t__echo", json!({})), ("mcp__t__extra", json!({}))];
    let r = run(&[("t", stub(json!({"STUB_CHANGE": "extra"})))], &calls, &BYPASS);
    assert_eq!(r.mcp_tools(0), with_resources(&["mcp__t__echo"]));
    assert_eq!(r.mcp_tools(1), with_resources(&["mcp__t__echo", "mcp__t__extra"]));
    assert_eq!(r.received("t", "tools/call")[1]["params"]["name"], "extra");
}

/// FR-287-11: a failing refresh keeps the previous tools; deny rules still apply to new ones.
#[test]
fn list_changed_failure_and_deny() {
    let env = json!({"STUB_CHANGE": "extra", "STUB_CHANGE_FAILS": "1"});
    let r = run(&[("t", stub(env))], &[("mcp__t__echo", json!({}))], &BYPASS);
    assert_eq!(r.mcp_tools(1), with_resources(&["mcp__t__echo"]));
    assert!(r.stderr.contains("STUB-LIST-ERROR"), "{}", r.stderr);

    let args = ["--disallowedTools", "mcp__t__extra", BYPASS[0], BYPASS[1]];
    let r = run(&[("t", stub(json!({"STUB_CHANGE": "extra"})))], &[("mcp__t__echo", json!({}))], &args);
    assert_eq!(r.mcp_tools(1), with_resources(&["mcp__t__echo"]));
}

/// NFR-287-03 (Messages API: 128) and no cap on the number of tools.
#[test]
fn name_length_is_limited_but_not_the_tool_count() {
    let fits = "a".repeat(128 - "mcp__t__".len());
    let mut page: Vec<String> = (0..80).map(|i| format!("t{i}")).collect();
    page.extend([fits.clone(), format!("{fits}b")]);
    let r = run(&[("t", stub(json!({"STUB_PAGES": json!([page]).to_string()})))], &[], &[]);
    let names = r.mcp_tools(0);
    assert_eq!(names.len(), 2 + 81);
    assert!(names.contains(&format!("mcp__t__{fits}")));
    assert!(r.stderr.lines().any(|l| l.contains(&format!("'{fits}b'")) && l.contains("129") && l.contains("128")), "{}", r.stderr);
}

/// FR-287-08 / OQ-2: resources through the two Claude Code tools.
#[test]
fn resource_tools_list_and_read() {
    let calls = [
        ("ListMcpResourcesTool", json!({})),
        ("ReadMcpResourceTool", json!({"server": "t", "uri": "mem://one"})),
        ("ReadMcpResourceTool", json!({"server": "nope", "uri": "x"})),
    ];
    let args = ["--strict-mcp-config", BYPASS[0], BYPASS[1]];
    let r = run(&[("t", stub(json!({})))], &calls, &args);
    let listed = r.tool_result(1).to_string();
    assert!(listed.contains("mem://one") && listed.contains("server"), "{listed}");
    assert!(r.tool_result(2).to_string().contains("RES-BODY"));
    let refused = r.tool_result(3);
    assert!(refused["is_error"] == true && refused.to_string().contains("strict-mcp-config"), "{refused}");
}

/// NFR-287-02: servers start in parallel (each answers only once all four have
/// started); the tool order does not depend on who finishes first.
#[test]
fn servers_start_in_parallel_with_a_fixed_order() {
    let server = |delay: &str| stub(json!({"STUB_BARRIER": "4", "STUB_DELAY": delay}));
    let servers = [("a", server("0.6")), ("b", server("0.4")), ("c", server("0.2")), ("d", server("0"))];
    let r = run(&servers, &[], &[]);
    let order: Vec<String> = r.tool_names(0).into_iter().filter(|n| n.starts_with("mcp__")).collect();
    assert_eq!(order, ["mcp__a__echo", "mcp__b__echo", "mcp__c__echo", "mcp__d__echo"], "{}", r.stderr);
}

/// `--permission-prompt-tool` no longer depends on the generic tool and accepts normalized names.
#[test]
fn permission_prompt_tool_with_a_normalized_name() {
    let env = json!({"STUB_PAGES": r#"[["ask me"]]"#});
    let args = ["--permission-prompt-tool", "mcp__p_x__ask_me"];
    let r = run(&[("p.x", stub(env))], &[("bash", json!({"command": "touch made"}))], &args);
    let calls = r.received("p.x", "tools/call");
    assert_eq!(calls.len(), 1, "{}", r.stderr);
    assert_eq!(calls[0]["params"]["name"], "ask me");
}
