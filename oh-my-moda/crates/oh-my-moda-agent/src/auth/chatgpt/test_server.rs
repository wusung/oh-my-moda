//! 測試用的假伺服器：每個路徑依序回覆準備好的內容，用完後重複最後一個，並記錄收到的請求。

use super::accounts::{Account, Store, Tokens};
use super::endpoints::Endpoints;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use url::form_urlencoded;

pub(super) const NOW: i64 = 1_790_000_000;
pub(super) const CLIENT: &str = "oaiapp_test";
pub(super) const SUBJECT: &str = "user-test-1";
pub(super) const ACCESS: &str = "OLD-ACCESS-5f1c0a7e";
pub(super) const REFRESH: &str = "OLD-REFRESH-93bd21c4";

/// 一個到期時間為 `expires_at` 的已登入帳號。
pub(super) fn account(expires_at: i64) -> Account {
    let tokens = Tokens {
        access_token: ACCESS.to_string(),
        refresh_token: REFRESH.to_string(),
        id_token: "OLD-ID-77aa".to_string(),
        scopes: vec!["old.scope".to_string()],
        expires_at,
        earliest_refresh_at: None,
    };
    Account { client_id: CLIENT.to_string(), subject: SUBJECT.to_string(), email: None, tokens: Some(tokens) }
}

/// 暫存目錄中的帳號檔，已登入 `account`。
pub(super) fn signed_in(account: Account) -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path());
    store.update(|saved| Ok(saved.sign_in(account))).unwrap();
    (dir, store)
}

/// 帳號檔的原始內容。
pub(super) fn file(dir: &tempfile::TempDir) -> String {
    std::fs::read_to_string(dir.path().join("chatgpt/accounts.json")).unwrap()
}

/// 收到的請求；`form` 依欄位名稱排序。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Request {
    pub line: String,
    pub form: Vec<(String, String)>,
}

struct State {
    replies: HashMap<String, Vec<(u16, Value)>>,
    requests: Vec<Request>,
    delay: Duration,
}

pub(super) struct TestServer {
    base: String,
    state: Arc<Mutex<State>>,
}

impl TestServer {
    pub async fn start(replies: &[(&str, &[(u16, Value)])]) -> Self {
        Self::delayed(replies, Duration::ZERO).await
    }

    /// 收到請求後等 `delay` 才回覆。
    pub async fn delayed(replies: &[(&str, &[(u16, Value)])], delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let replies = replies.iter().map(|(path, list)| (path.to_string(), list.to_vec())).collect();
        let state = Arc::new(Mutex::new(State { replies, requests: Vec::new(), delay }));
        let shared = state.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(answer(stream, shared.clone()));
            }
        });
        Self { base, state }
    }

    pub fn endpoints(&self) -> Endpoints {
        Endpoints::at(&self.base)
    }

    pub fn requests(&self) -> Vec<Request> {
        self.state.lock().unwrap().requests.clone()
    }

    /// 等到收到第 `n` 個請求。
    pub async fn received(&self, n: usize) {
        while self.requests().len() < n {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}

async fn answer(mut stream: TcpStream, state: Arc<Mutex<State>>) {
    let (mut data, mut chunk) = (Vec::new(), [0; 4096]);
    let (head, body) = loop {
        let read = stream.read(&mut chunk).await.unwrap_or(0);
        if read == 0 {
            return;
        }
        data.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&data).into_owned();
        let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
        let length = head.to_ascii_lowercase().lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if body.len() >= length.unwrap_or(0) {
            break (head.to_string(), body.to_string());
        }
    };
    let line = head.lines().next().unwrap().trim_end_matches(" HTTP/1.1").to_string();
    let mut form: Vec<(String, String)> = form_urlencoded::parse(body.as_bytes()).into_owned().collect();
    form.sort();
    let path = line.split(' ').nth(1).unwrap().to_string();
    let ((status, body), delay) = {
        let mut state = state.lock().unwrap();
        state.requests.push(Request { line, form });
        let list = state.replies.get_mut(&path).unwrap_or_else(|| panic!("沒有準備 {path} 的回覆"));
        let reply = if list.len() > 1 { list.remove(0) } else { list[0].clone() };
        (reply, state.delay)
    };
    tokio::time::sleep(delay).await;
    let location = body["location"].as_str().map(|to| format!("Location: {to}\r\n")).unwrap_or_default();
    let body = body.to_string();
    let reply = format!("HTTP/1.1 {status} Test\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let _ = stream.write_all(reply.as_bytes()).await;
}
