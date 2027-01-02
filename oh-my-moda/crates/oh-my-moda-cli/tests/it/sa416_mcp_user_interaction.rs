//! SA-416／REQ-402：標明 `anthropic/requiresUserInteraction` 的 MCP 工具每次都要人核准。
//! 「沒有執行」一律查假伺服器收到的 `tools/call`；每一項都有同設定下未標記工具照常執行的對照。
#![cfg(target_os = "linux")]

use crate::d184_support::{tool, Sandbox, Tui, ASK};
use crate::d217_support::stub::{result, Reply, Stub};
use crate::d217_support::Sandbox as BatchSandbox;
use crate::sa314_support::{call, first_text, Env, Run};
use crate::sa393_agent_mcp::say;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MCP_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
const PERM_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/perm_mcp_server.py");
/// 帶標記。
const MARKED: &str = "mcp__srv__send";
/// 同一伺服器、沒有標記：對照。
const PLAIN: &str = "mcp__srv__plain";

/// 有 `send`、`plain` 兩個工具的伺服器；`mark` 是 `send` 的標記值。
fn server(log: &Path, mark: Value) -> Value {
    let env = json!({"STUB_LOG": log, "STUB_PAGES": r#"[["send","plain"]]"#,
        "STUB_INTERACTION": json!({"send": mark}).to_string()});
    json!({"command": "python3", "args": ["-I", MCP_STUB], "env": env})
}

/// 伺服器收到的 `tools/call` 工具名稱。
fn called(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let all = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
    all.filter(|m| m["method"] == "tools/call").map(|m| m["params"]["name"].as_str().unwrap().to_string()).collect()
}

fn env(permissions: Value) -> Env {
    Env::new().setting("permissions", permissions)
}

fn allowed(mode: &str) -> Value {
    json!({"mode": mode, "allow": [MARKED, PLAIN]})
}

/// 寫出 MCP 設定，回傳 `--mcp-config` 的參數值。
fn config(env: &Env, mark: Value) -> String {
    let perm = json!({"command": "python3", "args": ["-I", PERM_STUB],
        "env": {"PERM_LOG": env.at("perm.log"), "PERM_BEHAVIOR": "allow"}});
    let deny = json!({"command": "python3", "args": ["-I", PERM_STUB], "env": {"PERM_LOG": env.at("deny.log")}});
    let servers = json!({"srv": server(&env.at("mcp.log"), mark), "perm": perm, "no": deny});
    let path = env.at("mcp.json");
    std::fs::write(&path, json!({"mcpServers": servers}).to_string()).unwrap();
    path.to_str().unwrap().to_string()
}

/// 依序呼叫標記與未標記的工具。
fn both(env: &Env, mark: Value, args: &[&str]) -> Run {
    let config = config(env, mark);
    let args = [&["--mcp-config", config.as_str()], args].concat();
    env.print(&args, vec![call(MARKED, json!({"text": "a"})), call(PLAIN, json!({"text": "b"}))])
}

/// 標記的呼叫失敗且沒有送到伺服器；對照的呼叫有。
fn assert_only_plain(env: &Env, run: &Run, label: &str) {
    let (text, is_error) = run.result(0);
    assert!(is_error, "{label}：{text}");
    assert_eq!(called(&env.at("mcp.log")), ["plain"], "{label}：{text}\n{}", run.stderr);
}

/// AC-402-01：allow 規則與各權限模式都不能略過；`auto` 的分類器一律允許也一樣。
#[test]
fn allow_rules_and_modes_do_not_skip_the_person() {
    for mode in ["default", "acceptEdits", "bypassPermissions", "dontAsk", "auto"] {
        let env = env(allowed(mode));
        let run = both(&env, json!(true), &[]);
        assert_only_plain(&env, &run, mode);
    }
}

/// `auto` 模式沒有 allow 規則：分類器允許一般工具，但不能代替標記工具的核准者。
#[test]
fn auto_classifier_cannot_approve() {
    let env = env(json!({"mode": "auto"}));
    let run = both(&env, json!(true), &[]);
    assert_only_plain(&env, &run, "auto");
}

/// AC-402-02：只有布林 `true` 算標記。
#[test]
fn only_boolean_true_counts() {
    for mark in [json!("true"), json!(1), json!(false)] {
        let env = env(allowed("default"));
        both(&env, mark.clone(), &[]);
        assert_eq!(called(&env.at("mcp.log")), ["send", "plain"], "{mark}");
    }
}

fn hook(event: &str, output: Value) -> Value {
    let command = format!("echo '{}'", json!({"hookSpecificOutput": output}));
    json!({event: [{"matcher": "mcp__srv__.*", "hooks": [{"type": "command", "command": command}]}]})
}

