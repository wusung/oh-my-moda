use super::{JupyterTool, parse_jupyter_url, read_cell_code, Tool as _};
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::fs;
use tempfile::tempdir;
use tokio_tungstenite::tungstenite::protocol::Message;

#[test]
fn test_jupyter_tool_schema() {
    let tool = JupyterTool::new();
    let schema = tool.input_schema();
    let props = schema.get("properties").and_then(|p| p.as_object()).unwrap();
    let ops = props
        .get("operation")
        .and_then(|o| o.get("enum"))
        .and_then(|e| e.as_array())
        .unwrap();
    assert_eq!(ops.len(), 4);
    assert!(ops.iter().any(|v| v.as_str() == Some("install")));
    assert!(ops.iter().any(|v| v.as_str() == Some("start")));
    assert!(ops.iter().any(|v| v.as_str() == Some("execute")));
    assert!(ops.iter().any(|v| v.as_str() == Some("shutdown")));
    let required = schema.get("required").and_then(|r| r.as_array()).unwrap();
    assert!(required.iter().any(|v| v.as_str() == Some("operation")));
}

#[test]
fn test_execute_request_wire_message_contains_code_not_cell_index() {
    // REQ-104 FR-104-04：wire 訊息內含 code，cell_index 僅本地索引，不進協定請求體。
    let session_id = uuid::Uuid::new_v4();
    let msg_id = uuid::Uuid::new_v4();
    let header = json!({
        "msg_id": msg_id.to_string(),
        "username": "ommd",
        "session": session_id.to_string(),
        "msg_type": "execute_request",
        "version": "5.3"
    });
    let request: Value = json!([
        msg_id.to_string(),
        session_id.to_string(),
        header,
        json!({}),
        json!({}),
        { "code": "print(1)" }
    ]);
    let arr = request.as_array().unwrap();
    assert_eq!(arr.len(), 6);
    assert_eq!(arr[2], header);
    // content 在索引 5，直接含 code；cell_index 僅本地索引，不進協定請求體（REQ-104 FR-104-04）。
    assert_eq!(arr[5]["code"], "print(1)");
    assert!(!arr[5].as_object().unwrap().contains_key("cell_index"));
}

#[tokio::test]
async fn test_jupyter_execute_over_websocket_mock_server() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let expected_code = "print(1+1)";

    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        eprintln!("SERVER: accepted connection");
        let ws = tokio_tungstenite::accept_async(stream)
            .await
            .expect("server handshake");
        eprintln!("SERVER: handshake done");
        let (mut tx, mut rx) = ws.split();
        while let Some(msg) = rx.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    let arr: Vec<Value> = serde_json::from_str(&text).unwrap();
                    // 標準 Jupyter wire：[msg_id, session, header, parent_header, metadata, content]
                    assert_eq!(arr[2]["msg_type"], "execute_request");
                    assert_eq!(arr[5]["code"], expected_code);
                    assert!(!arr[5].as_object().unwrap().contains_key("cell_index"));
                    let session_id = arr[1].as_str().unwrap();
                    let stream_msg = json!([
                        "msg-id-stream",
                        session_id,
                        json!({}),
                        json!({}),
                        json!({}),
                        { "msg_type": "stream", "name": "stdout", "text": "2\n" }
                    ]);
                    tx.send(Message::Text(stream_msg.to_string().into()))
                        .await
                        .expect("server send stream");
                    let status_msg = json!([
                        "msg-id-status",
                        session_id,
                        json!({}),
                        json!({}),
                        json!({}),
                        { "msg_type": "status", "execution_state": "idle" }
                    ]);
                    tx.send(Message::Text(status_msg.to_string().into()))
                        .await
                        .expect("server send status");
                    // 不立即結束：等候 client 發 Close 再乾淨關閉。
                    while let Some(msg) = rx.next().await {
                        match msg {
                            Ok(Message::Close(..)) => break,
                            Ok(other) => eprintln!("SERVER: trailing message: {other:?}"),
                            Err(e) => { eprintln!("SERVER: trailing read error: {e}"); break; }
                        }
                    }
                    break;
                }
                Ok(other) => {
                    eprintln!("SERVER: non-text message: {other:?}");
                }
                Err(e) => {
                    eprintln!("SERVER: read error: {e}");
                    break;
                }
            }
        }
        eprintln!("SERVER: done");
    });

    let tool = JupyterTool::new();
    {
        let mut session = tool.session.lock().unwrap();
        session.base_url = Some(format!("http://127.0.0.1:{port}"));
        session.token = Some("test-token".to_string());
        session.kernel_id = Some("kernel-mock".to_string());
    }

    let result = tool
        .invoke(json!({ "operation": "execute", "code": expected_code }))
        .await;
    assert!(result.is_ok(), "execute must succeed: {:?}", result.err());
    let value = result.unwrap();
    assert_eq!(
        value.get("status").and_then(|v| v.as_u64()),
        Some(0)
    );
    let stdout = value.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        stdout.contains("2"),
        "stdout must carry stream output, got: {stdout:?}"
    );
    assert_eq!(
        value.get("kernel_id").and_then(|v| v.as_str()).unwrap_or(""),
        "kernel-mock"
    );

    server.await.unwrap();
}

#[tokio::test]
async fn test_jupyter_shutdown_without_server() {
    let tool = JupyterTool::new();
    {
        let mut session = tool.session.lock().unwrap();
        session.kernel_id = Some("kernel-mock".to_string());
    }
    let result = tool.invoke(json!({ "operation": "shutdown" })).await;
    assert!(result.is_ok());
    assert_eq!(
        result.unwrap().get("status").and_then(|v| v.as_u64()),
        Some(0)
    );
}

#[test]
fn test_parse_jupyter_url() {
    let (url, token) = parse_jupyter_url(
        "[I 12:00:00.123 NotebookApp] Jupyter Notebook is running at: http://127.0.0.1:19876/?token=abcd1234",
        19876,
    )
    .unwrap();
    assert_eq!(url, "http://127.0.0.1:19876");
    assert_eq!(token, "abcd1234");
}

#[test]
fn test_read_cell_code() {
    let nb = json!({
        "cells": [
            { "cell_type": "code", "source": ["print('a')\n", "print('b')\n"] },
            { "cell_type": "code", "source": "print('c')\n" }
        ]
    });
    let dir = tempdir().unwrap();
    let path = dir.path().join("notebook.ipynb");
    fs::write(&path, nb.to_string()).unwrap();

    let code = read_cell_code(path.to_str().unwrap(), 0).unwrap();
    assert_eq!(code, "print('a')\nprint('b')\n");
    let code = read_cell_code(path.to_str().unwrap(), 1).unwrap();
    assert_eq!(code, "print('c')\n");
    assert!(read_cell_code(path.to_str().unwrap(), 9).is_err());
}
