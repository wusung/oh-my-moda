use super::*;
use crate::auth::chatgpt::id_token::tests::{jwks, token};
use crate::auth::chatgpt::test_server::{account, file, signed_in, TestServer, CLIENT, NOW, SUBJECT};
use crate::auth::chatgpt::PLAN_SCOPE;
use serde_json::{json, Value};
use std::future::pending;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

const CODE: &str = "AUTH-CODE-1c9e44";
const EMAIL: &str = "user@example.com";

fn reply() -> Value {
    json!({"access_token": "NEW-ACCESS-0be1", "refresh_token": "NEW-REFRESH-6d2f", "id_token": token("valid"),
        "scope": format!("openid {PLAN_SCOPE}"), "expires_in": 3600})
}

async fn server() -> TestServer {
    TestServer::start(&[("/token", &[(200, reply())]), ("/jwks", &[(200, jwks())])]).await
}

/// 另一個已登入的帳號。
fn other() -> Account {
    Account { client_id: "oaiapp_other".to_string(), subject: "user-other".to_string(), ..account(NOW + 3600) }
}

/// 開始登入；nonce 換成與測試資料的 ID token 相同。
async fn start(store: &Store, returning: Option<&Account>) -> Login {
    let mut login = Login::start(store, returning).await.unwrap();
    login.attempt.set_nonce("nonce-test");
    login
}

fn param(login: &Login, name: &str) -> Option<String> {
    login.url().query_pairs().find(|(key, _)| key == name).map(|(_, value)| value.into_owned())
}

/// 瀏覽器最後停留的網址。
fn callback(login: &Login) -> String {
    let state = param(login, "state").unwrap();
    format!("{}?state={state}&code={CODE}&client_id={CLIENT}", param(login, "redirect_uri").unwrap())
}

/// 模擬瀏覽器開啟 `url`，回傳收到的頁面。
async fn open(url: &str) -> String {
    let url = Url::parse(url).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", url.port().unwrap())).await.unwrap();
    let request = format!("GET {}?{} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n", url.path(), url.query().unwrap());
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut page = String::new();
    stream.read_to_string(&mut page).await.unwrap();
    page
}

