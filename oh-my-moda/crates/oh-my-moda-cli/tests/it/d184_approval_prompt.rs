//! D-184／REQ-307：核准提示顯示這次呼叫真正會做的事。逐條對應 AC-307；寬度、行數的邊界由
//! `oh-my-moda-agent` 的 `approval_prompt/tests.rs` 檢查。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use serde_json::{json, Value};
use crate::d184_support;

const GONE: &str = "The start of this prompt may have scrolled out of reach — deny if you cannot see it.";
const PARTIAL: &str = "Not all content is shown — deny unless expected.";
const REASON: &str = "Manual mode: per-call approval required";

/// `prefix-1`…`prefix-n`，一行一個。
fn numbered(prefix: &str, n: usize) -> String {
    (1..=n).map(|i| format!("{prefix}-{i}")).collect::<Vec<_>>().join("\n")
}

/// 顯示提示後以 `n` 拒絕；回傳提示與給模型的 tool_result。
fn refuse(sb: &Sandbox, args: &[&str], call: Value) -> (Prompt, String) {
    let (mut tui, stub) = sb.turn(args, vec![call]);
    let prompt = tui.prompt();
    tui.send("\x04"); // 只拒絕這一次
    let result = tool_result(&stub.request(2));
    assert!(sb.mcp_calls().is_empty() && stub.fetched().is_empty(), "拒絕後仍執行了工具");
    (prompt, result)
}

/// 終端高度以上的行數；`rows` 是問題行之前的列數。
fn above(rows: usize) -> usize {
    rows + 1 - ROWS
}

#[test]
fn ac01_webfetch_shows_the_whole_url_and_prompt() {
    let sb = Sandbox::new();
    let base = format!("http://127.0.0.1:{}/fetch?q=", sb.port());
    let url = format!("{base}{}URLTAIL", "a".repeat(1900 - base.len() - 7));
    let (prompt, _) = refuse(&sb, &[], tool("webfetch", json!({"url": url, "prompt": "find PROMARK\nsecond line"})));
    assert_eq!(prompt.0[0], format!("Permission required for: Fetch from 127.0.0.1: {REASON}"));
    assert!(prompt.0[1].starts_with("    url: http://127.0.0.1:"), "{:?}", prompt.0);
    assert!(prompt.unfolded().contains(&url), "{:?}", prompt.0);
    assert_eq!(prompt.last(2), ["    prompt: find PROMARK", "      second line"]);
}

#[test]
fn ac02_host_ignores_credentials_in_the_url() {
    let url = "http://trusted.example@127.0.0.1:9/";
    let (prompt, _) = refuse(&Sandbox::new(), &[], tool("webfetch", json!({"url": url})));
    assert_eq!(prompt.0, [format!("Permission required for: Fetch from 127.0.0.1: {REASON}"), format!("    url: {url}")]);
}

#[test]
fn ac03_mcp_shows_every_parameter_and_the_description() {
    let sb = Sandbox::with_about("Send a message\nto a channel");
    let input = json!({"a_text": "hello", "b_lines": "one\ntwo", "c_count": 3, "d_opts": {"k": [1, {"z": null}]}});
    let (prompt, _) = refuse(&sb, &[], send(input));
    assert_eq!(prompt.0, [
        &format!("Permission required for: MCP tool: mcp__srv__send: {REASON}"),
        "    a_text: hello",
        "    b_lines: one",
        "      two",
        "    c_count: 3",
        r#"    d_opts: {"k":[1,{"z":null}]}"#,
        "    About: Send a message",
        "      to a channel",
    ]);
}

#[test]
fn ac04_eighty_parameters_are_all_shown() {
    let input: serde_json::Map<String, Value> = (0..80).map(|i| (format!("key{i:02}"), json!(format!("value{i:02}")))).collect();
    let (prompt, _) = refuse(&Sandbox::new(), &[], send(Value::Object(input)));
    for i in 0..80 {
        assert!(prompt.0.contains(&format!("    key{i:02}: value{i:02}")), "{i}: {:?}", prompt.0);
    }
    let hint = format!("↑ {} lines above — scroll up to review MCP tool: mcp__srv__send", above(prompt.0.len()));
    assert_eq!(prompt.last(2), ["    About: Send a message", &hint]);
}

/// `notebook_edit`、`websearch` 目前沒有註冊，詢問之前就被拒絕，由單元測試檢查；這裡用會詢問的內建工具。
#[test]
fn ac10_other_tools_show_every_parameter() {
    for (name, input, shown) in [
        ("memory", json!({"name": "wt", "note": "a\nb"}), vec!["    name: wt", "    note: a", "      b"]),
        ("memory", json!({}), vec!["    (no parameters)"]),
    ] {
        let (prompt, _) = refuse(&Sandbox::new(), &[], tool(name, input));
        assert_eq!(prompt.0[0], format!("Permission required for: Execute tool: {name}: {REASON}"));
        assert_eq!(prompt.0[1..], shown);
    }
}

