//! D-060：主迴圈 `max_tokens` 預設 32000，優先序
//! `OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS` > 預設；無效值（非整數、0）忽略。
//! anthropic 與 moda 兩條路徑都以 127.0.0.1 stub 記錄請求 body 驗證。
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

/// 接受一個連線，回 `reply`，回傳請求 body（JSON）。
async fn one_shot(reply: &'static str) -> (String, tokio::task::JoinHandle<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut tmp = [0u8; 8192];
        let body = loop {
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
                break buf[end + 4..end + 4 + len].to_vec();
            }
        };
        let resp = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            reply.len(),
            reply
        );
        sock.write_all(resp.as_bytes()).await.unwrap();
        serde_json::from_slice(&body).unwrap()
    });
    (base, handle)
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
    assert_eq!(anthropic_sent(None, None).await, 32000);
}

#[tokio::test]
async fn b_claude_code_max_output_tokens_used() {
    assert_eq!(anthropic_sent(None, Some("12345")).await, 12345);
}

#[tokio::test]
async fn c_ommd_max_tokens_wins_over_claude_code() {
    assert_eq!(anthropic_sent(Some("777"), Some("12345")).await, 777);
}

#[tokio::test]
async fn e_invalid_claude_code_value_ignored() {
    assert_eq!(anthropic_sent(None, Some("abc")).await, 32000);
    assert_eq!(anthropic_sent(None, Some("0")).await, 32000);
}

#[tokio::test]
async fn e_invalid_ommd_falls_through_to_claude_code() {
    assert_eq!(anthropic_sent(Some("0"), Some("12345")).await, 12345);
}

#[tokio::test]
async fn critique_style_default_still_overridable() {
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
    assert_eq!(moda_sent(None, None).await, 32000);
}

#[tokio::test]
async fn f_moda_claude_code_max_output_tokens_used() {
    assert_eq!(moda_sent(None, Some("12345")).await, 12345);
    assert_eq!(moda_sent(Some("777"), Some("12345")).await, 777);
}
