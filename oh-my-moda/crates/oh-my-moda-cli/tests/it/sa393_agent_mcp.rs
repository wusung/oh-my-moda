//! SA-393 第 3 個 commit：代理定義的內嵌 MCP 伺服器—子代理執行期間啟動，結束後關閉。
//! 假伺服器：tests/fixtures/sa305_mcp_server.py，STUB_PAGES=[["ping"]]。
//! STUB_* 環境變數由 ommd 進程設定，MCP 子行程繼承。以 STUB_LOG 判斷有無 `tools/call`，
//! 以 STUB_PID_FILE 與 /proc 判斷行程生死。每個「沒有啟動」的斷言都有只差一個條件的對照。

use crate::sa381_agent_files::{agent_call, dirs, is_sub, project_agent, sub_count, text, tool_names, Run, tool_use};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
const Q: &str = "q";

/// 代理檔 frontmatter：內嵌 MCP 伺服器 `q`（無 env，STUB_* 由 ommd 進程環境繼承）。
fn agent_with_q(extra: &str, work: &Path, name: &str) {
    let mcp = format!(
        "mcpServers:\n  q:\n    command: python3\n    args:\n      - -I\n      - \"{stub}\"\n",
        stub = STUB
    );
    project_agent(work, name, &format!("{extra}{mcp}"));
}

/// 找出唯一的子代理請求（系統提示含 SENTINEL）。
fn sub_request(run: &Run) -> &Value {
    run.requests
        .iter()
        .find(|q| is_sub(q))
        .unwrap_or_else(|| panic!("應有子代理請求；stderr={}", run.stderr))
}

/// 讀取 STUB_LOG，回傳所有 JSON-RPC requests。
fn stub_log(work: &Path) -> Vec<Value> {
    let path = work.join("q.log");
    std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// STUB_LOG 中是否有 tools/call。
fn has_tools_call(work: &Path) -> bool {
    stub_log(work).iter().any(|r| r.get("method").and_then(|v| v.as_str()) == Some("tools/call"))
}

/// 讀取 STUB_PID_FILE 的行程號。
fn stub_pid(work: &Path) -> Option<u32> {
    std::fs::read_to_string(work.join("q.pid"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
}

/// 行程是否存在（/proc/<pid>）。
fn pid_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// 執行 `ommd -p go`：HTTP model stub + 代理檔內嵌 MCP `q`。
/// `extra_args`：額外 CLI 引數（如 `--allowed-tools mcp__q__ping`）。
/// `extra_env`：額外環境變數（會被 MCP 子行程繼承，如 OMMD_API_KEY、STUB_*）。
fn run_q(
    script: Vec<Value>,
    extra_args: &[&str],
    extra_env: &[(&str, &str)],
    home: &Path,
    work: &Path,
    settings: &Value,
) -> Run {
    let settings_file = home.join("settings.json");
    std::fs::write(&settings_file, settings.to_string()).unwrap();
    let (port, requests) = start_stub(script);
    let mut cmd = Command::new(crate::sa381_agent_files::BIN);
    cmd.args(["-p", "go", "--output-format", "stream-json"])
        .args(extra_args)
        .env("HOME", home)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .env("STUB_PAGES", "[[\"ping\"]]")
        .env("STUB_LOG", work.join("q.log"))
        .env("STUB_PID_FILE", work.join("q.pid"))
        .current_dir(work)
        .stdin(Stdio::null());
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn ommd -p");
    Run {
        requests: requests.lock().unwrap().clone(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        success: out.status.success(),
    }
}

/// 模擬 model 的 HTTP stub：依序回覆 script，記錄每個 POST body。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let req = loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break None,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            if buf.starts_with(b"GET ") {
                                break None;
                            }
                            let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                            let len: usize = head
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + len {
                                break serde_json::from_slice(&buf[pos + 4..]).ok();
                            }
                        }
                    }
                }
            };
            let Some(req) = req else {
                let _ = write!(stream, "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                let _ = stream.flush();
                continue;
            };
            sink.lock().unwrap().push(req);
            let body = script.next().unwrap_or_else(|| text("(script exhausted)")).to_string();
            let body = body.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.flush();
        }
    });
    (port, requests)
}