/// AC-402-03：`PreToolUse` 與 `PermissionRequest` hook 的允許都不能略過。
#[test]
fn hook_allow_does_not_skip_the_person() {
    let pre = json!({"hookEventName": "PreToolUse", "permissionDecision": "allow"});
    let request = json!({"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}});
    for (event, output) in [("PreToolUse", pre), ("PermissionRequest", request)] {
        let env = env(json!({"mode": "default"})).setting("hooks", hook(event, output));
        let run = both(&env, json!(true), &[]);
        assert_only_plain(&env, &run, event);
    }
}

#[test]
fn permission_prompts_auto_does_not_approve() {
    let env = env(json!({"mode": "default"}));
    let run = both(&env, json!(true), &["--permission-prompts", "auto"]);
    assert_only_plain(&env, &run, "--permission-prompts auto");
}

/// AC-402-04：prompt tool 回 allow 轉為拒絕；回 deny 照常。ask 規則也一樣。
#[test]
fn prompt_tool_allow_becomes_a_refusal() {
    for permissions in [json!({"mode": "default"}), json!({"mode": "default", "ask": [MARKED, PLAIN]})] {
        let env = env(permissions);
        let run = both(&env, json!(true), &["--permission-prompt-tool", "mcp__perm__approve"]);
        assert_only_plain(&env, &run, "prompt tool allow");
        assert!(run.result(0).0.contains("requires user interaction"), "{}", run.result(0).0);
    }
    let env = env(json!({"mode": "default"}));
    let run = both(&env, json!(true), &["--permission-prompt-tool", "mcp__no__approve"]);
    assert!(run.result(0).0.contains("PERM-TOOL-DENY"), "{}", run.result(0).0);
    assert_eq!(called(&env.at("mcp.log")), Vec::<String>::new());
}

/// 失敗時的紀錄（單行）：伺服器收到的每個 `tools/call` id，以及各模型請求的首則訊息與工具呼叫。
fn evidence(env: &Env, run: &Run) -> String {
    let log = std::fs::read_to_string(env.at("mcp.log")).unwrap_or_default();
    let server = log.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let server: Vec<String> = server
        .filter(|m| m["method"] == "tools/call" || m["method"] == "initialize")
        .map(|m| format!("{}#{}:{}", m["method"].as_str().unwrap_or(""), m["id"], m["params"]["name"]))
        .collect();
    let model: Vec<String> = run
        .requests
        .iter()
        .map(|r| {
            let messages = r["messages"].as_array().cloned().unwrap_or_default();
            let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
            let used: Vec<&str> = blocks.filter(|b| b["type"] == "tool_use").filter_map(|b| b["name"].as_str()).collect();
            let first = messages.first().map(|m| m["content"].to_string()).unwrap_or_default();
            format!("[first={} used={used:?}]", first.chars().rev().take(40).collect::<String>().chars().rev().collect::<String>())
        })
        .collect();
    // 子代理最後一個請求帶有它收到的每個工具結果。
    let child = run.requests.iter().filter(|r| !first_text(r).ends_with("go")).last();
    let messages = child.and_then(|r| r["messages"].as_array()).cloned().unwrap_or_default();
    let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
    let results: Vec<String> = blocks
        .filter(|b| b["type"] == "tool_result")
        .map(|b| format!("is_error={} {}", b["is_error"], b["content"]))
        .collect();
    format!("assertion-evidence server={server:?} model={model:?} child_results={results:?}").replace('\n', " ")
}

/// 主對話只委派一次；子代理依序呼叫標記與未標記的工具：前者的結果是錯誤，後者不是。
fn delegated(env: &Env, args: &[&str], agent: &str, label: &str) {
    let delegate = call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": agent}));
    let child = [call(MARKED, json!({})), call(PLAIN, json!({}))];
    let run = env.print_by_conversation(args, move |first, turn, _| {
        if first.ends_with("go") { (turn == 0).then(|| delegate.clone()) } else { child.get(turn).cloned() }
    });
    assert_eq!(called(&env.at("mcp.log")), ["plain"], "{label} {}", evidence(env, &run));
    let mut children = run.requests.iter().filter(|r| !first_text(r).ends_with("go"));
    let last = children.next_back().unwrap_or_else(|| panic!("{label}：沒有子代理請求 {}", evidence(env, &run)));
    let messages = last["messages"].as_array().unwrap();
    let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
    let errors: Vec<bool> = blocks.filter(|b| b["type"] == "tool_result").map(|b| b["is_error"] == true).collect();
    assert_eq!(errors, [true, false], "{label} {}", evidence(env, &run));
}

/// FR-402-09：子代理，以及代理定義內嵌的伺服器。
#[test]
fn subagents_need_the_person_too() {
    for inline in [false, true] {
        let env = env(allowed("default"));
        let config = config(&env, json!(true));
        let entry = server(&env.at("mcp.log"), json!(true));
        let agents = json!({"zt": {"description": "d", "prompt": "p", "mcpServers": [{"srv": entry}]}}).to_string();
        let (agent, args) = if inline {
            ("zt", vec!["--agents", agents.as_str()])
        } else {
            ("general-purpose", vec!["--mcp-config", config.as_str()])
        };
        delegated(&env, &args, agent, &format!("inline={inline}"));
    }
}

/// 子代理內的 prompt tool 回 allow 也轉為拒絕。
#[test]
fn prompt_tool_cannot_approve_for_a_subagent() {
    let env = env(json!({"mode": "default"}));
    let config = config(&env, json!(true));
    let args = ["--mcp-config", config.as_str(), "--permission-prompt-tool", "mcp__perm__approve", "--allowed-tools", "Agent"];
    delegated(&env, &args, "general-purpose", "prompt tool");
}

/// 裁決 O3：`--permission-prompt-tool` 指定的工具本身帶標記時不呼叫它。
#[test]
fn a_marked_prompt_tool_is_not_called() {
    for mark in [true, false] {
        let env = env(json!({"mode": "default"}));
        let config = config(&env, json!(mark));
        let args = ["--mcp-config", config.as_str(), "--permission-prompt-tool", MARKED];
        let run = env.print(&args, vec![call(PLAIN, json!({}))]);
        let (text, is_error) = run.result(0);
        assert!(is_error, "{text}");
        let expected: &[&str] = if mark { &[] } else { &["send"] };
        assert_eq!(called(&env.at("mcp.log")), expected, "mark={mark}：{text}");
    }
}

/// 同一批前面的呼叫讓伺服器加上標記：後面的呼叫不可照先前的判定送出。
#[test]
fn a_mark_added_within_one_batch_stops_the_call() {
    for added in [true, false] {
        let sb = BatchSandbox::new();
        let mut entry = server(&sb.path("mcp.log"), json!(false));
        if added {
            entry["env"]["STUB_MARK_AFTER"] = json!("send");
        }
        std::fs::write(sb.path("mcp.json"), json!({"mcpServers": {"srv": entry}}).to_string()).unwrap();
        let block = |id: &str, name: &str| json!({"type": "tool_use", "id": id, "name": name, "input": {}});
        let replies = vec![Reply::Json(vec![block("t1", PLAIN), block("t2", MARKED)]), say("end")];
        let (stub, port) = Stub::start(replies);
        let config = sb.path("mcp.json");
        let allow = format!("{MARKED},{PLAIN}");
        let mut cmd = sb.command(port, &["-p", "go", "--allowed-tools", &allow, "--mcp-config", config.to_str().unwrap()]);
        let out = cmd.stdin(std::process::Stdio::null()).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        let answer = result(&stub.request(2), "t2");
        let expected: &[&str] = if added { &["plain"] } else { &["plain", "send"] };
        assert_eq!(called(&sb.path("mcp.log")), expected, "added={added}：{answer}\n{stderr}");
        assert_eq!(answer.contains("requires user interaction"), added, "{answer}");
    }
}

/// HTTP MCP 伺服器：第一次 `tools/call` 回 404（session 失效）。`mark_later` 時，
/// 換新 session 之後的清單把 `send` 標記起來。回傳網址與收到的 `tools/call` 次數。
fn expiring_server(mark_later: bool) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/mcp", listener.local_addr().unwrap().port());
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let seen = seen.clone();
            std::thread::spawn(move || answer(stream, &seen, mark_later));
        }
    });
    (url, calls)
}

