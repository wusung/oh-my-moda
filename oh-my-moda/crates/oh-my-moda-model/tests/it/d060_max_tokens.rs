//! D-060：`max_tokens` 解析。明確設定 `OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS`（無效值忽略、不夾）；
//! 否則取模型清單（`GET /v1/models`）輸出上限，沒有就 32000，且不超過 context（只有 context 時取 context/2）。
//! critique（`with_default_max_tokens`）只認 `OMMD_MAX_TOKENS`。anthropic／moda 兩條路徑都以 127.0.0.1 stub 驗證。
//! 環境變數為行程全域：本檔所有測試持 `ENV_LOCK` 序列化，各自設定後清除。

use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ModaModel};
use serde_json::Value;
use std::sync::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

static ENV_LOCK: Mutex<()> = Mutex::new(());

const ANTHROPIC_REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
const MODA_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":"ok"}}]}"#;

fn random_key() -> String {
    format!("test-{:x}", std::process::id() as u64 ^ rand_nanos())
}

fn rand_nanos() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64
}

/// 模型清單（id 與測試用模型 `test-model` 對應）：1b 輸出上限 8192（context 16000）、1c 只有 context 8000、無上限。
const LIST_CAP: &str = r#"{"data":[{"id":"test-model","max_tokens":8192,"max_output_tokens":8192,"max_input_tokens":16000,"context_window":16000}],"has_more":false}"#;
const LIST_CTX: &str = r#"{"data":[{"id":"test-model","max_input_tokens":8000,"context_window":8000}],"has_more":false}"#;
const LIST_PLAIN: &str = r#"{"data":[{"id":"test-model"}],"has_more":false}"#;

/// 讀一個 HTTP 請求，回傳 (請求行, body)。
async fn read_request(sock: &mut tokio::net::TcpStream) -> (String, Vec<u8>) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = sock.read(&mut tmp).await.unwrap();
        assert!(n > 0, "client closed before full request");
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .map(|v| v.trim().parse::<usize>().unwrap())
            .unwrap_or(0);
        if buf.len() >= end + 4 + len {
            let line = head.lines().next().unwrap_or("").to_string();
            return (line, buf[end + 4..end + 4 + len].to_vec());
        }
    }
}

async fn respond(sock: &mut tokio::net::TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    sock.write_all(resp.as_bytes()).await.unwrap();
}

/// stub：`GET …/models` 回 `models`（`None` → 404），第一個 POST 回 `reply` 並回傳其 body（JSON）。
async fn stub(
    reply: &'static str,
    models: Option<&'static str>,
) -> (String, tokio::task::JoinHandle<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        loop {
            let (mut sock, _) = listener.accept().await.unwrap();
            let (line, body) = read_request(&mut sock).await;
            if line.starts_with("get ") {
                match models {
                    Some(list) if line.contains("/models") => respond(&mut sock, "200 OK", list).await,
                    _ => respond(&mut sock, "404 Not Found", "{}").await,
                }
                continue;
            }
            respond(&mut sock, "200 OK", reply).await;
            return serde_json::from_slice(&body).unwrap();
        }
    });
    (base, handle)
}

/// 舊案例：模型清單端點 404（＝清單沒有上限）。
async fn one_shot(reply: &'static str) -> (String, tokio::task::JoinHandle<Value>) {
    stub(reply, None).await
}

fn set_env(ommd: Option<&str>, claude: Option<&str>) {
    // SAFETY: 本檔測試以 ENV_LOCK 序列化，持鎖期間無其他執行緒讀寫這兩個變數。
    unsafe {
        match ommd {
            Some(v) => std::env::set_var("OMMD_MAX_TOKENS", v),
            None => std::env::remove_var("OMMD_MAX_TOKENS"),
        }
        match claude {
            Some(v) => std::env::set_var("CLAUDE_CODE_MAX_OUTPUT_TOKENS", v),
            None => std::env::remove_var("CLAUDE_CODE_MAX_OUTPUT_TOKENS"),
        }
    }
}

async fn anthropic_sent(ommd: Option<&str>, claude: Option<&str>) -> Value {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(ommd, claude);
    let (base, handle) = one_shot(ANTHROPIC_REPLY).await;
    let model = AnthropicModel::new(base, Some(random_key()), "test-model".into());
    let out = model.generate("hi", None).await;
    set_env(None, None);
    out.expect("generate");
    handle.await.unwrap()["max_tokens"].clone()
}

async fn moda_sent(ommd: Option<&str>, claude: Option<&str>) -> Value {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(ommd, claude);
    let (base, handle) = one_shot(MODA_REPLY).await;
    let model = ModaModel::new(base, Some(random_key())).with_default_model(Some("test-model".into())); // D-064：無預設模型
    let out = model.generate("hi", None).await;
    set_env(None, None);
    out.expect("generate");
    handle.await.unwrap()["max_tokens"].clone()
}