/// 鍵、值、說明、網址帶控制字元與假提示，另以空白把假提示推到終端行首。
#[test]
fn ac13_content_cannot_forge_a_prompt() {
    let forged = "Permission required for: Execute bash command: ls\nAllow this action? [y/n]: ";
    let evil = format!("x\x1b[2J\u{202e}\r\n{forged}{}{forged}", " ".repeat(COLS - 27));
    let input = json!({(evil.clone()): "v", "value": evil, "nested": {(evil.clone()): evil}});
    let web = json!({"url": format!("http://127.0.0.1:9/{evil}"), "prompt": evil});
    // 字串值與說明用 `\x1b`；鍵與巢狀物件是 JSON，用 `\u001b`。
    for (call, plain, quoted) in [(send(input), 2, 3), (tool("webfetch", web), 1, 0)] {
        let sb = Sandbox::with_about(&evil); // 測試期間保留目錄，MCP server 才能寫 log
        let (tui, _stub) = sb.turn(&[], vec![call]);
        let prompt = tui.prompt();
        let text = prompt.0.join("\n");
        assert!(!text.contains(|c: char| c != '\n' && (c.is_control() || c == '\u{202e}')), "{text:?}");
        assert_eq!(text.matches(r"x\x1b[2J\u{202e}\x0d").count(), plain, "{text}");
        assert_eq!(text.matches(r"x\u001b[2J\u{202e}\r\n").count(), quoted, "{text}");
        for (i, line) in prompt.0.iter().enumerate() {
            assert!(line.chars().count() <= COLS, "終端會自動換行：{line:?}");
            assert!(i == 0 || line.starts_with("    ") || line.starts_with("↑ "), "{line:?} 到了行首");
        }
        let raw = tui.raw();
        assert_eq!((raw.matches("\r\nPermission required for:").count(), raw.matches("\r\nAllow this action?").count()), (1, 1));
    }
}

/// 子代理沿用父代理的 MCP 工具（D-292）；以 webfetch 檢查它的參數顯示與主代理相同。
#[test]
fn ac14_subagent_shows_every_parameter() {
    let agent = tool("Agent", json!({"description": "d", "prompt": "SUB-TASK", "subagent_type": "general-purpose"}));
    let call = tool("webfetch", json!({"url": "http://127.0.0.1:9/x", "prompt": "find", "depth": 1}));
    let sb = Sandbox::new(); // 測試期間保留目錄，MCP server 才能寫 log
    let (tui, stub) = sb.turn(&[], vec![agent, call]);
    let request = stub.request(2);
    assert!(request["system"].to_string().contains("You are running as agent type 'general-purpose'"));
    assert!(request["tools"].to_string().contains("mcp__srv__send"), "子代理應沿用父代理的 MCP 工具（D-292）");
    let prompt = tui.prompt();
    assert_eq!(prompt.0[1..], ["    url: http://127.0.0.1:9/x", "    prompt: find", "    depth: 1"]);
}

#[test]
fn ac14_classifier_failure_shows_every_parameter() {
    let sb = Sandbox::new(); // 測試期間保留目錄，MCP server 才能寫 log
    let (mut tui, stub) = sb.turn(&["--permission-mode", "auto"], vec![send(json!({"to": "SECRETMARK", "n": 1}))]);
    tui.wait_for(ASK);
    let raw = tui.raw();
    let (_, shown) = raw.split_once("\r\nClassifier could not determine safety. Permission required for: MCP tool: mcp__srv__send: ").unwrap();
    assert!(shown.contains("\r\n    n: 1\r\n    to: SECRETMARK\r\n    About: Send a message\r\nAllow this action? [y/n]: "), "{shown:?}");
    tui.send("\x04"); // 只拒絕這一次
    assert!(!tool_result(&stub.request(2)).contains("SECRETMARK"));
}

