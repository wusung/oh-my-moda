//! SA-359 批次 2a（REQ-319 FR-319-18、AC-319-16）：`-p` 的等待方式與晚到的工具。
//! 伺服器的 `initialize` 延遲或永不回應由 stub 控制；`-p` 的等待上限由 `--mcp-config`（MCP_TIMEOUT）與其他來源（2 秒）決定。
#![cfg(unix)]

use crate::d198_support;
use crate::sa351_support::{server_env, Sandbox, DONE, TITLE};
use crate::sa359_support::{call, mcp, ommd, Opts, Req, Resp, Stub};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// `-p` 並允許工具執行（deny 規則仍生效）。
const PRINT: [&str; 4] = ["-p", "go", "--permission-mode", "bypassPermissions"];

/// 第一次 `initialize` 延遲 `secs` 秒，之後照常回應。
fn slow_initialize(secs: u64) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| {
        if req.rpc_method() == "initialize" {
            std::thread::sleep(Duration::from_secs(secs));
        }
        mcp(req)
    }
}

/// 請求的 `tools` 陣列中是否列有工具 `name`（Anthropic 的 `name`，或 OpenAI 形式的 `function.name`）。
fn offers(request: &Value, name: &str) -> bool {
    request["tools"].as_array().is_some_and(|tools| {
        tools.iter().any(|t| t["name"].as_str() == Some(name) || t["function"]["name"].as_str() == Some(name))
    })
}

/// 請求中 `tool_use_id` 為 `id` 的 `tool_result` 區塊（只看 `messages[].content[]`）。
fn tool_result<'a>(request: &'a Value, id: &str) -> Option<&'a Value> {
    request["messages"].as_array()?.iter().filter_map(|m| m["content"].as_array()).flatten().find(|b| {
        b["type"].as_str() == Some("tool_result") && b["tool_use_id"].as_str() == Some(id)
    })
}

/// 模型回覆的工具呼叫區塊；`id` 不同，才能分辨兩個步驟的結果。
fn tool_use(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

/// 其他來源（使用者層設定）的伺服器延遲 3 秒：第一個模型請求在 2 秒後送出，不含工具；
/// `bash sleep 4` 之後的請求含該工具，並能呼叫成功。執行時間至少 6 秒（2 秒等待 ＋ sleep 4）。
#[test]
fn late_server_tools_arrive_on_a_later_request_of_the_same_turn() {
    let stub = Stub::start(slow_initialize(3));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            user: Some(json!({"late": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![
                tool_use("toolu_bash", "bash", json!({"command": "sleep 4"})),
                tool_use("toolu_mcp", "mcp__late__echo", json!({})),
            ],
            ..Default::default()
        },
    );
    let elapsed = started.elapsed();
    assert!(out.ok, "{}", out.all());
    assert!(elapsed >= Duration::from_secs(6), "sleep 4 必須真的執行：{elapsed:?}");
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__late__echo"), "第一個請求不得含尚未連上的工具: {}", out.all());
    let bash = out.requests.get(1).expect("request after bash");
    let bash_result = tool_result(bash, "toolu_bash").expect("bash tool_result");
    assert!(bash_result["is_error"] != json!(true), "bash 應成功: {bash_result}");
    let last = out.requests.last().expect("last model request");
    assert!(offers(last, "mcp__late__echo"), "連上後的請求必須含工具: {}", out.all());
    assert!(!first["system"].to_string().contains("SA359-INSTRUCTIONS"), "{}", first["system"]);
    assert!(last["system"].to_string().contains("SA359-INSTRUCTIONS"), "同一回合內連上後要有 instructions: {}", last["system"]);
    // 其他來源只等 2 秒，超過時不印（仍在背景連線）。
    assert!(!out.stderr.contains("timed out"), "{}", out.stderr);
    let echo = tool_result(last, "toolu_mcp").expect("mcp tool_result in the last request");
    assert!(echo["is_error"] != json!(true), "工具呼叫應成功: {echo}");
    assert!(echo.to_string().contains("hi"), "echo 應回 hi: {echo}");
}

/// `--mcp-config` 的伺服器延遲 3 秒：`-p` 等到連上，第一個模型請求就含該工具（對照組）。
#[test]
fn flagged_server_is_waited_for_before_the_first_request() {
    let stub = Stub::start(slow_initialize(3));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"flagged": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![call("mcp__flagged__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok, "{}", out.all());
    assert!(started.elapsed() >= Duration::from_secs(3), "{:?}", started.elapsed());
    let first = out.requests.first().expect("first model request");
    assert!(offers(first, "mcp__flagged__echo"), "{}", out.all());
    let result = out.requests.get(1).and_then(|r| tool_result(r, "toolu_1")).expect("tool_result of the flagged call");
    assert!(result["is_error"] != json!(true) && result.to_string().contains("hi"), "{result}");
}

/// `--mcp-config` 的伺服器永不回應，`MCP_TIMEOUT=3000`：約 3 秒後繼續，結束碼 0，第一個請求不含工具；
/// 背景連線不擋住結束（NFR-319-04）。
#[test]
fn never_answering_flagged_server_stops_the_wait_at_mcp_timeout() {
    let stub = Stub::start(slow_initialize(60));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"silent": {"type": "http", "url": stub.url("/mcp")}})),
            envs: vec![("MCP_TIMEOUT".to_string(), "3000".to_string())],
            steps: vec![],
            ..Default::default()
        },
    );
    let elapsed = started.elapsed();
    assert!(out.ok, "結束碼必須是 0: {}", out.all());
    assert!(elapsed >= Duration::from_secs(3) && elapsed < Duration::from_secs(20), "{elapsed:?}");
    // 必須等的伺服器沒有在上限內完成：stderr 有一行，而且只有一行。
    assert_eq!(out.stderr.matches("startup timed out").count(), 1, "{}", out.stderr);
    assert!(out.stderr.contains("MCP server 'silent' startup timed out after 3000ms"), "{}", out.stderr);
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__silent__echo"), "{}", out.all());
}