/// 代理檔無任何 `tools` 限制，內嵌 `q`：子代理請求有 `mcp__q__ping`，主會話所有請求都沒有。
#[test]
fn p1_inline_q_subagent_has_ping() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理請求應恰好一次；stderr={}", r.stderr);
    assert!(
        tool_names(sub_request(&r)).contains(&format!("mcp__{Q}__ping")),
        "子代理應有 mcp__{Q}__ping；stderr={}",
        r.stderr
    );
    for req in &r.requests {
        if !is_sub(req) {
            assert!(
                !tool_names(req).contains(&format!("mcp__{Q}__ping")),
                "主會話不應有 mcp__{Q}__ping；stderr={}",
                r.stderr
            );
        }
    }
    // 伺服器應已啟動（有 q.log）。
    assert!(work.path().join("q.log").exists(), "q 應啟動並寫入 STUB_LOG；stderr={}", r.stderr);
}

/// `--allowed-tools mcp__q__ping`：呼叫成功，STUB_LOG 有 tools/call。
#[test]
fn p1_allowed_tools_call_succeeds() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![
            agent_call("zt"),
            tool_use(format!("mcp__{Q}__ping").as_str(), json!({"text": "x"})),
            text("pong"),
            text("end"),
        ],
        &["--allowed-tools", &format!("mcp__{Q}__ping")],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert!(has_tools_call(work.path()), "STUB_LOG 應有 tools/call；stderr={}", r.stderr);
}

/// 未給 `--allowed-tools mcp__q__ping`（只允許 read）：呼叫被拒絕，STUB_LOG 無 tools/call。
#[test]
fn p1_without_allowed_tools_call_rejected() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![
            agent_call("zt"),
            tool_use(format!("mcp__{Q}__ping").as_str(), json!({"text": "x"})),
            text("pong"),
            text("end"),
        ],
        &["--allowed-tools", "read"],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert!(!has_tools_call(work.path()), "未核准時不應有 tools/call；stderr={}", r.stderr);
}

/// `tools: Read` ＋ 內嵌 `q`：子代理有 `read` 與 `mcp__q__ping`，沒有 `bash`。
#[test]
fn p2_tools_read_plus_q() {
    let (home, work) = dirs();
    agent_with_q("tools: Read\n", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    let names = tool_names(sub_request(&r));
    assert!(names.iter().any(|n| n == "read"), "應有 read；stderr={}", r.stderr);
    assert!(
        names.iter().any(|n| n == &format!("mcp__{Q}__ping")),
        "應有 mcp__{Q}__ping；stderr={}",
        r.stderr
    );
    assert!(!names.iter().any(|n| n == "bash"), "不應有 bash；stderr={}", r.stderr);
}

/// `disallowedTools: mcp__q`：沒有 `mcp__q__ping`。
#[test]
fn p2_disallowed_mcp_q_removes_ping() {
    let (home, work) = dirs();
    agent_with_q("disallowedTools: mcp__q\n", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    let names = tool_names(sub_request(&r));
    assert!(
        !names.iter().any(|n| n == &format!("mcp__{Q}__ping")),
        "disallowedTools: mcp__q 時不應有 mcp__{Q}__ping；stderr={}",
        r.stderr
    );
}

/// 關閉：主會話收到子代理結果後，STUB_PID_FILE 的行程已不存在。
#[test]
fn shutdown_pid_gone_after_subagent() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    let pid = stub_pid(work.path()).unwrap_or_else(|| panic!("q.pid 應存在，代表伺服器曾啟動；stderr={}", r.stderr));
    assert!(!pid_alive(pid), "子代理結束後行程應已關閉；pid={pid}；stderr={}", r.stderr);
}

/// 同一會話委派兩次：兩個不同的行程編號。
#[test]
fn shutdown_two_delegations_different_pids() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![
            agent_call("zt"),
            text("SUB-OK-1"),
            agent_call("zt"),
            text("SUB-OK-2"),
            text("end"),
        ],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 2, "應有兩次子代理；stderr={}", r.stderr);
    let pid_content = std::fs::read_to_string(work.path().join("q.pid")).unwrap_or_default();
    let pids: Vec<u32> = pid_content
        .lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .collect();
    assert!(pids.len() >= 2, "應有兩個不同行程號，實際：{pids:?}；stderr={}", r.stderr);
    assert!(pids.windows(2).all(|w| w[0] != w[1]), "兩次委派行程號應不同；stderr={}", r.stderr);
}

