use super::*;

const CODE: &str = "AUTH-CODE-1c9e44";

fn state(attempt: &Attempt) -> String {
    let url = attempt.authorize_url("urn:uuid:test", None);
    url.query_pairs().find(|(key, _)| key == "state").unwrap().1.into_owned()
}

fn get(state: &str) -> String {
    format!("GET {PATH}?state={state}&code={CODE}&client_id=oaiapp_test HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
}

/// 送出一個請求並收完回覆；連線被關閉時為空字串。
async fn send(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut reply = Vec::new();
    let _ = stream.write_all(request.as_bytes()).await;
    let _ = stream.read_to_end(&mut reply).await;
    String::from_utf8(reply).unwrap()
}

async fn start() -> (u16, String, tokio::task::JoinHandle<Result<Grant, CallbackError>>) {
    let listener = Listener::bind().await.unwrap();
    let port = listener.port();
    let attempt = Attempt::new(port, None);
    let state = state(&attempt);
    (port, state, tokio::spawn(async move { listener.receive(&attempt).await }))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_valid_callback_returns_the_grant() {
    let (port, state, result) = start().await;
    let page = send(port, &get(&state)).await;
    let grant = result.await.unwrap().ok().unwrap();
    assert_eq!((grant.code.as_str(), grant.client_id.as_str()), (CODE, "oaiapp_test"));
    assert!(page.starts_with("HTTP/1.1 200 ") && page.contains("已收到授權"), "{page}");
    for header in ["Cache-Control: no-store", "Referrer-Policy: no-referrer", "Connection: close"] {
        assert!(page.contains(header), "{page}");
    }
    assert!(!page.contains(CODE) && !page.contains(&state), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_callback_says_so() {
    let (port, _, result) = start().await;
    let page = send(port, &get("wrong-state-value")).await;
    assert!(matches!(result.await.unwrap(), Err(CallbackError::State)));
    assert!(page.starts_with("HTTP/1.1 400 ") && page.contains("授權沒有完成"), "{page}");
    assert!(!page.contains(CODE) && !page.contains("wrong-state-value"), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn other_requests_do_not_end_the_wait() {
    let (port, state, result) = start().await;
    let rows = [
        ("GET /favicon.ico HTTP/1.1\r\n\r\n".to_string(), "HTTP/1.1 404 "),
        (format!("GET {PATH}/x?state={state}&code=c HTTP/1.1\r\n\r\n"), "HTTP/1.1 404 "),
        (get(&state).replacen("GET", "POST", 1), "HTTP/1.1 405 "),
        (get(&state).replacen("HTTP/1.1", "SPDY/3", 1), ""),
        (format!("GET {PATH}?state={state}&code={} HTTP/1.1\r\n\r\n", "c".repeat(MAX_HEAD)), ""),
    ];
    for (request, expected) in rows {
        let reply = send(port, &request).await;
        assert!(if expected.is_empty() { reply.is_empty() } else { reply.starts_with(expected) }, "{expected}：{reply}");
        assert!(!result.is_finished(), "{expected}");
    }
    assert!(send(port, &get(&state)).await.starts_with("HTTP/1.1 200 "));
    assert!(result.await.unwrap().is_ok());
}

/// 瀏覽器會先開不送資料的連線。
#[tokio::test(flavor = "multi_thread")]
async fn an_idle_connection_does_not_block_the_callback() {
    let (port, state, result) = start().await;
    let _idle = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let page = tokio::time::timeout(READ_TIMEOUT / 2, send(port, &get(&state))).await.expect("被閒置的連線擋住");
    assert!(page.starts_with("HTTP/1.1 200 "), "{page}");
    assert!(result.await.unwrap().is_ok());
}

/// 請求可能分成幾段送達。
#[tokio::test(flavor = "multi_thread")]
async fn a_request_may_arrive_in_pieces() {
    let (port, state, result) = start().await;
    let request = get(&state);
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    for part in [&request[..20], &request[20..]] {
        stream.write_all(part.as_bytes()).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(result.await.unwrap().is_ok());
}
