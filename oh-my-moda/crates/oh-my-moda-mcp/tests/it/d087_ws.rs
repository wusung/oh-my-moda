//! D-087 WebSocket MCP 傳輸整合測試（用真的本機 ws stub 伺服器）。
//! 涵蓋：握手成功／列工具／呼叫工具、呼叫途中斷線、非 101、錯誤 Sec-WebSocket-Accept、
//! http:// 網址、initialize 不回覆（逾時）、錯誤訊息不含標頭金鑰。

use oh_my_moda_config::mcp::{McpServer, McpServerEntry};
use oh_my_moda_config::mcp_expand::server_vars;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

fn make_accept(key: &str) -> String {
    use base64::engine::{general_purpose::STANDARD, Engine as _};
    use sha1::{Digest, Sha1};
    let mut hasher = Sha1::new();
    hasher.update(key.as_bytes());
    hasher.update(WS_GUID.as_bytes());
    STANDARD.encode(hasher.finalize())
}

fn server(url: &str, headers: BTreeMap<String, String>) -> McpServer {
    let entry = McpServerEntry {
        kind: Some("ws".to_string()),
        legacy_kind: None,
        command: None,
        args: Vec::new(),
        env: BTreeMap::new(),
        url: Some(url.to_string()),
        headers,
        allowed_commands: Vec::new(),
        timeout: None,
    };
    McpServer::new("ws-test", entry, &server_vars(), "test")
}

fn timeouts() -> McpTimeouts {
    McpTimeouts {
        startup: Duration::from_secs(2),
        ..McpTimeouts::default()
    }
}

enum WsFrame {
    Text(String),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
    Close,
}

async fn read_ws_frame(stream: &mut TcpStream) -> Option<WsFrame> {
    let mut hdr = [0u8; 2];
    if stream.read_exact(&mut hdr).await.is_err() {
        return None;
    }
    let opcode = hdr[0] & 0x0f;
    let masked = hdr[1] & 0x80 != 0;
    let mut len = (hdr[1] & 0x7f) as usize;
    if len == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).await.ok()?;
        len = u16::from_be_bytes(ext) as usize;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).await.ok()?;
        len = u64::from_be_bytes(ext) as usize;
    }
    let mask = if masked {
        let mut m = [0u8; 4];
        stream.read_exact(&mut m).await.ok()?;
        Some(m)
    } else {
        None
    };
    let mut payload = vec![0u8; len];
    if stream.read_exact(&mut payload).await.is_err() {
        return None;
    }
    let payload = if let Some(m) = mask {
        payload.iter().enumerate().map(|(i, b)| b ^ m[i % 4]).collect()
    } else {
        payload
    };
    match opcode {
        0x1 => Some(WsFrame::Text(String::from_utf8_lossy(&payload).into_owned())),
        0x8 => Some(WsFrame::Close),
        0x9 => Some(WsFrame::Ping(payload)),
        0xa => Some(WsFrame::Pong(payload)),
        _ => None,
    }
}

async fn write_ws_text(stream: &mut TcpStream, text: &str) {
    let b = text.as_bytes();
    let mut out = vec![0x81u8, b.len() as u8];
    out.extend_from_slice(b);
    let _ = stream.write_all(&out).await;
}

async fn write_ws_close(stream: &mut TcpStream) {
    let _ = stream.write_all(&[0x88u8, 0x00]).await;
}

