//! SA-347（批次 5c）：摘要請求的備援模型略過窗口較小的條目（REQ-310 FR-310-14、REQ-174 FR-174-12）。
//!
//! 僅用 scripted stub 與隔離 HOME；不碰真實端點或金鑰。
//! 假伺服器依請求的 `model` 欄位決定回覆，不依順序，並記錄每個 POST 的 `(model, 是否為摘要請求)`。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::d217_support::Sandbox;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "8a347b34-7b34-4b34-8b34-000000000347";
const SESSION_NONE: &str = "8a347b34-7b34-4b34-8b34-000000000348";
const SUMMARY_MARKER: &str = "CRITICAL: Respond with TEXT ONLY";

#[derive(Clone, Debug, Default)]
struct Recorded {
    model: String,
    is_summary: bool,
}

struct StubState {
    main_down: bool,
    models_404: bool,
    first_input: u64,
    recorded: Vec<Recorded>,
}

struct Stub {
    state: Arc<Mutex<StubState>>,
}

impl Stub {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(StubState {
                main_down: false,
                models_404: false,
                first_input: 168_000,
                recorded: Vec::new(),
            })),
        }
    }

    fn set_main_down(&self, down: bool) {
        self.state.lock().unwrap().main_down = down;
    }

    fn set_models_404(&self, v: bool) {
        self.state.lock().unwrap().models_404 = v;
    }

    fn set_first_input(&self, n: u64) {
        self.state.lock().unwrap().first_input = n;
    }

    fn clear_recorded(&self) {
        self.state.lock().unwrap().recorded.clear();
    }

    fn recorded(&self) -> Vec<Recorded> {
        self.state.lock().unwrap().recorded.clone()
    }

    fn start(self) -> (u16, Arc<Mutex<StubState>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
        let port = listener.local_addr().unwrap().port();
        let state = Arc::clone(&self.state);
        let state_thread = Arc::clone(&state);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                if let Some((status, body)) = handle_request(&mut stream, &state_thread) {
                    let _ = stream.write_all(
                        format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len())
                            .as_bytes(),
                    );
                }
            }
        });
        (port, state)
    }
}

fn models_body() -> String {
    r#"{"data":[{"id":"main-m","context_window":200000},{"id":"small-m","context_window":100000},{"id":"same-m","context_window":200000}]}"#.to_string()
}

fn message(content: &str, input: u64, output: u64) -> Value {
    json!({"id":"msg","type":"message","role":"assistant","model":"stub","content":content,"stop_reason":"end_turn","usage":{"input_tokens":input,"output_tokens":output}})
}

fn http_error(code: u64, message: &str) -> Value {
    json!({"__status": code, "__body": {"type":"error","error":{"type":"invalid_request_error","message":message}}})
}

fn handle_request(stream: &mut TcpStream, state: &Arc<Mutex<StubState>>) -> Option<(&'static str, String)> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            let guard = state.lock().unwrap();
            let status = if guard.models_404 { "404 Not Found" } else { "200 OK" };
            let body = if guard.models_404 { "{}".to_string() } else { models_body() };
            return Some((status, body));
        }
        let len: usize = String::from_utf8_lossy(&buf[..pos])
            .to_ascii_lowercase()
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            let body_bytes = &buf[pos + 4..pos + 4 + len];
            let body_str = String::from_utf8_lossy(body_bytes);
            let request: Value = serde_json::from_slice(body_bytes).unwrap_or(Value::Null);
            let model = request.get("model").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let is_summary = body_str.contains(SUMMARY_MARKER);

            let mut guard = state.lock().unwrap();
            guard.recorded.push(Recorded {
                model: model.clone(),
                is_summary,
            });
            let (status, body) = if model == "main-m" {
                if guard.main_down {
                    ("500 Internal Server Error", http_error(503, "main model unavailable").to_string())
                } else {
                    ("200 OK", message("A1", guard.first_input, 1).to_string())
                }
            } else if is_summary {
                ("200 OK", message(&format!("<summary>S-{model}</summary>"), 500, 3).to_string())
            } else {
                ("200 OK", message("A2", 7, 1).to_string())
            };
            return Some((status, body));
        }
    }
    None
}