/// AC-319-15（http）：`initialize` 延遲 10 秒的 HTTP 伺服器；互動模式不阻塞；
/// 第一個請求不含該工具與 `instructions`；連上後的下一個請求含工具與 `instructions`。
#[test]
fn http_slow_initialize_input_not_blocked_and_late_tools_arrive() {
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "initialize" {
            std::thread::sleep(Duration::from_secs(10));
        }
        mcp(req)
    });
    let servers = [("http", json!({"type": "http", "url": stub.url("/mcp")}))];
    let sb = Sandbox::new(&servers, &[]);
    let log = sb.path("debug.log");
    let started = Instant::now();
    let mut tui = sb.interactive_logged(&log);
    tui.wait_for("❯ ", 1);

    // 第一輪：伺服器仍在連線，請求不得含工具或 instructions。
    tui.send("hello\n");
    tui.wait_for(DONE, 1);
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "第一回合不得等慢 HTTP 伺服器：{:?}",
        started.elapsed()
    );
    let requests = sb.requests();
    assert!(requests.len() >= 1);
    let first = &requests[0];
    let system = first["system"].as_str().unwrap_or_default();
    assert!(!system.contains(TITLE), "連上前的請求不得含 instructions: {system}");
    assert!(
        !first["tools"].to_string().contains("mcp__http__echo"),
        "連上前不得含工具: {}",
        first
    );
    let log_before = std::fs::read_to_string(log.as_path()).unwrap_or_default();
    assert!(!log_before.contains("\"http\" instructions:"), "伺服器尚未連上：{log_before}");

    // 等伺服器連上（debug log 寫入 "http" instructions:，存入 catalog 之後才寫）。
    wait_until_connected(&log, "http");

    // 第二輪：連上後的請求應含工具與 instructions。
    tui.send("hello\n");
    tui.wait_for(DONE, 2);
    let requests = sb.requests();
    assert!(requests.len() >= 2);
    let second = &requests[1];
    let system2 = second["system"].as_str().unwrap_or_default();
    assert!(system2.contains(TITLE), "連上後的請求應含 instructions: {system2}");
    assert!(system2.contains("SA359-INSTRUCTIONS"), "{system2}");
    assert!(
        second["tools"].to_string().contains("mcp__http__echo"),
        "連上後的請求應含工具: {}",
        second
    );
}