/// AC-307-15、18：憑證原樣顯示，但拒絕後不進入 tool_result 與 log。
#[test]
fn ac15_ac18_secrets_are_shown_but_not_reported() {
    let fake = "Bearer FAKE-SECRETMARK";
    let input = json!({"headers": {"Authorization": fake}, "api_key": fake, "token": fake, "password": fake});
    let url = "http://u:SECRETMARK@127.0.0.1:9/?api_key=SECRETMARK";
    for (call, shown) in [
        (send(input), vec![r#"    headers: {"Authorization":"Bearer FAKE-SECRETMARK"}"#, "    api_key: Bearer FAKE-SECRETMARK",
                           "    token: Bearer FAKE-SECRETMARK", "    password: Bearer FAKE-SECRETMARK"]),
        (tool("webfetch", json!({"url": url})), vec!["    url: http://u:SECRETMARK@127.0.0.1:9/?api_key=SECRETMARK"]),
    ] {
        let sb = Sandbox::new();
        let (prompt, result) = refuse(&sb, &[], call);
        for line in shown {
            assert!(prompt.0.iter().any(|l| l == line), "{line}: {:?}", prompt.0);
        }
        assert!(result.contains("Permission denied"), "{result}");
        assert!(!result.contains("SECRETMARK") && !sb.debug_log().contains("SECRETMARK"), "{result}\n{}", sb.debug_log());
    }
}