/// 登入成功：已設為使用中，原本的帳號還在；換取 token 的請求帶著這次的回呼位址。
#[track_caller]
fn assert_signed_in(result: Result<Account, LoginError>, store: &Store, server: &TestServer, redirect_uri: &str) {
    let account = result.unwrap();
    assert_eq!((account.client_id.as_str(), account.subject.as_str(), account.email.as_deref()), (CLIENT, SUBJECT, Some(EMAIL)));
    let saved = store.load().unwrap();
    assert!(saved.active() == Some(&account) && saved.accounts().contains(&other()));
    let sent = &server.requests()[0];
    assert_eq!(sent.line, "POST /token");
    for (name, value) in [("code", CODE), ("client_id", CLIENT), ("redirect_uri", redirect_uri)] {
        assert!(sent.form.contains(&(name.to_string(), value.to_string())), "{name}：{sent:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_browser_callback_signs_in() {
    let (_dir, store) = signed_in(other());
    let server = server().await;
    let login = start(&store, None).await;
    let (url, redirect_uri, endpoints) = (callback(&login), param(&login, "redirect_uri").unwrap(), server.endpoints());
    assert_eq!(redirect_uri, format!("http://127.0.0.1:{}/auth/callback", login.port()));
    let (result, page) = tokio::join!(login.finish_with(&store, &endpoints, pending(), || NOW), open(&url));
    assert!(page.starts_with("HTTP/1.1 200 "), "{page}");
    assert_signed_in(result, &store, &server, &redirect_uri);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pasted_url_signs_in() {
    let (_dir, store) = signed_in(other());
    let server = server().await;
    let login = start(&store, None).await;
    let (url, redirect_uri) = (callback(&login), param(&login, "redirect_uri").unwrap());
    let result = login.finish_with(&store, &server.endpoints(), async { format!("  {url}\n") }, || NOW).await;
    assert_signed_in(result, &store, &server, &redirect_uri);
}

fn other_port(url: &str) -> String {
    let mut url = Url::parse(url).unwrap();
    url.set_port(Some(1)).unwrap();
    url.to_string()
}

/// 每一列與會成功的網址只差一處。都不送請求、不改帳號檔，錯誤也不含授權碼與 `state`。
#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_pasted_url_is_refused() {
    let edits: [(&str, fn(&str) -> String, &str); 7] = [
        ("state", |url| url.replace("state=", "state=x"), "Callback(State)"),
        ("host", |url| url.replace("127.0.0.1", "localhost"), "InvalidUrl"),
        ("scheme", |url| url.replace("http:", "https:"), "InvalidUrl"),
        ("path", |url| url.replace("/auth/callback", "/auth/other"), "InvalidUrl"),
        ("port", other_port, "InvalidUrl"),
        ("沒有 scheme", |url| url.replace("http://", ""), "InvalidUrl"),
        ("空白", |_| String::new(), "InvalidUrl"),
    ];
    for (name, edit, expected) in edits {
        let (dir, store) = signed_in(other());
        let server = server().await;
        let login = start(&store, None).await;
        let (before, state, url) = (file(&dir), param(&login, "state").unwrap(), callback(&login));
        let error = login.finish_with(&store, &server.endpoints(), async { edit(&url) }, || NOW).await.unwrap_err();
        assert_eq!(format!("{error:?}"), expected, "{name}");
        assert_eq!((file(&dir), server.requests().len()), (before, 0), "{name}");
        assert!(!format!("{error}").contains(CODE) && !format!("{error}").contains(&state), "{name}：{error}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_returning_account_keeps_its_client_id_and_must_be_the_same() {
    let known = Account { email: Some(EMAIL.to_string()), ..account(NOW + 3600) };
    let (_dir, store) = signed_in(known.clone());
    let first = start(&store, None).await;
    assert_eq!(param(&first, "agent_name_hint").as_deref(), Some("ommd"));

    let login = start(&store, Some(&known)).await;
    assert_eq!(param(&login, "client_id").as_deref(), Some(CLIENT));
    assert_eq!(param(&login, "login_hint").as_deref(), Some(EMAIL));
    assert_eq!(param(&login, "ext_agent_host_id"), param(&first, "ext_agent_host_id"));
    assert!(param(&login, "agent_name_hint").is_none() && param(&login, "id_token_hint").is_none());
    assert!(!login.url().as_str().contains(&known.tokens.as_ref().unwrap().id_token));
    let url = callback(&login);
    let server = server().await;
    login.finish_with(&store, &server.endpoints(), async { url }, || NOW).await.unwrap();
    assert_eq!(store.load().unwrap().accounts().len(), 1);

    // 同一個 client ID、不同的人：拒絕，已保存的帳號不變。
    let someone = Account { subject: "user-someone".to_string(), ..known };
    let (dir, store) = signed_in(someone.clone());
    let login = start(&store, Some(&someone)).await;
    let (before, url) = (file(&dir), callback(&login));
    let error = login.finish_with(&store, &server.endpoints(), async { url }, || NOW).await.unwrap_err();
    assert!(matches!(error, LoginError::SignIn(SignInError::DifferentAccount)), "{error:?}");
    assert_eq!(file(&dir), before);
}

/// 對外的 `finish` 使用真實時間：測試資料的 ID token 已過期，要被拒絕。
#[tokio::test(flavor = "multi_thread")]
async fn finish_checks_the_token_against_the_real_time() {
    let (dir, store) = signed_in(other());
    let server = server().await;
    let login = start(&store, None).await;
    let (before, url) = (file(&dir), callback(&login));
    let error = login.finish(&store, &server.endpoints(), async { url }).await.unwrap_err();
    assert!(matches!(error, LoginError::SignIn(SignInError::IdToken(_))), "{error:?}");
    assert_eq!(file(&dir), before);
}