/// 正常 stub：握手成功、列工具、呼叫工具；把收到的 HTTP 標頭名稱記錄下來。
async fn normal_stub(headers: Arc<Mutex<Vec<String>>>) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let headers2 = headers.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let headers = headers2.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 1024];
                loop {
                    let n = stream.read(&mut tmp).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let head = String::from_utf8_lossy(&buf);
                for line in head.lines() {
                    if let Some((k, _)) = line.split_once(':') {
                        headers.lock().unwrap().push(k.trim().to_string());
                    }
                }
                let key = head
                    .lines()
                    .find_map(|l| l.strip_prefix("Sec-WebSocket-Key: ").map(|s| s.trim().to_string()))
                    .unwrap_or_default();
                let accept = make_accept(&key);
                let resp = format!(
                    "HTTP/1.1 101 Switching Protocols\r\n\
                     Upgrade: websocket\r\n\
                     Connection: Upgrade\r\n\
                     Sec-WebSocket-Accept: {accept}\r\n\
                     Sec-WebSocket-Protocol: mcp\r\n\r\n"
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                loop {
                    match read_ws_frame(&mut stream).await {
                        Some(WsFrame::Text(text)) => {
                            let frame: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                            let id = frame.get("id").and_then(Value::as_u64).unwrap_or(1);
                            let method = frame.get("method").and_then(Value::as_str).unwrap_or("");
                            let reply = match method {
                                "initialize" => {
                                    json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2025-06-18","capabilities":{}}})
                                }
                                "tools/list" => {
                                    json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"echo","inputSchema":{"type":"object"}}]}})
                                }
                                "tools/call" => {
                                    json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":"pong"}]}})
                                }
                                _ => {
                                    json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}})
                                }
                            };
                            let _ = write_ws_text(&mut stream, &reply.to_string()).await;
                        }
                        Some(WsFrame::Ping(payload)) => {
                            let _ = stream.write_all(&[0x8au8, payload.len() as u8]).await;
                            let _ = stream.write_all(&payload).await;
                        }
                        Some(WsFrame::Close) | None => return,
                        _ => {}
                    }
                }
            });
        }
    });
    port
}

/// 握手後 initialize 不回覆（逾時）。
async fn no_init_reply_stub() -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 1024];
                loop {
                    let n = stream.read(&mut tmp).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let head = String::from_utf8_lossy(&buf);
                let key = head
                    .lines()
                    .find_map(|l| l.strip_prefix("Sec-WebSocket-Key: ").map(|s| s.trim().to_string()))
                    .unwrap_or_default();
                let accept = make_accept(&key);
                let resp = format!(
                    "HTTP/1.1 101 Switching Protocols\r\n\
                     Upgrade: websocket\r\n\
                     Connection: Upgrade\r\n\
                     Sec-WebSocket-Accept: {accept}\r\n\
                     Sec-WebSocket-Protocol: mcp\r\n\r\n"
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                // 收 frame 但不回覆 initialize，讓客戶端逾時。
                loop {
                    if read_ws_frame(&mut stream).await.is_none() {
                        return;
                    }
                }
            });
        }
    });
    port
}

/// tools/call 時斷線。
async fn drop_on_call_stub() -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 1024];
                loop {
                    let n = stream.read(&mut tmp).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let head = String::from_utf8_lossy(&buf);
                let key = head
                    .lines()
                    .find_map(|l| l.strip_prefix("Sec-WebSocket-Key: ").map(|s| s.trim().to_string()))
                    .unwrap_or_default();
                let accept = make_accept(&key);
                let resp = format!(
                    "HTTP/1.1 101 Switching Protocols\r\n\
                     Upgrade: websocket\r\n\
                     Connection: Upgrade\r\n\
                     Sec-WebSocket-Accept: {accept}\r\n\
                     Sec-WebSocket-Protocol: mcp\r\n\r\n"
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                let mut initialized = false;
                loop {
                    match read_ws_frame(&mut stream).await {
                        Some(WsFrame::Text(text)) => {
                            let frame: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                            let id = frame.get("id").and_then(Value::as_u64).unwrap_or(1);
                            let method = frame.get("method").and_then(Value::as_str).unwrap_or("");
                            match method {
                                "initialize" => {
                                    initialized = true;
                                    let _ = write_ws_text(
                                        &mut stream,
                                        &json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2025-06-18","capabilities":{}}}).to_string(),
                                    ).await;
                                }
                                "tools/list" => {
                                    let _ = write_ws_text(
                                        &mut stream,
                                        &json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"echo","inputSchema":{"type":"object"}}]}}).to_string(),
                                    ).await;
                                }
                                "tools/call" if initialized => return, // 斷線
                                _ => {}
                            }
                        }
                        Some(WsFrame::Close) | None => return,
                        _ => {}
                    }
                }
            });
        }
    });
    port
}

/// 非 101 回應。
async fn no_101_stub() -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").await;
        }
    });
    port
}

/// 錯誤的 Sec-WebSocket-Accept。
async fn bad_accept_stub() -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let _ = stream.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: wrong\r\nSec-WebSocket-Protocol: mcp\r\n\r\n").await;
        }
    });
    port
}

async fn client_for(url: &str, headers: BTreeMap<String, String>) -> McpClient {
    McpClient::connect("ws-test", &server(url, headers), timeouts(), None).await.expect("connect")
}