/// `ommd -p ... --output-format json`，回傳 process Output。
fn ommd_output(sb: &Sandbox, port: u16, args: &[&str]) -> std::process::Output {
    let mut cmd = sb.command(port, args);
    cmd.env("OMMD_MODEL", "main-m")
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd")
}

/// 解析 `--output-format json` 輸出的 usage。
fn usage_of(out: &std::process::Output) -> (u64, u64) {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let value: Value = serde_json::from_str(stdout.trim()).unwrap_or(Value::Null);
    let usage = value.get("usage").and_then(|u| u.as_object());
    let input = usage
        .and_then(|u| u.get("input_tokens").and_then(|v| v.as_u64()))
        .or_else(|| value.get("input_tokens").and_then(|v| v.as_u64()))
        .unwrap_or(0);
    let output = usage
        .and_then(|u| u.get("output_tokens").and_then(|v| v.as_u64()))
        .or_else(|| value.get("output_tokens").and_then(|v| v.as_u64()))
        .unwrap_or(0);
    (input, output)
}

/// 解析 `--output-format json` 輸出的 total_cost_usd。
fn total_cost_of(out: &std::process::Output) -> f64 {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let value: Value = serde_json::from_str(stdout.trim()).unwrap_or(Value::Null);
    value
        .get("total_cost_usd")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0)
}

/// 記錄中摘要請求的計數。
fn summary_count(rec: &[Recorded], model: &str) -> usize {
    rec.iter().filter(|r| r.is_summary && r.model == model).count()
}

/// 記錄中一般請求的計數。
fn plain_count(rec: &[Recorded], model: &str) -> usize {
    rec.iter().filter(|r| !r.is_summary && r.model == model).count()
}