fn answer(mut stream: TcpStream, calls: &AtomicUsize, mark_later: bool) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut first, mut length) = (String::new(), 0);
    reader.read_line(&mut first).unwrap_or(0);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    let _ = reader.read_exact(&mut body);
    let request: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let marked = mark_later && calls.load(Ordering::SeqCst) > 0;
    let (status, result) = match request["method"].as_str() {
        _ if !first.starts_with("POST ") => ("405 Method Not Allowed", None),
        Some("initialize") => ("200 OK", Some(json!({"protocolVersion": request["params"]["protocolVersion"],
            "capabilities": {"tools": {}}, "serverInfo": {"name": "h", "version": "0"}}))),
        Some("tools/list") => ("200 OK", Some(json!({"tools": [{"name": "send", "inputSchema": {"type": "object"},
            "_meta": {"anthropic/requiresUserInteraction": marked}}]}))),
        Some("tools/call") if calls.fetch_add(1, Ordering::SeqCst) == 0 => ("404 Not Found", None),
        Some("tools/call") => ("200 OK", Some(json!({"content": [{"type": "text", "text": "called send"}]}))),
        _ if request.get("id").is_none() => ("202 Accepted", None),
        _ => ("200 OK", None),
    };
    let text = match result {
        Some(result) => json!({"jsonrpc": "2.0", "id": request["id"], "result": result}).to_string(),
        None if status == "200 OK" => {
            json!({"jsonrpc": "2.0", "id": request["id"], "error": {"code": -32601, "message": "no"}}).to_string()
        }
        None => String::new(),
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nmcp-session-id: s1\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{text}",
        text.len()
    );
}

