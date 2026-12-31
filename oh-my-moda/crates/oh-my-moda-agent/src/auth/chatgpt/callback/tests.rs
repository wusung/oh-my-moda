use super::*;
use crate::auth::chatgpt::authorize::{Attempt, CallbackError};
use crate::auth::chatgpt::callback::Listener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn extract_state(url: &url::Url) -> String {
    url.query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, v)| v.to_string())
        .expect("authorize_url 應包含 state")
}

async fn send_raw_request(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))
        .await
        .expect("連線");
    stream.write_all(request.as_bytes()).await.expect("寫入請求");
    let _ = stream.shutdown().await;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await.expect("讀取回應");
    String::from_utf8_lossy(&buf).to_string()
}

#[tokio::test]
async fn receive_valid_callback_returns_grant() {
    let mut listener = Listener::bind().await.expect("bind");
    let port = listener.port();

    let attempt = Attempt::new(port, None);
    let auth_url = attempt.authorize_url("", None);
    let state = extract_state(&auth_url);

    let callback_url = format!(
        "http://127.0.0.1:{port}/auth/callback?state={state}&code=auth-code-xyz&client_id=oaiapp_test"
    );
    let send_task = tokio::spawn(async move {
        let request = format!(
            "GET {callback_url} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        );
        send_raw_request(port, &request).await
    });

    let grant = listener.receive(&attempt).await.expect("成功");
    assert_eq!(grant.code, "auth-code-xyz");
    assert_eq!(grant.client_id, "oaiapp_test");

    let _ = send_task.await;
}

#[tokio::test]
async fn wrong_path_returns_404() {
    let listener = Listener::bind().await.expect("bind");
    let port = listener.port();

    let request = format!(
        "GET http://127.0.0.1:{port}/other HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    let response = send_raw_request(port, &request).await;
    assert!(response.starts_with("HTTP/1.1 404"), "應回 404：{response}");

    drop(listener);
}

#[tokio::test]
async fn wrong_method_returns_405() {
    let listener = Listener::bind().await.expect("bind");
    let port = listener.port();

    let request = format!(
        "POST http://127.0.0.1:{port}/auth/callback HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    let response = send_raw_request(port, &request).await;
    assert!(response.starts_with("HTTP/1.1 405"), "應回 405：{response}");

    drop(listener);
}

#[tokio::test]
async fn state_mismatch_returns_callback_error() {
    let mut listener = Listener::bind().await.expect("bind");
    let port = listener.port();

    let attempt = Attempt::new(port, None);

    let callback_url = format!(
        "http://127.0.0.1:{port}/auth/callback?state=wrong-state&code=auth-code-xyz&client_id=oaiapp_test"
    );
    let send_task = tokio::spawn(async move {
        let request = format!(
            "GET {callback_url} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        );
        send_raw_request(port, &request).await
    });

    let err = listener.receive(&attempt).await.unwrap_err();
    assert!(matches!(err, CallbackError::State), "{err:?}");

    let _ = send_task.await;
}