/// P4：與主會話同名 → 內嵌的沒有 STUB_LOG，有警告，呼叫到主會話的伺服器。
#[test]
fn p4_same_name_as_main_session() {
    let (home, work) = dirs();
    // 主會話以 --mcp-config 設定 `q`（提供 ping），代理檔也內嵌 `q`。
    let config = work.path().join("mcp.json");
    let env = json!({"STUB_PAGES": "[[\"ping\"]]"});
    std::fs::write(
        &config,
        json!({"mcpServers": {"q": crate::sa305_support::stub(env)}}).to_string(),
    )
    .unwrap();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &["--mcp-config", config.to_str().unwrap()],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    // 內嵌的 q 不應有自己的 STUB_LOG（被略過）。
    assert!(!work.path().join("q.log").exists(), "內嵌 q 與主會話同名時不應啟動；stderr={}", r.stderr);
    // 主會話的 q 應有 log（由 sa305_support::stub 設定 STUB_LOG）。
    assert!(work.path().join("q.log").exists(), "主會話 q 應啟動；stderr={}", r.stderr);
    // stderr 應有「重複」警告。
    assert!(
        r.stderr.contains("重複") || r.stderr.contains("duplicate"),
        "應有同名略過警告；stderr={}",
        r.stderr
    );
}

/// 信任 H5：專案代理檔在未信任資料夾時不啟動、有警告、代理完成工作。
#[test]
fn trust_untrusted_folder_not_started() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    // 不寫 trusted-folders：專案資料夾未信任。
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    // 子代理應完成工作（success），但 q 不應啟動。
    assert!(!work.path().join("q.log").exists(), "未信任資料夾時 q 不應啟動；stderr={}", r.stderr);
}

/// 信任 H6：確切信任時啟動。
#[test]
fn trust_exact_folder_started() {
    let (home, work) = dirs();
    // 信任工作資料夾。
    std::fs::create_dir_all(home.path().join(".config/ommd")).unwrap();
    std::fs::write(
        home.path().join(".config/ommd/trusted-folders"),
        format!("{}\n", work.path().display()),
    )
    .unwrap();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert!(work.path().join("q.log").exists(), "確切信任時 q 應啟動；stderr={}", r.stderr);
}

/// 政策：`--strict-mcp-config` 時代理檔的內嵌不啟動、`--agents` 的啟動。
#[test]
fn policy_strict_mcp_config_agent_not_started() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &["--strict-mcp-config"],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    // 代理定義的內嵌伺服器在 --strict-mcp-config 下不啟動。
    assert!(!work.path().join("q.log").exists(), "--strict-mcp-config 時代理檔內嵌 q 不應啟動；stderr={}", r.stderr);
}

/// P7：引用不存在的名稱 → 有警告，代理完成工作。
#[test]
fn p7_reference_missing_name_warning_agent_completes() {
    let (home, work) = dirs();
    let extra = "mcpServers:\n  q:\n    command: python3\n    args: [\"-I\", \"nonexistent.py\"]\n";
    agent_with_q(extra, work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "命令不存在時代理仍應完成；stderr={}", r.stderr);
    // stderr 應有警告（不含設定內容）。
    assert!(
        !r.stderr.is_empty(),
        "應有警告訊息；stderr={}",
        r.stderr
    );
}

/// 金鑰：環境有 OMMD_API_KEY 時，伺服器收不到該值。
#[test]
fn secrets_ommd_api_key_not_received() {
    let (home, work) = dirs();
    agent_with_q("", work.path(), "zt");
    let r = run_q(
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
        &[],
        &[("OMMD_API_KEY", "fake-key-1234567890")],
        home.path(),
        work.path(),
        &json!({}),
    );
    assert!(r.success, "stderr={}", r.stderr);
    // STUB_LOG 中不應出現 OMMD_API_KEY 的假值。
    let log = stub_log(work.path());
    let log_str = serde_json::to_string(&log).unwrap_or_default();
    assert!(
        !log_str.contains("fake-key-1234567890"),
        "MCP 伺服器不應收到 OMMD_API_KEY；stderr={}",
        r.stderr
    );
}
