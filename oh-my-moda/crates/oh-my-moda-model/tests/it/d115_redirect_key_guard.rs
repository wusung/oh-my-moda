//! D-115（REQ-292 FR-292-10、AC-292-18）：帶模型金鑰的請求不跟隨跨主機／跨埠重新導向。
//! anthropic、moda、模型清單三條路徑都以本機 stub 驗證；金鑰為假值。

use oh_my_moda_model::anthropic::KeyResolver;
use oh_my_moda_model::chat_completions::{ChatCompletionsModel, ChatConfig, ExtraHeaders};
use oh_my_moda_model::chat_completions::config::MaxTokensField;
use oh_my_moda_model::chat_completions::protocol::Protocol;
use oh_my_moda_model::tls::{self, RedirectRefused};
use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ModaModel, model_limits};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const KEY: &str = "fake-key-d115";
const QUERY_SECRET: &str = "query-secret-d115";
const ANTHROPIC_REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
const MODA_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":"ok"}}]}"#;
const MODELS_REPLY: &str = r#"{"data":[{"id":"m","max_output_tokens":4096}]}"#;

/// 收到的請求（標頭與本文原文）。
type Seen = Arc<Mutex<Vec<String>>>;

async fn read_request(sock: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = sock.read(&mut tmp).await.unwrap_or(0);
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf).to_string();
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            if n == 0 {
                return text;
            }
            continue;
        };
        let len = head
            .to_ascii_lowercase()
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
            .unwrap_or(0);
        if n == 0 || body.len() >= len {
            return text;
        }
    }
}

/// 起一個 stub：`route(請求行)` 回 `Err(location)` 時送 307，`Ok(body)` 時送 200。
async fn stub_at<F>(addr: &str, route: F) -> (std::net::SocketAddr, Seen)
where
    F: Fn(&str) -> Result<String, String> + Send + 'static,
{
    let listener = TcpListener::bind(addr).await.unwrap();
    let local = listener.local_addr().unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let request = read_request(&mut sock).await;
            let line = request.lines().next().unwrap_or("").to_string();
            log.lock().unwrap().push(request);
            let response = match route(&line) {
                Ok(body) => format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                ),
                Err(location) => format!(
                    "HTTP/1.1 307 Temporary Redirect\r\nlocation: {location}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                ),
            };
            let _ = sock.write_all(response.as_bytes()).await;
        }
    });
    (local, seen)
}

fn reply_for(line: &str) -> String {
    let reply = if line.contains("/models") {
        MODELS_REPLY
    } else if line.contains("/chat/completions") {
        MODA_REPLY
    } else {
        ANTHROPIC_REPLY
    };
    reply.to_string()
}

fn anthropic(base: &str) -> AnthropicModel {
    AnthropicModel::new(base.to_string(), Some(KEY.into()), "m".into()).with_default_max_tokens(1024)
}

fn moda(base: &str) -> ModaModel {
    ModaModel::new(base.to_string(), Some(KEY.into())).with_default_model(Some("m".into()))
}

/// 不同連接埠，以及同埠不同主機（127.0.0.2）兩種目標。
async fn cross_targets() -> Vec<(String, Seen, String, Seen)> {
    let mut out = Vec::new();
    for other_host in [false, true] {
        let target: Arc<Mutex<String>> = Arc::default();
        let dest = target.clone();
        let (first, first_seen) = stub_at("127.0.0.1:0", move |_| {
            Err(format!("http://{}/steal?token={QUERY_SECRET}", dest.lock().unwrap()))
        })
        .await;
        let bind = if other_host { format!("127.0.0.2:{}", first.port()) } else { "127.0.0.1:0".into() };
        let (second, second_seen) = stub_at(&bind, |line| Ok(reply_for(line))).await;
        *target.lock().unwrap() = second.to_string();
        out.push((format!("http://{first}"), first_seen, second.to_string(), second_seen));
    }
    out
}

fn assert_refused(err: &anyhow::Error, target: &str, second: &Seen) {
    assert!(err.downcast_ref::<RedirectRefused>().is_some(), "須可由型別辨識：{err:?}");
    let leaked = second.lock().unwrap().clone();
    assert!(leaked.is_empty(), "第二個 stub 不得收到請求：{leaked:?}");
    for text in [format!("{err}"), format!("{err:#}"), format!("{err:?}")] {
        assert!(text.contains(target), "須顯示目標主機 {target}：{text}");
        for hidden in [KEY, QUERY_SECRET, "/steal"] {
            assert!(!text.contains(hidden), "不得含 {hidden}：{text}");
        }
    }
}