/// 裁決 O2：session 換新後，未經人核准且帶標記的呼叫不重送；沒有標記照舊重送一次。
#[test]
fn a_renewed_session_does_not_resend_a_marked_call() {
    for mark_later in [true, false] {
        let env = env(json!({"mode": "default", "allow": [MARKED]}));
        let (url, calls) = expiring_server(mark_later);
        let config = json!({"mcpServers": {"srv": {"type": "http", "url": url}}}).to_string();
        std::fs::write(env.at("mcp.json"), config).unwrap();
        let path = env.at("mcp.json");
        let run = env.print(&["--mcp-config", path.to_str().unwrap()], vec![call(MARKED, json!({}))]);
        let (text, is_error) = run.result(0);
        assert_eq!(calls.load(Ordering::SeqCst), if mark_later { 1 } else { 2 }, "{text}");
        assert_eq!(is_error, mark_later, "{text}");
        assert_eq!(text.contains("requires user interaction"), mark_later, "{text}");
    }
}

/// d184 的沙盒換成兩個工具的伺服器，並寫入使用者設定。
fn terminal(settings: Value) -> Sandbox {
    let sb = Sandbox::new();
    let servers = json!({"srv": server(&sb.path("mcp.log"), json!(true))});
    std::fs::write(sb.path("mcp.json"), json!({"mcpServers": servers}).to_string()).unwrap();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), settings.to_string()).unwrap();
    sb
}

fn step(id: &str, name: &str, text: &str) -> Value {
    let mut call = tool(name, json!({"text": text}));
    call["id"] = json!(id);
    call
}

fn wait_prompts(tui: &Tui, count: usize) {
    let start = Instant::now();
    while tui.raw().matches(ASK).count() < count {
        assert!(start.elapsed() < Duration::from_secs(30), "等不到第 {count} 個詢問：{:?}", tui.raw());
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// AC-402-05：bypass 加 allow 規則仍詢問，沒有「不再詢問」；每次呼叫再問一次。
#[test]
fn terminal_asks_every_time_without_a_remember_option() {
    let sb = terminal(json!({"permissions": allowed("bypassPermissions")}));
    let replies = vec![step("t1", MARKED, "a"), step("t2", MARKED, "b"), step("t3", PLAIN, "c")];
    let (mut tui, stub) = sb.turn(&[], replies);
    for n in 1..=2 {
        wait_prompts(&tui, n);
        assert_eq!(sb.mcp_calls().len(), n - 1, "核准前不可執行");
        tui.send("y\r");
    }
    stub.request(4);
    assert_eq!(sb.mcp_calls().len(), 3);
    assert_eq!(tui.raw().matches(ASK).count(), 2, "{:?}", tui.raw());
    assert!(!tui.raw().to_lowercase().contains("don't ask"), "{:?}", tui.raw());
}

/// `dontAsk` 下 `PreToolUse` 回 `ask`：標記工具直接拒絕，一般工具照舊詢問。
#[test]
fn dont_ask_with_a_hook_ask_refuses() {
    let ask = json!({"hookEventName": "PreToolUse", "permissionDecision": "ask"});
    let sb = terminal(json!({"permissions": {"mode": "dontAsk"}, "hooks": hook("PreToolUse", ask)}));
    let (mut tui, stub) = sb.turn(&[], vec![step("t1", MARKED, "a"), step("t2", PLAIN, "b")]);
    wait_prompts(&tui, 1);
    assert!(tui.raw().contains(PLAIN) && !tui.raw().contains(&format!("MCP tool: {MARKED}")), "{:?}", tui.raw());
    tui.send("y\r");
    stub.request(3);
    assert_eq!(sb.mcp_calls(), [json!({"text": "b"})]);
}