/// 以已核准的 `.mcp.json` 伺服器（`initialize` 延遲 `delay` 秒）執行一次 `-p`。
fn run_approved_project_server(delay: u64) -> (crate::sa359_support::Out, Duration) {
    let stub = Stub::start(slow_initialize(delay));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            project_mcp: Some(json!({"approved": {"type": "http", "url": stub.url("/mcp")}})),
            user_settings: Some(json!({"enabledMcpjsonServers": ["approved"]})),
            ..Default::default()
        },
    );
    let elapsed = started.elapsed();
    assert!(out.ok, "{}", out.all());
    assert!(stub.count("initialize") >= 1, "已核准的伺服器應開始連線：{}", out.all());
    (out, elapsed)
}

/// AC-319-16：已核准的 `.mcp.json` 伺服器延遲 5 秒，`-p` 約 2 秒後送出第一個請求，不含工具。
/// 對照組：同一設定、沒有延遲 → 第一個請求就含工具。
#[test]
fn approved_project_server_is_waited_for_two_seconds() {
    let (slow, elapsed) = run_approved_project_server(5);
    assert!(elapsed >= Duration::from_millis(1800) && elapsed < Duration::from_secs(5), "{elapsed:?}");
    let first = slow.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__approved__echo"), "第一個請求不得含尚未連上的工具: {}", slow.all());

    let (quick, _) = run_approved_project_server(0);
    let first = quick.requests.first().expect("first model request");
    assert!(offers(first, "mcp__approved__echo"), "對照組的第一個請求應含工具: {}", quick.all());
}

/// 以 `.mcp.json` 的伺服器（延遲 4 秒）執行需要核准的 `touch`；回傳檔案是否建立、核准工具被呼叫的次數與時間。
fn run_with_slow_approver(prompt_tool: Option<&str>) -> (bool, usize, Duration, String) {
    let stub = Stub::start(|req: &Req| match req.rpc_method().as_str() {
        "initialize" => {
            std::thread::sleep(Duration::from_secs(4));
            mcp(req)
        }
        "tools/call" => {
            let answer = json!({"behavior": "allow", "updatedInput": {"command": "touch approved.txt"}}).to_string();
            Resp::json(json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {
                "content": [{"type": "text", "text": answer}], "isError": false
            }}))
        }
        _ => mcp(req),
    });
    let started = Instant::now();
    let out = ommd(
        &["-p", "go"],
        Opts {
            project_mcp: Some(json!({"gate": {"type": "http", "url": stub.url("/mcp")}})),
            user_settings: Some(json!({"enabledMcpjsonServers": ["gate"]})),
            permission_prompt_tool: prompt_tool.map(str::to_string),
            steps: vec![call("bash", json!({"command": "touch approved.txt"}))],
            ..Default::default()
        },
    );
    let created = out._dir.path().join("proj/approved.txt").exists();
    (created, stub.count("tools/call"), started.elapsed(), out.all())
}

/// AC-319-16：`--permission-prompt-tool` 所在的 `.mcp.json` 伺服器延遲 4 秒，超過其他來源的 2 秒上限，
/// `-p` 仍等到連上，由該工具核准後命令執行。對照組：沒有這個旗標 → 不執行，也不呼叫該工具。
#[test]
fn slow_permission_prompt_tool_server_is_waited_for_and_approves() {
    let (created, calls, elapsed, text) = run_with_slow_approver(Some("mcp__gate__echo"));
    assert!(elapsed >= Duration::from_secs(4), "應等到伺服器連上：{elapsed:?} {text}");
    assert_eq!((created, calls), (true, 1), "核准後命令應執行：{text}");

    let (created, calls, _, text) = run_with_slow_approver(None);
    assert_eq!((created, calls), (false, 0), "沒有核准工具時不得執行：{text}");
}