fn count(seen: &Seen, method: &str) -> usize {
    seen.lock().unwrap().iter().filter(|r| r.starts_with(method)).count()
}

#[tokio::test]
async fn anthropic_does_not_follow_cross_host_redirect() {
    for (base, first, target, second) in cross_targets().await {
        let err = anthropic(&base).generate("hi", None).await.expect_err("must fail");
        assert_refused(&err, &target, &second);
        assert_eq!(count(&first, "POST"), 1, "不得重試");
    }
}

#[tokio::test]
async fn moda_does_not_follow_cross_host_redirect() {
    for (base, first, target, second) in cross_targets().await {
        let err = moda(&base).generate("hi", None).await.expect_err("must fail");
        assert_refused(&err, &target, &second);
        assert_eq!(count(&first, "POST"), 1, "不得重試");
    }
}

#[tokio::test]
async fn model_lists_do_not_follow_cross_host_redirect() {
    for (base, first, target, second) in cross_targets().await {
        let err = anthropic(&base).list_models().await.expect_err("must fail");
        assert_refused(&err, &target, &second);
        assert_eq!(count(&first, "GET"), 1, "不得重試");
        // 上限查詢：失敗視為清單沒有上限（D-060），同樣不得送到第二個主機。
        let _ = AnthropicModel::new(base.clone(), Some(KEY.into()), "m".into()).generate("hi", None).await;
        assert_eq!(count(&first, "GET"), 2);
        assert_eq!(model_limits::cached_limits(&base, "m"), Default::default());
        assert_eq!(second.lock().unwrap().len(), 0);
    }
}

#[tokio::test]
async fn same_host_and_port_redirect_is_followed() {
    let (addr, seen) = stub_at("127.0.0.1:0", |line| {
        let path = line.split(' ').nth(1).unwrap_or("/");
        if path.starts_with("/moved") { Ok(reply_for(line)) } else { Err(format!("/moved{path}")) }
    })
    .await;
    let base = format!("http://{addr}");
    assert_eq!(anthropic(&base).generate("hi", None).await.expect("anthropic").text, "ok");
    assert_eq!(moda(&base).generate("hi", None).await.expect("moda").text, "ok");
    assert_eq!(anthropic(&base).list_models().await.expect("models"), vec!["m"]);
    let seen = seen.lock().unwrap();
    let moved: Vec<_> = seen.iter().filter(|r| r.contains(" /moved")).collect();
    assert!(moved.iter().all(|r| r.contains(KEY)), "同主機跟隨時須保留金鑰");
    assert!(moved.iter().any(|r| r.starts_with("POST /moved/v1/messages") && r.contains("\"hi\"")));
}

/// 不帶金鑰的 client（WebFetch、安裝、更新等）照常跟隨跨主機重新導向。
#[tokio::test]
async fn default_client_still_follows_cross_host_redirect() {
    for (base, _, _, second) in cross_targets().await {
        let status = tls::client().get(&base).send().await.expect("follow").status();
        assert!(status.is_success());
        assert_eq!(second.lock().unwrap().len(), 1);
    }
}

fn chat(base: &str) -> ChatCompletionsModel {
    let key = KEY.to_string();
    let resolver: KeyResolver = Arc::new(move || Ok(Some(key.clone())));
    let config = ChatConfig {
        provider_id: "acme".into(),
        base_url: base.to_string(),
        model: "m".into(),
        version: "0.1.0".into(),
        headers: ExtraHeaders::new(),
        max_tokens_field: MaxTokensField::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: Vec::new(),
        key_source: None,
        protocol: Protocol::default(),
        reasoning_summary: false,
    };
    ChatCompletionsModel::new(config, Some(resolver))
}

#[tokio::test]
async fn chat_completions_does_not_follow_cross_host_redirect() {
    for (base, first, target, second) in cross_targets().await {
        let err = chat(&base).generate("hi", None).await.expect_err("must fail");
        assert_refused(&err, &target, &second);
        assert_eq!(count(&first, "POST"), 1, "不得重試");
        let err = chat(&base).list_models().await.expect_err("must fail");
        assert_refused(&err, &target, &second);
        assert_eq!(count(&first, "GET"), 1, "不得重試");
        let seen = first.lock().unwrap().clone();
        assert!(
            seen.iter().any(|r| r.contains(KEY)),
            "第一個伺服器須收到金鑰：{seen:?}"
        );
    }
}
