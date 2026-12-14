use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// FR-066-12：將 ommd 以 MCP server 模式暴露，供其他 MCP client 連線。
/// 啟動 TCP 接聽埠，解析 JSON-RPC（MCP）訊息：`initialize` 回傳能力宣告，其餘方法回傳「找不到方法」。
const DEFAULT_PORT: u16 = 3456;

pub(crate) async fn run(debug: bool, verbose: bool) -> Result<()> {
    let port = std::env::var("MCP_SERVE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).await?;
    if debug || verbose {
        println!(
            "ommd MCP server 模式（serve）：監聽 http://{addr}（debug={debug}, verbose={verbose}）"
        );
    } else {
        println!("ommd MCP server 模式（serve）：監聽 http://{addr}（Ctrl+C 中斷）");
    }
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, _peer)) => {
                        let _ = _peer;
                        tokio::spawn(handle_connection(stream));
                    }
                    Err(e) => eprintln!("ommd mcp serve: 接受連線失敗：{e}"),
                }
            }
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    println!("ommd MCP server 已停止。");
    Ok(())
}

async fn handle_connection(stream: TcpStream) {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await.ok().flatten() {
        let response = handle_message(&line);
        let payload = format!("{response}\n");
        if writer.write_all(payload.as_bytes()).await.is_err() {
            break;
        }
    }
}

/// 解析單一 JSON-RPC 訊息並產生回應字串。
fn handle_message(line: &str) -> String {
    let request: serde_json::Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(_) => {
            return r#"{"jsonrpc":"2.0","error":{"code":-32700,"message":"Parse error"},"id":null}"#.to_string();
        }
    };
    let id = request.get("id").cloned();
    let method = request.get("method").and_then(|v| v.as_str()).unwrap_or("");
    match method {
        "initialize" => format!(
            r#"{{"jsonrpc":"2.0","id":{id},"result":{{"capabilities":{{}}}}}}"#,
            id = serde_json::to_string(&id).unwrap_or_else(|_| "null".to_string())
        ),
        _ => format!(
            r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"Method not found"}}}}"#,
            id = serde_json::to_string(&id).unwrap_or_else(|_| "null".to_string())
        ),
    }
}