#[tokio::test]
async fn ws_handshake_list_tools_call_tool() {
    let headers = Arc::new(Mutex::new(Vec::new()));
    let port = normal_stub(headers.clone()).await;
    let mut hdrs = BTreeMap::new();
    hdrs.insert("X-Test".to_string(), "secret-key-1234567890".to_string());
    let client = client_for(&format!("ws://127.0.0.1:{port}/mcp"), hdrs).await;
    let tools = client.call_tool("tools/list", json!({})).await.expect("tools/list");
    assert!(tools["result"]["tools"][0]["name"].as_str() == Some("echo"));
    let out = client.call_tool("echo", json!({"text": "hi"})).await.expect("tools/call");
    assert_eq!(out["result"]["content"][0]["text"], "pong");
    let recorded = headers.lock().unwrap().clone();
    assert!(recorded.iter().any(|h| h == "Sec-WebSocket-Protocol"), "recorded={recorded:?}");
    assert!(recorded.iter().any(|h| h == "X-Test"), "recorded={recorded:?}");
    client.shutdown().await;
}

#[tokio::test]
async fn ws_call_tool_drop_on_call_fails_immediately() {
    let port = drop_on_call_stub().await;
    let client = client_for(&format!("ws://127.0.0.1:{port}/mcp"), BTreeMap::new()).await;
    // 先 list 成功
    let _ = client.call_tool("tools/list", json!({})).await.expect("list");
    let err = client.call_tool("echo", json!({})).await
    .err()
    .unwrap();
    let msg = err.to_string();
    assert!(
        msg.contains("closed") || msg.contains("connection"),
        "應立即失敗而非等逾時：{msg}"
    );
    client.shutdown().await;
}

#[tokio::test]
async fn ws_initialize_no_reply_times_out() {
    let port = no_init_reply_stub().await;
    let start = std::time::Instant::now();
    let err = McpClient::connect(
        "ws-test",
        &server(&format!("ws://127.0.0.1:{port}/mcp"), BTreeMap::new()),
        timeouts(),
        None,
    )
    .await
    .err()
    .unwrap();
    let elapsed = start.elapsed();
    assert!(elapsed < Duration::from_secs(10), "應在 startup 逾時內失敗：{elapsed:?}");
    let msg = err.to_string();
    assert!(
        msg.contains("timed out") || msg.contains("upgrade"),
        "{msg}"
    );
}

#[tokio::test]
async fn ws_no_101_fails() {
    let port = no_101_stub().await;
    let err = McpClient::connect(
        "ws-test",
        &server(&format!("ws://127.0.0.1:{port}/mcp"), BTreeMap::new()),
        timeouts(),
        None,
    )
    .await
    .err()
    .unwrap();
    let msg = err.to_string();
    assert!(msg.contains("upgrade") || msg.contains("HTTP"), "{msg}");
}

#[tokio::test]
async fn ws_bad_accept_fails() {
    let port = bad_accept_stub().await;
    let err = McpClient::connect(
        "ws-test",
        &server(&format!("ws://127.0.0.1:{port}/mcp"), BTreeMap::new()),
        timeouts(),
        None,
    )
    .await
    .err()
    .unwrap();
    assert!(err.to_string().contains("Sec-WebSocket-Accept"), "{}", err);
}

#[tokio::test]
async fn ws_http_url_fails() {
    let err = McpClient::connect(
        "ws-test",
        &server("http://127.0.0.1:1/mcp", BTreeMap::new()),
        timeouts(),
        None,
    )
    .await
    .err()
    .unwrap();
    assert!(
        err.to_string().contains("ws or wss"),
        "{}",
        err
    );
}

#[tokio::test]
async fn ws_error_message_does_not_leak_header_secret() {
    let headers = BTreeMap::from([("Authorization".to_string(), "Bearer super-secret-token-1234567890abcdef".to_string())]);
    let port = no_101_stub().await;
    let err = McpClient::connect(
        "ws-test",
        &server(&format!("ws://127.0.0.1:{port}/mcp"), headers),
        timeouts(),
        None,
    )
    .await
    .err()
    .unwrap();
    let msg = err.to_string();
    assert!(!msg.contains("super-secret-token"), "錯誤洩漏標頭：{msg}");
    assert!(!msg.contains("Bearer"), "錯誤洩漏 Bearer：{msg}");
}
