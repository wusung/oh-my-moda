//! SA-352 / REQ-314 批次 2：`/mcp__<伺服器>__<prompt>` 命令（`-p` 與互動模式）。
//!
//! 以 `fixtures/sa352_mcp_server.py` 做 stdio stub，127.0.0.1 做 stub 模型，
//! 隔離 HOME 與假金鑰。mcp stub 紀錄寫入 `<tmp>/mcp.log`，以檔案判定
//! `prompts/list`／`prompts/get` 是否送出及其內容。
#![cfg(unix)]

use crate::sa352_support::{delayed_server, mcp_servers, server_env, Sandbox};
use serde_json::{json, Value};
use std::path::PathBuf;

/// 一台提供給定 prompt 名稱清單的 stub 伺服器（STUB_PROMPTS 必須是字串，供 stub `json.loads`）。
fn prompts_server(names: &[&str]) -> Value {
    server_env(json!({"STUB_PROMPTS": json!(names).to_string()}))
}

/// 具參數定義的 `args` prompt（x、y 均必填）。
fn args_server() -> Value {
    server_env(json!({
        "STUB_PROMPTS": json!([{
            "name": "args",
            "description": "d",
            "inputSchema": {
                "type": "object",
                "properties": {"x": {}, "y": {}},
                "required": ["x", "y"]
            }
        }]).to_string()
    }))
}

/// 具單一必填參數 `x` 的 `single` prompt。
fn single_server() -> Value {
    server_env(json!({
        "STUB_PROMPTS": json!([{
            "name": "single",
            "description": "d",
            "inputSchema": {
                "type": "object",
                "properties": {"x": {}},
                "required": ["x"]
            }
        }]).to_string()
    }))
}

/// 將 stub 的請求紀錄寫入 `log`（STUB_LOG 寫入伺服器 env 內部）。
fn with_log(mut config: Value, log: &std::path::Path) -> Value {
    config.get_mut("env").and_then(|e| e.as_object_mut()).map(|e| {
        e.insert("STUB_LOG".to_string(), json!(log.to_string_lossy()));
    });
    config
}

/// 讀取 mcp stub 紀錄（每行一個 JSON）。
fn read_log(log: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// 一次啟動：寫入 mcp.json（stub 紀錄導向 log），回傳 (sandbox, log 路徑)。
fn start(servers: &[(&str, Value)]) -> (Sandbox, PathBuf) {
    let sb = Sandbox::new(&[], &[]);
    let log = sb.path("tmp/mcp.log");
    let configured: Vec<_> = servers
        .iter()
        .map(|(name, env)| (name.to_string(), with_log(env.clone(), &log)))
        .collect();
    sb.write("mcp.json", &mcp_servers(&configured.iter().map(|(n, e)| (n.as_str(), e.clone())).collect::<Vec<_>>()));
    (sb, log)
}

/// 回傳的預設 prompt 內容：`[<server>] called <name>\n`。
fn rendered(server: &str, name: &str) -> String {
    format!("[{server}] called {name}\n")
}

/// `prompts/get` 紀錄，以名稱篩選。
fn find_get<'a>(logs: &'a [Value], name: &str) -> Option<&'a Value> {
    logs.iter().find(|r| r["method"] == "prompts/get" && r["params"]["name"] == name)
}

/// 列出 `prompts/list` 次數。
fn list_count(logs: &[Value]) -> usize {
    logs.iter().filter(|r| r["method"] == "prompts/list").count()
}