#[tokio::test]
async fn a_default_is_32000() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_sent(None, None).await, 32000);
}

#[tokio::test]
async fn b_claude_code_max_output_tokens_used() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_sent(None, Some("12345")).await, 12345);
}

#[tokio::test]
async fn c_ommd_max_tokens_wins_over_claude_code() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_sent(Some("777"), Some("12345")).await, 777);
}

#[tokio::test]
async fn e_invalid_claude_code_value_ignored() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_sent(None, Some("abc")).await, 32000);
    assert_eq!(anthropic_sent(None, Some("0")).await, 32000);
}

#[tokio::test]
async fn e_invalid_ommd_falls_through_to_claude_code() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_sent(Some("0"), Some("12345")).await, 12345);
}

#[tokio::test]
async fn critique_style_default_still_overridable() {
    crate::isolated::isolated!();
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(None, None);
    let (base, handle) = one_shot(ANTHROPIC_REPLY).await;
    let model = AnthropicModel::new(base, Some(random_key()), "m".into())
        .with_default_max_tokens(16384);
    model.generate("hi", None).await.expect("generate");
    assert_eq!(handle.await.unwrap()["max_tokens"], 16384);
}

#[tokio::test]
async fn f_moda_default_is_32000() {
    crate::isolated::isolated!();
    assert_eq!(moda_sent(None, None).await, 32000);
}

#[tokio::test]
async fn f_moda_claude_code_max_output_tokens_used() {
    crate::isolated::isolated!();
    assert_eq!(moda_sent(None, Some("12345")).await, 12345);
    assert_eq!(moda_sent(Some("777"), Some("12345")).await, 777);
}

// ---- D-060 Redo：模型清單上限／context、critique 固定預設 ----

async fn anthropic_with_list(list: &'static str, claude: Option<&str>) -> Value {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(None, claude);
    let (base, handle) = stub(ANTHROPIC_REPLY, Some(list)).await;
    let model = AnthropicModel::new(base, Some(random_key()), "test-model".into());
    let out = model.generate("hi", None).await;
    set_env(None, None);
    out.expect("generate");
    handle.await.unwrap()["max_tokens"].clone()
}

async fn moda_with_list(list: &'static str) -> Value {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(None, None);
    let (base, handle) = stub(MODA_REPLY, Some(list)).await;
    let model = ModaModel::new(base, Some(random_key()))
        .with_default_model(Some("test-model".into()));
    model.generate("hi", None).await.expect("generate");
    handle.await.unwrap()["max_tokens"].clone()
}

async fn critique_sent(ommd: Option<&str>, claude: Option<&str>) -> Value {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_env(ommd, claude);
    let (base, handle) = stub(ANTHROPIC_REPLY, Some(LIST_CAP)).await;
    let model = AnthropicModel::new(base, Some(random_key()), "test-model".into())
        .with_default_max_tokens(16384);
    let out = model.generate("hi", None).await;
    set_env(None, None);
    out.expect("generate");
    handle.await.unwrap()["max_tokens"].clone()
}

#[tokio::test]
async fn g_1b_list_output_limit_8192_used() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_with_list(LIST_CAP, None).await, 8192);
}

#[tokio::test]
async fn g_1c_context_8000_caps_at_half() {
    crate::isolated::isolated!();
    let sent = anthropic_with_list(LIST_CTX, None).await;
    assert_eq!(sent, 4000);
}

#[tokio::test]
async fn g_list_without_limits_is_32000() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_with_list(LIST_PLAIN, None).await, 32000);
}

#[tokio::test]
async fn g_explicit_setting_not_clamped_by_list() {
    crate::isolated::isolated!();
    assert_eq!(anthropic_with_list(LIST_CAP, Some("12345")).await, 12345);
}

#[tokio::test]
async fn h_moda_1b_list_output_limit_8192_used() {
    crate::isolated::isolated!();
    assert_eq!(moda_with_list(LIST_CAP).await, 8192);
}

#[tokio::test]
async fn h_moda_1c_context_8000_caps_at_half() {
    crate::isolated::isolated!();
    assert_eq!(moda_with_list(LIST_CTX).await, 4000);
}

#[tokio::test]
async fn h_moda_list_without_limits_is_32000() {
    crate::isolated::isolated!();
    assert_eq!(moda_with_list(LIST_PLAIN).await, 32000);
}

#[tokio::test]
async fn i_5c_critique_ignores_claude_code_and_list() {
    crate::isolated::isolated!();
    assert_eq!(critique_sent(None, Some("1234")).await, 16384);
    assert_eq!(critique_sent(None, None).await, 16384);
}

#[tokio::test]
async fn i_critique_still_honors_ommd_max_tokens() {
    crate::isolated::isolated!();
    assert_eq!(critique_sent(Some("2345"), Some("1234")).await, 2345);
}