#[test]
fn summary_skips_smaller_fallback_and_uses_the_same_size() {
    let sb = Sandbox::new();
    sb.settings(json!({"fallbackModel": ["small-m", "same-m"]}));
    let (port, state) = Stub::new().start();

    // 第一次：主模型正常（main_down = false）。
    let out1 = ommd_output(
        &sb,
        port,
        &["-p", "first-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out1.status.success(), "第一次執行失敗: {}", String::from_utf8_lossy(&out1.stderr));

    state.lock().unwrap().recorded.clear();
    state.lock().unwrap().main_down = true;

    // 第二次：主模型 503；摘要略過 small-m（窗口 100000 < 200000），送 same-m。
    let out2 = ommd_output(
        &sb,
        port,
        &["-p", "second-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out2.status.success(), "第二次執行失敗: {}", String::from_utf8_lossy(&out2.stderr));

    let stdout2 = String::from_utf8_lossy(&out2.stdout);
    assert!(stdout2.contains("S-same-m"), "主請求未含摘要結果: {stdout2}");

    let rec = state.lock().unwrap().recorded.clone();
    assert_eq!(summary_count(&rec, "small-m"), 0, "small-m 不應收到摘要請求: {rec:?}");
    assert_eq!(summary_count(&rec, "same-m"), 1, "same-m 應收到 1 次摘要請求: {rec:?}");
    assert!(summary_count(&rec, "main-m") >= 1, "main-m 應至少收到 1 次摘要請求(503): {rec:?}");
    assert_eq!(plain_count(&rec, "small-m"), 1, "一般請求應由 small-m 服務 1 次: {rec:?}");
    assert_eq!(plain_count(&rec, "same-m"), 0, "same-m 不應服務一般請求: {rec:?}");

    let (input, output) = usage_of(&out2);
    assert_eq!(input, 507, "usage.input_tokens: ({input}, {output})");
    assert_eq!(output, 4, "usage.output_tokens: ({input}, {output})");
}

#[test]
fn summary_usage_of_the_fallback_is_part_of_the_cost() {
    // 對照組：第一次 input 1000（不觸發壓縮，無摘要），fallbackModel=["same-m"]。
    let sb_ctrl = Sandbox::new();
    sb_ctrl.settings(json!({"fallbackModel": ["same-m"]}));
    let (port_ctrl, state_ctrl) = Stub::new().start();
    state_ctrl.lock().unwrap().first_input = 1000;

    let out_ctrl_1 = ommd_output(
        &sb_ctrl,
        port_ctrl,
        &["-p", "first-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out_ctrl_1.status.success(), "對照第一次失敗: {}", String::from_utf8_lossy(&out_ctrl_1.stderr));
    let cost_ctrl_1 = total_cost_of(&out_ctrl_1);

    state_ctrl.lock().unwrap().recorded.clear();
    state_ctrl.lock().unwrap().main_down = true;
    let out_ctrl_2 = ommd_output(
        &sb_ctrl,
        port_ctrl,
        &["-p", "second-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out_ctrl_2.status.success(), "對照第二次失敗: {}", String::from_utf8_lossy(&out_ctrl_2.stderr));
    let cost_ctrl_2 = total_cost_of(&out_ctrl_2);

    // 對照組沒有摘要請求，第二次僅 general A2：input 7。
    let rec_ctrl = state_ctrl.lock().unwrap().recorded.clone();
    assert_eq!(summary_count(&rec_ctrl, "same-m"), 0, "對照組不應有摘要請求: {rec_ctrl:?}");
    assert_eq!(plain_count(&rec_ctrl, "same-m"), 1, "對照組一般請求由 same-m 服務 1 次: {rec_ctrl:?}");
    let (input_ctrl, _) = usage_of(&out_ctrl_2);
    assert_eq!(input_ctrl, 7, "對照組 usage.input_tokens: {input_ctrl}");

    // 實驗組：第一次 input 168000（觸發壓縮），fallbackModel=["same-m"]。
    let sb_exp = Sandbox::new();
    sb_exp.settings(json!({"fallbackModel": ["same-m"]}));
    let (port_exp, state_exp) = Stub::new().start();

    let out_exp_1 = ommd_output(
        &sb_exp,
        port_exp,
        &["-p", "first-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out_exp_1.status.success(), "實驗第一次失敗: {}", String::from_utf8_lossy(&out_exp_1.stderr));
    let cost_exp_1 = total_cost_of(&out_exp_1);

    state_exp.lock().unwrap().recorded.clear();
    state_exp.lock().unwrap().main_down = true;
    let out_exp_2 = ommd_output(
        &sb_exp,
        port_exp,
        &["-p", "second-turn-question", "--session-id", SESSION, "--output-format", "json"],
    );
    assert!(out_exp_2.status.success(), "實驗第二次失敗: {}", String::from_utf8_lossy(&out_exp_2.stderr));
    let cost_exp_2 = total_cost_of(&out_exp_2);

    let rec_exp = state_exp.lock().unwrap().recorded.clone();
    assert_eq!(summary_count(&rec_exp, "same-m"), 1, "實驗組摘要應送 same-m: {rec_exp:?}");
    let (input_exp, _) = usage_of(&out_exp_2);
    assert_eq!(input_exp, 507, "實驗組 usage.input_tokens: {input_exp}");

    let delta_ctrl = cost_ctrl_2 - cost_ctrl_1;
    let delta_exp = cost_exp_2 - cost_exp_1;
    assert!(
        delta_exp > delta_ctrl,
        "摘要用量應計入會話成本：實驗增量 {delta_exp} > 對照增量 {delta_ctrl}"
    );
}

#[test]
fn only_smaller_fallbacks_behave_like_no_fallback() {
    // fallbackModel=["small-m"]：窗口較小，摘要時全被略過，應與未設定備援模型相同。
    let sb = Sandbox::new();
    sb.settings(json!({"fallbackModel": ["small-m"]}));
    let (port, state) = Stub::new().start();

    let out1 = ommd_output(
        &sb,
        port,
        &["-p", "first-turn-question", "--session-id", SESSION],
    );
    assert!(out1.status.success(), "第一次失敗: {}", String::from_utf8_lossy(&out1.stderr));

    state.lock().unwrap().recorded.clear();
    state.lock().unwrap().main_down = true;
    let out_small = ommd_output(
        &sb,
        port,
        &["-p", "second-turn-question", "--session-id", SESSION],
    );

    let rec = state.lock().unwrap().recorded.clone();
    assert_eq!(
        summary_count(&rec, "small-m"),
        0,
        "small-m 不應收到摘要請求: {rec:?}"
    );

    // 對照組：未設定 fallbackModel。同一個 Stub 先跑第一次（main_down=false），再設 main_down=true 跑第二次。
    let sb_none = Sandbox::new();
    let (port_none, state_none) = Stub::new().start();
    let out_none_1 = ommd_output(
        &sb_none,
        port_none,
        &["-p", "first-turn-question", "--session-id", SESSION_NONE],
    );
    assert!(out_none_1.status.success(), "對照第一次失敗: {}", String::from_utf8_lossy(&out_none_1.stderr));

    state_none.lock().unwrap().recorded.clear();
    state_none.lock().unwrap().main_down = true;
    let out_none_2 = ommd_output(
        &sb_none,
        port_none,
        &["-p", "second-turn-question", "--session-id", SESSION_NONE],
    );

    let esmall = String::from_utf8_lossy(&out_small.stderr);
    let enone = String::from_utf8_lossy(&out_none_2.stderr);
    assert_eq!(
        out_small.status,
        out_none_2.status,
        "結束碼應與未設備援模型相同: small={esmall} none={enone}"
    );
    assert!(!esmall.contains("all fallback models exhausted"), "{esmall}");
    assert!(!enone.contains("all fallback models exhausted"), "{enone}");
}

#[test]
fn unreported_windows_count_as_assumed() {
    // fallbackModel=["unlisted-m"]，GET 清單沒有該模型：兩端窗口皆未知，以 128,000 計算，
    // 128,000 < 200000 → unlisted-m 被略過，收到 0 次摘要請求。
    let sb = Sandbox::new();
    sb.settings(json!({"fallbackModel": ["unlisted-m"]}));
    let (port, state) = Stub::new().start();

    let out1 = ommd_output(
        &sb,
        port,
        &["-p", "first-turn-question", "--session-id", SESSION],
    );
    assert!(out1.status.success(), "第一次失敗: {}", String::from_utf8_lossy(&out1.stderr));

    state.lock().unwrap().recorded.clear();
    state.lock().unwrap().main_down = true;
    let out_known = ommd_output(
        &sb,
        port,
        &["-p", "second-turn-question", "--session-id", SESSION],
    );
    assert!(out_known.status.success(), "第二次失敗: {}", String::from_utf8_lossy(&out_known.stderr));

    let rec_known = state.lock().unwrap().recorded.clone();
    assert_eq!(
        summary_count(&rec_known, "unlisted-m"),
        0,
        "未回報窗口且小於目前模型時應被略過: {rec_known:?}"
    );

    // 對照：GET 清單整個回 404 → 主模型與備援模型窗口皆未知 → 128,000 >= 128,000 → 保留，收到 1 次。
    let sb2 = Sandbox::new();
    sb2.settings(json!({"fallbackModel": ["unlisted-m"]}));
    let (port2, state2) = Stub::new().start();
    state2.lock().unwrap().models_404 = true;

    let out2_1 = ommd_output(
        &sb2,
        port2,
        &["-p", "first-turn-question", "--session-id", SESSION_NONE],
    );
    assert!(out2_1.status.success(), "對照第一次失敗: {}", String::from_utf8_lossy(&out2_1.stderr));

    state2.lock().unwrap().recorded.clear();
    state2.lock().unwrap().main_down = true;
    let out2_2 = ommd_output(
        &sb2,
        port2,
        &["-p", "second-turn-question", "--session-id", SESSION_NONE],
    );
    assert!(out2_2.status.success(), "對照第二次失敗: {}", String::from_utf8_lossy(&out2_2.stderr));

    let rec_404 = state2.lock().unwrap().recorded.clone();
    assert_eq!(
        summary_count(&rec_404, "unlisted-m"),
        1,
        "兩端皆未知時應保留備援模型: {rec_404:?}"
    );
}