/// AC-314-06：`-p /mcp__a__plain` 送一次 `prompts/get`，內容加入對話，不呼叫模型。
#[test]
fn ac06_executes_prompt_once() {
    let (sb, log) = start(&[("a", prompts_server(&["plain"]))]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__plain"]);
    assert!(stdout.contains(rendered("a", "plain").as_str()), "stdout: {stdout}");
    let logs = read_log(&log);
    assert_eq!(list_count(&logs), 1);
    let get = find_get(&logs, "plain").expect("應送一次 prompts/get");
    assert_eq!(get["params"]["arguments"], json!({}));
    assert!(sb.requests().is_empty(), "不應呼叫模型：{:?}", sb.requests());
}

/// 伺服器名稱含空白：`a srv` → `/mcp__a_srv__plain`。
#[test]
fn ac06_server_name_with_space() {
    let (sb, log) = start(&[("a srv", prompts_server(&["plain"]))]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a_srv__plain"]);
    assert!(stdout.contains(rendered("a srv", "plain").as_str()), "stdout: {stdout}");
    assert!(sb.requests().is_empty());
}

/// AC-314-08：不存在的名稱當成一般文字，送模型，不送 `prompts/get`。
#[test]
fn ac08_nonexistent_name_is_plain_text() {
    let (sb, log) = start(&[("a", prompts_server(&["plain"]))]);
    let _stderr = sb.print(&["/mcp__a__nope"]);
    assert_eq!(sb.requests().len(), 1);
    let logs = read_log(&log);
    assert!(!logs.iter().any(|r| r["method"] == "prompts/get"));
}

/// AC-314-07：參數三例。
#[test]
fn ac07_positional_and_quoted_args() {
    let (sb, log) = start(&[("a", args_server())]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__args one two"]);
    assert!(stdout.contains(rendered("a", "args").as_str()), "stdout: {stdout}");
    let logs = read_log(&log);
    assert_eq!(
        find_get(&logs, "args").expect("arguments")["params"]["arguments"],
        json!({"x": "one", "y": "two"})
    );

    let (sb, log) = start(&[("a", args_server())]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__args \"one two\" three"]);
    assert!(stdout.contains(rendered("a", "args").as_str()), "stdout: {stdout}");
    let logs = read_log(&log);
    assert_eq!(
        find_get(&logs, "args").expect("arguments")["params"]["arguments"],
        json!({"x": "one two", "y": "three"})
    );
}

/// AC-314-07：缺必填參數 → exit 1、零模型請求、不送 `prompts/get`。
#[test]
fn ac07_missing_required_exit_1() {
    let (sb, log) = start(&[("a", args_server())]);
    let (ok, _stdout, stderr) = sb.raw_text(&["/mcp__a__args one"]);
    assert!(!ok, "缺必填應失敗");
    assert!(stderr.contains("Missing required argument: y"), "{stderr}");
    assert!(stderr.contains("Usage: /mcp__a__args x y"), "{stderr}");
    assert!(sb.requests().is_empty(), "不應呼叫模型：{:?}", sb.requests());
    let logs = read_log(&log);
    assert!(!logs.iter().any(|r| r["method"] == "prompts/get" && r["params"]["name"] == "args"));
}

/// AC-314-07：引號未閉合，整段含引號為第一個參數。
#[test]
fn ac07_unclosed_quote() {
    let (sb, log) = start(&[("a", single_server())]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__single \"hello"]);
    assert!(stdout.contains(rendered("a", "single").as_str()), "stdout: {stdout}");
    let logs = read_log(&log);
    assert_eq!(
        find_get(&logs, "single").expect("arguments")["params"]["arguments"],
        json!({"x": "\"hello"})
    );
}

/// AC-314-11：伺服器回錯誤 → exit 1、零模型請求。
#[test]
fn ac11_server_error_exit_1() {
    let (sb, log) = start(&[("a", server_env(json!({
        "STUB_PROMPTS": json!(["plain"]).to_string(),
        "STUB_PROMPT_ERROR": "plain"
    })))]);
    let (ok, _stdout, stderr) = sb.raw_text(&["/mcp__a__plain"]);
    assert!(!ok, "伺服器錯誤應失敗");
    assert!(stderr.contains("PROMPT-ERROR"), "{stderr}");
    assert!(sb.requests().is_empty());
}

/// AC-314-11：伺服器呼叫時中斷（退出） → exit 1、零模型請求。
#[test]
fn ac11_server_exit_exit_1() {
    let (sb, log) = start(&[("a", server_env(json!({
        "STUB_PROMPTS": json!(["plain"]).to_string(),
        "STUB_EXIT_ON_CALL": "1"
    })))]);
    let (ok, _stdout, _stderr) = sb.raw_text(&["/mcp__a__plain"]);
    assert!(!ok, "伺服器中斷應失敗");
    assert!(sb.requests().is_empty());
}

/// FR-314-07：兩台伺服器同名 prompt 都不提供（正規化後同名）。
#[test]
fn fr07_collision_both_withheld() {
    let (sb, log) = start(&[
        ("a.b", prompts_server(&["plain"])),
        ("a_b", prompts_server(&["plain"])),
    ]);
    // 撞名後 `/mcp__a_b__plain` 不提供，當成一般文字送模型。
    let _stderr = sb.print(&["/mcp__a_b__plain"]);
    assert_eq!(sb.requests().len(), 1);
    let logs = read_log(&log);
    assert!(!logs.iter().any(|r| r["method"] == "prompts/get"));
}

/// 改名後撞名消失，兩者都能執行。
#[test]
fn fr07_collision_resolved_by_rename() {
    let (sb, log) = start(&[
        ("a.b", prompts_server(&["plain"])),
        ("a_c", prompts_server(&["plain"])),
    ]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a_b__plain"]);
    assert!(stdout.contains(rendered("a.b", "plain").as_str()), "stdout: {stdout}");
    let (stdout, _stderr) = sb.print_text(&["/mcp__a_c__plain"]);
    assert!(stdout.contains(rendered("a_c", "plain").as_str()), "stdout: {stdout}");
}

/// FR-314-14：`--disable-slash-commands` 不影響 prompt 命令。
#[test]
fn fr14_disable_slash_commands_still_runs() {
    let (sb, log) = start(&[("a", prompts_server(&["plain"]))]);
    let (stdout, _stderr) = sb.print_text(&["--disable-slash-commands", "/mcp__a__plain"]);
    assert!(stdout.contains(rendered("a", "plain").as_str()), "stdout: {stdout}");
    assert!(sb.requests().is_empty());
}

/// FR-314-14：`--bare` 不影響 prompt 命令。
#[test]
fn fr14_bare_still_runs() {
    let (sb, log) = start(&[("a", prompts_server(&["plain"]))]);
    let (stdout, _stderr) = sb.print_text(&["--bare", "/mcp__a__plain"]);
    assert!(stdout.contains(rendered("a", "plain").as_str()), "stdout: {stdout}");
    assert!(sb.requests().is_empty());
}

/// FR-314-14：`--safe-mode` 當成一般文字。
#[test]
fn fr14_safe_mode_plain_text() {
    let (sb, log) = start(&[("a", prompts_server(&["plain"]))]);
    let _stderr = sb.print(&["--safe-mode", "/mcp__a__plain"]);
    assert_eq!(sb.requests().len(), 1);
    let logs = read_log(&log);
    assert!(!logs.iter().any(|r| r["method"] == "prompts/get"));
}

/// FR-314-13：`-p` 等伺服器連線完成（延遲 6 秒仍執行）。
#[test]
fn fr13_delayed_server_still_executes() {
    let (sb, log) = start(&[("a", delayed_server(6, &["plain"]))]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__plain"]);
    assert!(stdout.contains(rendered("a", "plain").as_str()), "stdout: {stdout}");
    assert!(sb.requests().is_empty());
}

/// AC-314-13：分頁兩頁都在，第二頁的 prompt 可執行。
#[test]
fn ac13_pagination_both_pages() {
    let (sb, log) = start(&[("a", server_env(json!({
        "STUB_PROMPTS": json!(["p1", "p2"]).to_string(),
        "STUB_PROMPT_PAGES": json!([["p1"], ["p2"]]).to_string()
    })))]);
    let (stdout, _stderr) = sb.print_text(&["/mcp__a__p2"]);
    assert!(stdout.contains(rendered("a", "p2").as_str()), "stdout: {stdout}");
}

/// 互動模式：執行 prompt，內容印出不送模型。
#[test]
fn interactive_executes_prompt() {
    let (sb, _log) = start(&[("a", prompts_server(&["plain"]))]);
    let mut tui = sb.interactive();
    tui.wait_for("❯ ", 1);
    tui.send("/mcp__a__plain\n");
    tui.wait_for("[a] called plain", 1);
}

/// 互動模式：伺服器未連上 → `Unknown command`，不排隊、不送模型。
#[test]
fn interactive_not_connected_unknown_command() {
    let (sb, _log) = start(&[("a", delayed_server(6, &["plain"]))]);
    let mut tui = sb.interactive();
    tui.wait_for("❯ ", 1);
    tui.send("/mcp__a__plain\n");
    tui.wait_for("Unknown command: /mcp__a__plain", 1);
    assert!(sb.requests().is_empty());
}
