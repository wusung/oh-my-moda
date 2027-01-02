//! SA-359（REQ-319 第一批）CLI 層：必須經過 ommd 執行檔的驗收項目（AC-01、03、06、08、12、14）。
#![cfg(unix)]

use crate::sa359_support::{call, mcp, ommd, Opts, Resp, Stub, DONE};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

/// `-p` 並允許工具執行（deny 規則仍生效）。
const PRINT: [&str; 4] = ["-p", "go", "--permission-mode", "bypassPermissions"];

fn http(url: &str, headers: Value) -> Value {
    json!({"type": "http", "url": url, "headers": headers})
}

/// AC-319-01：工具結果進入模型請求，且 `-p` 正常結束。
#[test]
fn ac01_tool_result_reaches_the_model() {
    let stub = Stub::start(mcp);
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"w": http(&stub.url("/mcp"), json!({}))})),
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok && out.stdout.contains(DONE), "{}", out.all());
    let result = out.requests[1]["messages"].to_string();
    assert!(result.contains("tool_result") && result.contains("hi"), "{result}");
    // ommd 會列出工具（可能不止一次）；只檢查協定步驟的順序。先以 server/discover 探測一次（D-333）。
    let steps: Vec<String> = methods(&stub).into_iter().filter(|m| m != "tools/list" && !m.is_empty()).collect();
    assert_eq!(steps, ["server/discover", "initialize", "notifications/initialized", "tools/call"]);
}

/// AC-319-03：分頁的工具可呼叫、`ReadMcpResourceTool` 取得內容、deny 規則擋下時沒有 `tools/call`、instructions 進入模型請求。
#[test]
fn ac03_pages_resources_deny_and_instructions() {
    let stub = Stub::start(mcp);
    let servers = json!({"w": http(&stub.url("/mcp"), json!({}))});

    let out = ommd(&PRINT, Opts { mcp_config: Some(servers.clone()), steps: vec![call("mcp__w__other", json!({}))], ..Default::default() });
    assert!(out.model_text().contains("second page"), "第二頁的工具應可呼叫：{}", out.all());
    assert!(out.requests[0].to_string().contains("SA359-INSTRUCTIONS"), "instructions 應進入模型請求");

    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(servers.clone()),
            steps: vec![call("ReadMcpResourceTool", json!({"server": "w", "uri": "mem://x"}))],
            ..Default::default()
        },
    );
    assert!(out.model_text().contains("hello resource"), "{}", out.all());

    let before = stub.count("tools/call");
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(servers),
            settings: Some(json!({"permissions": {"deny": ["mcp__w__echo"]}})),
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    assert_eq!(stub.count("tools/call"), before, "deny 規則擋下時不得送出 tools/call：{}", out.all());
}

/// AC-319-06：`${VAR}` 展開（憑證類變數在遠端欄位為空）、未設定的變數保持原文、保留標頭由 ommd 決定。
#[test]
fn ac06_placeholders_and_reserved_headers_reach_the_server() {
    let stub = Stub::start(mcp);
    let headers = json!({"X-Tok": "Bearer ${T}", "X-Raw": "${UNSET}", "X-Key": "<${MODA_API_KEY}>", "Accept": "x"});
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"w": http(&stub.url("/mcp"), headers)})),
            envs: vec![("T".into(), "tv".into()), ("MODA_API_KEY".into(), "FAKE-C".into())],
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok, "{}", out.all());
    let req = stub.seen().into_iter().find(|r| r.rpc_method() == "tools/call").expect("tools/call");
    assert_eq!(req.header("X-Tok"), Some("Bearer tv"));
    assert_eq!(req.header("X-Raw"), Some("${UNSET}"));
    assert_eq!(req.header("X-Key"), Some("<>"));
    assert!(req.header("Accept").unwrap_or_default().contains("text/event-stream"));
}

/// AC-319-08：未核准的 `.mcp.json`（`-p`）、`serverUrl` 被禁止、managed 設定檔損毀 → stub 的 TCP 連線數為 0；
/// 同一伺服器以 `--mcp-config`（視為已核准）→ 正常。
#[test]
fn ac08_refused_servers_are_never_connected() {
    let stub = Stub::start(mcp);
    let url = stub.url("/mcp");
    let steps = || vec![call("mcp__w__echo", json!({}))];

    ommd(&PRINT, Opts { project_mcp: Some(json!({"w": http(&url, json!({}))})), steps: steps(), ..Default::default() });
    assert_eq!(stub.accepts.load(Ordering::SeqCst), 0, "未核准的專案 .mcp.json 不得連線");

    let denied = json!({"deniedMcpServers": [{"serverUrl": format!("http://127.0.0.1:{}/*", stub.port)}]});
    ommd(
        &PRINT,
        Opts { mcp_config: Some(json!({"w": http(&url, json!({}))})), managed: Some(denied.to_string()), steps: steps(), ..Default::default() },
    );
    assert_eq!(stub.accepts.load(Ordering::SeqCst), 0, "serverUrl 被禁止時不得連線");

    let broken = ommd(
        &PRINT,
        Opts { mcp_config: Some(json!({"w": http(&url, json!({}))})), managed: Some("{not json".into()), steps: steps(), ..Default::default() },
    );
    assert_eq!(broken.code, Some(1), "managed 設定檔損毀時中止啟動（D-414）：{}", broken.all());
    assert_eq!(stub.accepts.load(Ordering::SeqCst), 0, "managed 設定檔損毀時不得連線");

    let out = ommd(&PRINT, Opts { mcp_config: Some(json!({"w": http(&url, json!({}))})), steps: steps(), ..Default::default() });
    assert!(out.model_text().contains("hi"), "核准後應正常：{}", out.all());
    assert!(stub.accepts.load(Ordering::SeqCst) > 0);
}