/// 沒有 MCP 伺服器時，請求不含任何 MCP 內容：沒有 MCP 工具、系統提示不含佔位符，
/// 而且不啟動背景工作（NFR-319-01）。
#[test]
fn no_mcp_server_request_unchanged() {
    let out = ommd(
        &PRINT,
        Opts {
            steps: vec![json!({"type": "text", "text": "hello"})],
            ..Default::default()
        },
    );
    assert!(out.ok, "{}", out.all());
    let first = out.requests.first().expect("first model request");
    assert!(!first["tools"].to_string().contains("mcp__"), "不得有 MCP 工具: {}", out.all());
    assert!(!out.stderr.contains("MCP"), "不得有 MCP 背景訊息: {}", out.stderr);
    let system = first["system"].as_str().unwrap_or_default();
    assert!(!system.is_empty(), "系統提示不得空: {}", out.all());
    assert!(
        !system.contains('\u{1}'),
        "系統提示不得含佔位符的分隔字元: {system}"
    );
    assert!(
        !system.contains("mcp-instructions") && !system.contains(TITLE),
        "系統提示不得含 MCP 佔位符或說明: {system}"
    );
}

/// AC-319-15（stdio）：`initialize` 延遲 10 秒，互動模式應在伺服器連線前就能輸入並送出；
/// 整個第一回合（提示→送出→收到回應）都在伺服器連線前完成（CI 較慢，放寬為 8 秒，
/// 但一定早於 10 秒的連線延遲，不要寫「1 秒內」）；第一個請求不含該工具與
/// `instructions`；連上後的下一個請求含工具與 `instructions`。
#[test]
fn pty_slow_initialize_input_not_blocked_and_late_tools_arrive() {
    // STUB_INSTRUCTIONS 會被 stub 用 json.loads 解析，必須是合法的 JSON 字串。
    let servers = [("slow", server_env(json!({"STUB_DELAY": "10", "STUB_INSTRUCTIONS": "\"Use Slow.\""})))];
    let sb = Sandbox::new(&servers, &[]);
    let log = sb.path("debug.log");
    let started = Instant::now();
    let mut tui = sb.interactive_logged(&log);
    tui.wait_for("❯ ", 1);

    // 第一輪：伺服器仍在連線，請求不得含工具或 instructions。
    tui.send("hello\n");
    tui.wait_for(DONE, 1);
    // 第一回合必須在伺服器連上前完成（10 秒延遲尚未結束）。
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "第一回合不得等慢伺服器：{:?}",
        started.elapsed()
    );
    let requests = sb.requests();
    assert!(requests.len() >= 1);
    let first = &requests[0];
    let system = first["system"].as_str().unwrap_or_default();
    assert!(!system.contains(TITLE), "連上前的請求不得含 instructions: {system}");
    assert!(
        !first["tools"].to_string().contains("mcp__slow__echo"),
        "連上前不得含工具: {}",
        first
    );
    let log_before = std::fs::read_to_string(log.as_path()).unwrap_or_default();
    assert!(
        !log_before.contains("\"slow\" instructions:"),
        "伺服器尚未連上：{log_before}"
    );

    // 等伺服器連上（debug log 寫入 "slow" instructions:，存入 catalog 之後才寫）。
    wait_until_connected(&log, "slow");

    // 第二輪：連上後的請求應含工具與 instructions。
    tui.send("hello\n");
    tui.wait_for(DONE, 2);
    let requests = sb.requests();
    assert!(requests.len() >= 2);
    let second = &requests[1];
    let system2 = second["system"].as_str().unwrap_or_default();
    assert!(system2.contains(TITLE), "連上後的請求應含 instructions: {system2}");
    assert!(system2.contains("Use Slow."), "{system2}");
    assert!(
        second["tools"].to_string().contains("mcp__slow__echo"),
        "連上後的請求應含工具: {}",
        second
    );
}

/// AC 7：晚到的伺服器有被 deny 的工具 → 不出現在請求中；同一台未被 deny 的有出現（對照）。
/// `--disallowedTools mcp__slow__echo` 只拒絕 echo，allowed 不受影響。
#[test]
fn late_server_denied_tool_filtered() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("debug.log");
    let servers = [("slow", server_env(json!({
        "STUB_DELAY": "10",
        "STUB_PAGES": json!([["echo", "allowed"]]).to_string(),
        "STUB_INSTRUCTIONS": "\"Use Slow.\""
    })))];
    let sb = Sandbox::new(&servers, &[]);
    let mut tui = sb.interactive_extra(&["--debug-file", log.to_str().unwrap(), "--disallowedTools", "mcp__slow__echo"]);
    tui.wait_for("❯ ", 1);
    wait_until_connected(&log, "slow");
    tui.send("hello\n");
    tui.wait_for(DONE, 1);
    let requests = sb.requests();
    assert!(requests.len() >= 1);
    let only = &requests[0];
    let text = serde_json::to_string(&requests).unwrap();
    assert!(only["tools"].to_string().contains("mcp__slow__allowed"), "未被 deny 的工具應出現: {text}");
    assert!(!only["tools"].to_string().contains("mcp__slow__echo"), "被 deny 的工具不得出現: {text}");
}