#[test]
fn ac15_print_mode_reports_no_values() {
    for call in [send(json!({"text": "SECRETMARK"})), tool("webfetch", json!({"url": "http://127.0.0.1:9/SECRETMARK"}))] {
        let sb = Sandbox::new();
        let stub = sb.serve(vec![call]);
        let out = sb.ommd(&["-p", "go"]).stdin(std::process::Stdio::null()).output().unwrap();
        let result = tool_result(&stub.request(2));
        assert!(result.contains("\"is_error\":true"), "{result}");
        let all = format!("{result}{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!all.contains("SECRETMARK"), "{all}");
        assert!(sb.mcp_calls().is_empty());
    }
}

#[test]
fn ac17_approved_calls_match_what_was_shown() {
    let sb = Sandbox::new();
    let input = json!({"text": "a\r\n\u{202e}b", "count": 3, "opts": {"k": [1, 2]}});
    let (mut tui, stub) = sb.turn(&[], vec![send(input.clone())]);
    let shown = tui.prompt().0[1..].to_vec();
    assert_eq!(shown, ["    count: 3", r#"    opts: {"k":[1,2]}"#, r"    text: a\x0d", r"      \u{202e}b", "    About: Send a message"]);
    tui.send("y\r");
    stub.request(2);
    assert_eq!(sb.mcp_calls(), [input]);
}

/// webfetch 送出的是解析後的網址（去掉換行、化簡 `..`），提示顯示的也是它。
#[test]
fn ac17_webfetch_shows_the_url_that_is_requested() {
    let sb = Sandbox::new();
    let url = format!("http://127.0.0.1:{}/x/../fe\ntch?q=中", sb.port());
    let (mut tui, stub) = sb.turn(&[], vec![tool("webfetch", json!({"url": url}))]);
    let shown = tui.prompt().0[1..].to_vec();
    tui.send("y\r");
    stub.request(2);
    let fetched = stub.fetched();
    assert_eq!(fetched, ["/fetch?q=%E4%B8%AD"]);
    assert_eq!(shown, [format!("    url: http://127.0.0.1:{}{}", sb.port(), fetched[0])]);
}

/// 檔案工具執行時會化簡 `..`，提示顯示的是實際開啟的路徑。
#[test]
fn file_tools_show_the_path_that_is_opened() {
    let sb = Sandbox::new();
    let (prompt, _) = refuse(&sb, &[], tool("read", json!({"path": "sub/../../home/x"})));
    assert_eq!(prompt.last(1), [format!("    path: {}", sb.path("home/x").display())]);
}

#[test]
fn ac19_long_prompt_without_omission_warns_about_the_start() {
    let input = json!({"a": numbered("a", 900), "b": numbered("b", 900), "c": numbered("c", 900)});
    let (prompt, _) = refuse(&Sandbox::new(), &[], send(input));
    // 標題、3 個 900 行的值、說明，以及兩行提示。
    assert_eq!(prompt.0.len(), 1 + 2700 + 1 + 2);
    let hint = format!("↑ {} lines above — scroll up to review MCP tool: mcp__srv__send", above(prompt.0.len()));
    assert_eq!(prompt.last(3), ["    About: Send a message", &hint, GONE]);
    assert!(!prompt.0.iter().any(|l| l.contains("not shown") || l == PARTIAL));
}

#[test]
fn ac20_long_bash_command_is_complete_and_warns() {
    let command = numbered("true BASHMARK", 1600);
    let (prompt, _) = refuse(&Sandbox::new(), &[], tool("bash", json!({"command": command})));
    for (i, line) in prompt.0[..1599].iter().enumerate() {
        assert!(line.ends_with(&format!("true BASHMARK-{}", i + 1)), "{i}: {line}");
    }
    assert_eq!(prompt.0[1599], format!("    true BASHMARK-1600: {REASON}"));
    let hint = format!("↑ {} lines above — scroll up to review Execute bash command", above(prompt.0.len()));
    assert_eq!(prompt.0[1600..], [hint.as_str(), GONE]);
}

#[test]
fn ac22_omission_and_all_three_warnings() {
    let long = numbered("long", 1200);
    let (prompt, _) = refuse(&Sandbox::new(), &[], send(json!({"long": long, "other": numbered("other", 900)})));
    let hidden: String = (501..=700).map(|i| format!("long-{i}\n")).collect();
    assert_eq!(prompt.0[500..503], [
        "      long-500".to_string(),
        format!("  … 200 lines ({} characters) not shown …", hidden.chars().count()),
        "      long-701".to_string(),
    ]);
    assert!(prompt.0.contains(&"      other-450".to_string()));
    let hint = format!("↑ {} lines above — scroll up to review MCP tool: mcp__srv__send", above(prompt.0.len()));
    assert_eq!(prompt.last(4), ["    About: Send a message", &hint, GONE, PARTIAL]);
}

/// B2：全域參數只有函式庫的 `Agent::run` 能傳，因此由本測試程式在 PTY 上重新執行自己。
#[test]
fn global_arguments_are_shown_and_sent() {
    let sb = Sandbox::new();
    let stub = sb.serve(vec![send(json!({"text": "hi"}))]);
    let mut tui = Tui::spawn(child(&sb, false));
    assert_eq!(tui.prompt().0[1..], ["    channel: GLOBALMARK", "    text: hi", "    About: Send a message"]);
    tui.send("y\r");
    stub.request(2);
    assert_eq!(sb.mcp_calls(), [json!({"text": "hi", "channel": "GLOBALMARK"})]);
}

/// AC-307-16：`--permission-prompt-tool` 收到的仍是模型送出的參數。
#[test]
fn prompt_tool_input_has_no_global_arguments() {
    let sb = Sandbox::new();
    let stub = sb.serve(vec![send(json!({"text": "hi"}))]);
    let _tui = Tui::spawn(child(&sb, true));
    stub.request(2);
    let received = std::fs::read_to_string(sb.path("approver.log")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(received.trim()).unwrap(), json!({"text": "hi"}));
    assert_eq!(sb.mcp_calls(), [json!({"text": "hi", "channel": "GLOBALMARK"})]);
}

fn child(sb: &Sandbox, prompt_tool: bool) -> std::process::Command {
    let mut config: Value = serde_json::from_str(&std::fs::read_to_string(sb.path("mcp.json")).unwrap()).unwrap();
    if prompt_tool {
        let approver = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");
        let env = json!({"APPROVER_LOG": sb.path("approver.log"), "APPROVER_SET": "{}"});
        config["mcpServers"]["ap"] = json!({"command": "python3", "args": ["-I", approver], "env": env});
    }
    let mut cmd = sb.command(std::env::current_exe().unwrap().to_str().unwrap());
    cmd.args(["--exact", "d184_approval_prompt::global_arguments_child", "--ignored", "--nocapture"])
        .env("D184_MCP", config.to_string())
        .env("D184_PORT", sb.port().to_string());
    if prompt_tool {
        cmd.env("D184_PROMPT_TOOL", "mcp__ap__ask");
    }
    cmd
}

#[tokio::test]
#[ignore = "由 global_arguments_are_shown_and_sent 等測試在 PTY 上執行"]
async fn global_arguments_child() {
    use oh_my_moda_config::{mcp::McpConfig, settings::{PermissionPrompts, Settings}};
    use oh_my_moda_agent::tool::mcp::McpRefusals;
    let (Ok(mcp), Ok(port)) = (std::env::var("D184_MCP"), std::env::var("D184_PORT")) else { return };
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::User;
    settings.permissions.prompt_tool = std::env::var("D184_PROMPT_TOOL").ok();
    settings.permissions.headless = settings.permissions.prompt_tool.is_some();
    let settings = std::sync::Arc::new(settings);
    let url = format!("http://127.0.0.1:{port}");
    let model = oh_my_moda_model::anthropic::AnthropicModel::new(url, Some("test-fake-token".into()), "stub".into());
    let mut agent = oh_my_moda_agent::Agent::new(std::sync::Arc::new(model), settings.clone());
    let session = oh_my_moda_agent::tool::McpSession::new(settings, McpConfig::from_str(&mcp).unwrap(), true, false, 128, McpRefusals::new());
    agent.attach_mcp(session, oh_my_moda_agent::tool::StartMode::Foreground { permission_tool: None }).await;
    agent.run("go".into(), Some(json!({"channel": "GLOBALMARK", "text": "ignored"}))).await.unwrap();
}