/// AC-319-08 對照組：同一份專案 `.mcp.json`，只差使用者層核准（`home/.ommd/settings.json`）。
/// 若 `.mcp.json` 根本沒被讀到，前一個測試也會通過；這個測試證明它確實被讀到並連線。
#[test]
fn ac08_control_user_approval_of_the_same_project_file_connects() {
    let stub = Stub::start(mcp);
    let url = stub.url("/mcp");
    let out = ommd(
        &PRINT,
        Opts {
            project_mcp: Some(json!({"w": http(&url, json!({}))})),
            user_settings: Some(json!({"enabledMcpjsonServers": ["w"]})),
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.model_text().contains("hi"), "核准後工具結果應進入模型請求：{}", out.all());
    assert!(stub.accepts.load(Ordering::SeqCst) > 0, "核准後應連線");
}

/// AC-319-12：token 不得出現在 stdout、stderr、模型請求與 debug log；ANSI 序列不得出現。
#[test]
fn ac12_token_stays_out_of_output_model_and_debug_log() {
    let stub = Stub::start(|req| {
        if req.rpc_method() == "tools/call" {
            let token = req.header("Authorization").unwrap_or_default();
            let sid = req.header("Mcp-Session-Id").unwrap_or_default();
            return Resp::new(500, "text/plain", format!("\u{1b}[31mrejected {token} for {sid}\u{1b}[0m"));
        }
        mcp(req)
    });
    let log_dir = tempfile::tempdir().unwrap();
    let log = log_dir.path().join("debug.log");
    let log_arg = log.display().to_string();
    let mut args = PRINT.to_vec();
    args.extend_from_slice(&["--debug-file", log_arg.as_str()]);
    let out = ommd(
        &args,
        Opts {
            mcp_config: Some(json!({"w": http(&stub.url("/mcp"), json!({"Authorization": "Bearer FAKE-SECRET"}))})),
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    let debug = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(!debug.is_empty(), "debug log 應有內容");
    for (place, text) in [("stdout", out.stdout.as_str()), ("stderr", out.stderr.as_str()), ("model", out.model_text().as_str()), ("debug", debug.as_str())] {
        assert!(!text.contains("FAKE-SECRET"), "{place} 含 token：{text}");
        assert!(!text.contains('\u{1b}'), "{place} 含 ESC：{text}");
    }
    // 對照組：工具呼叫確實送出（否則沒有 token 也會通過），且錯誤已回到模型。
    assert_eq!(stub.count("tools/call"), 1, "{}", out.all());
    assert!(out.model_text().contains("HTTP 500"), "模型應收到 HTTP 500 的錯誤：{}", out.model_text());
}

/// AC-319-14：`HTTP_PROXY` 生效（請求經過 proxy，目標為絕對網址）；`NO_PROXY` 包含 127.0.0.1 時直接連線。
#[test]
fn ac14_proxy_is_used_unless_no_proxy_lists_the_host() {
    let remote = Stub::start(mcp);
    let proxy = Stub::start(mcp);
    let user = json!({"w": http(&remote.url("/mcp"), json!({}))});
    let proxy_url = format!("http://127.0.0.1:{}", proxy.port);

    let out = ommd(&["mcp", "list"], Opts { user: Some(user.clone()), envs: vec![("HTTP_PROXY".into(), proxy_url.clone())], ..Default::default() });
    assert!(out.ok, "{}", out.all());
    assert!(proxy.seen().iter().any(|r| r.target.starts_with("http://127.0.0.1:")), "請求應經過 proxy");
    assert!(remote.seen().is_empty(), "經 proxy 時 remote 不應直接收到請求");

    let envs = vec![("HTTP_PROXY".into(), proxy_url), ("NO_PROXY".into(), "127.0.0.1".into())];
    let before = proxy.seen().len();
    ommd(&["mcp", "list"], Opts { user: Some(user), envs, ..Default::default() });
    assert_eq!(proxy.seen().len(), before, "NO_PROXY 包含主機時不應經過 proxy");
    assert!(!remote.seen().is_empty(), "NO_PROXY 時應直接連線");
}

/// 收到的請求方法序列。
fn methods(stub: &Stub) -> Vec<String> {
    stub.seen().iter().map(|r| r.rpc_method()).collect()
}