/// AC 7：代理 `tools` 列出尚未連上的伺服器工具時不警告；沒有設定的伺服器才警告（對照）。
#[test]
fn agent_tools_of_a_connecting_server_are_not_unknown() {
    let servers = [("slow", server_env(json!({"STUB_DELAY": "10"})))];
    let input = json!({"description": "probe", "prompt": "go", "subagent_type": "late-tools"});
    let sb = Sandbox::new(&servers, &[("Agent", input)]);
    std::fs::create_dir_all(sb.path("home/.claude/agents")).unwrap();
    let file = "---\nname: late-tools\ndescription: probe\ntools: Read, mcp__slow__echo, mcp__nosuch__x\n---\nProbe.\n";
    std::fs::write(sb.path("home/.claude/agents/late-tools.md"), file).unwrap();
    let mut tui = sb.interactive_extra(&["--permission-mode", "bypassPermissions"]);
    tui.wait_for("❯ ", 1);
    tui.send("hello\n");
    tui.wait_for("unknown tool 'mcp__nosuch__x'", 1);
    tui.wait_for(DONE, 1);
    let screen = tui.output();
    assert!(!screen.contains("unknown tool 'mcp__slow__echo'"), "{screen}");
}

/// AC 8：輸入到一半時伺服器連線失敗 → 失敗訊息印在對話區自己的一列，輸入列內容不變，送出的內容完整。
/// 伺服器等測試打完前半段文字才回錯，確保訊息在輸入途中出現。
#[test]
fn input_halfway_server_failure_message() {
    const FAILED: &str = "ommd: MCP server 'fail' failed to start";
    let typed = Arc::new(AtomicBool::new(false));
    let gate = Arc::clone(&typed);
    let server = Stub::start(move |req: &Req| {
        let started = Instant::now();
        while !gate.load(Ordering::SeqCst) && started.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(10));
        }
        if req.rpc_method() == "initialize" { Resp::new(500, "text/plain", "error") } else { mcp(req) }
    });
    let model = d198_support::Stub::start(vec![]);
    let home = Arc::new(tempfile::tempdir().unwrap());
    let config = home.path().join("mcp.json");
    let servers = json!({"mcpServers": {"fail": {"type": "http", "url": server.url("/mcp")}}});
    std::fs::write(&config, servers.to_string()).unwrap();
    let args = format!("--mcp-config {}", config.display());
    let Some(screen) = d198_support::Screen::start_in(home, &model, (100, 30), &args) else { return };
    screen.typed("zqhalf");
    let before = screen.wait_input("zqhalf");
    assert!(!before.join("\n").contains("failed to start"), "失敗訊息不得早於輸入：{before:?}");
    typed.store(true, Ordering::SeqCst);
    screen.wait("失敗訊息自成一列", |rows| rows.iter().any(|row| row.starts_with(FAILED)));
    screen.wait_input("zqhalf");
    screen.typed("-rest");
    screen.wait_input("zqhalf-rest");
    screen.key("Enter");
    assert_eq!(d198_support::last_user(&model.request(1, &screen)), ["zqhalf-rest"]);
    model.release(1);
}

/// 等（最多 30 秒）直到 `--debug-file` 顯示 `name` 的 instructions 已存入 catalog。
pub(crate) fn wait_until_connected(log: &Path, name: &str) {
    let start = Instant::now();
    // `MCP server "<name>" instructions: …`：名稱帶雙引號，比對時須帶引號。
    let needle = format!("\"{name}\" instructions:");
    while !std::fs::read_to_string(log).unwrap_or_default().contains(&needle) {
        assert!(start.elapsed() < Duration::from_secs(30), "{needle} 未出現在除錯紀錄");
        std::thread::sleep(Duration::from_millis(20));
    }
}
