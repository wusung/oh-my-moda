use super::*;
use crate::auth::chatgpt::accounts::{Account, Store, Tokens};
use crate::auth::chatgpt::authorize::CallbackError;
use crate::auth::chatgpt::id_token::tests::jwks;
use crate::auth::chatgpt::sign_in::SignInError;
use crate::auth::chatgpt::test_server::{file, signed_in, TestServer, CLIENT, NOW, SUBJECT};
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use url::Url;

const CODE: &str = "AUTH-CODE-1c9e44";

fn tokens() -> Tokens {
    Tokens {
        access_token: "OLD-ACCESS-5f1c0a7e".to_string(),
        refresh_token: "OLD-REFRESH-93bd21c4".to_string(),
        id_token: "OLD-ID-77aa".to_string(),
        scopes: vec!["chatgpt.tokens.use.direct".to_string()],
        expires_at: NOW + 3600,
        earliest_refresh_at: None,
    }
}

fn account_with_tokens() -> Account {
    Account {
        client_id: CLIENT.to_string(),
        subject: SUBJECT.to_string(),
        email: Some("user@example.com".to_string()),
        tokens: Some(tokens()),
    }
}

fn token_reply() -> (u16, serde_json::Value) {
    (
        200,
        json!({
            "access_token": "NEW-ACCESS-7e2a",
            "refresh_token": "NEW-REFRESH-3c8f",
            "id_token": "OLD-ID-77aa",
            "scope": "openid profile email",
            "expires_in": 3600,
        }),
    )
}

async fn server() -> TestServer {
    TestServer::start(&[("/token", &[token_reply()]), ("/jwks", &[(200, jwks())])]).await
}

/// 向本機監聽埠送一個 HTTP GET 並讀完回覆。
async fn send_callback(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut reply = Vec::new();
    let _ = stream.write_all(request.as_bytes()).await;
    let _ = stream.read_to_end(&mut reply).await;
    String::from_utf8(reply).unwrap()
}

fn state_of(url: &Url) -> String {
    url.query_pairs()
        .find(|(key, _)| key == "state")
        .unwrap()
        .1
        .into_owned()
}

/// 以「瀏覽器回呼」先到的方式完成 login.finish；nonce 隨機，ID token 驗證會失敗，
/// 但 token 端點一定已收到授權碼。
async fn finish_with_browser_callback(store: &Store, endpoints: &Endpoints, login: Login, port: u16, state: &str) -> Result<Account, LoginError> {
    let store_c = store.clone();
    let handle = tokio::spawn(async move {
        login.finish(&store_c, endpoints, std::future::pending::<String>()).await
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    let request = format!(
        "GET /auth/callback?state={state}&code={CODE}&client_id=issued-client-1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"
    );
    let _page = send_callback(port, &request).await;
    handle.await.expect("登入工作應完成")
}

/// 以貼上的網址先到的方式完成 login.finish。
async fn finish_with_pasted_url(store: &Store, endpoints: &Endpoints, login: Login, pasted: String) -> Result<Account, LoginError> {
    let store_c = store.clone();
    let handle = tokio::spawn(async move {
        login.finish(&store_c, endpoints, async move { pasted }).await
    });
    handle.await.expect("登入工作應完成")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_browser_callback_is_exchanged() {
    let (_dir, store) = signed_in(account_with_tokens());
    let server = server().await;
    let endpoints = server.endpoints();
    let login = Login::start(&store, None).await.expect("開始登入應成功");
    let port = login.port();
    let state = state_of(login.url());

    let result = finish_with_browser_callback(&store, &endpoints, login, port, &state).await;
    assert!(
        matches!(result, Err(LoginError::SignIn(SignInError::IdToken(_)))),
        "預期 ID token 驗證因隨機 nonce 不符而失敗：{result:?}"
    );

    let requests = server.requests();
    assert!(!requests.is_empty(), "token 端點應收到換取請求");
    assert_eq!(requests[0].line, "POST /token");
    let form: HashMap<String, String> = requests[0].form.iter().cloned().collect();
    assert_eq!(form.get("code"), Some(&CODE.to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pasted_url_is_exchanged() {
    let (_dir, store) = signed_in(account_with_tokens());
    let server = server().await;
    let endpoints = server.endpoints();
    let login = Login::start(&store, None).await.expect("開始登入應成功");
    let port = login.port();
    let state = state_of(login.url());
    let pasted = format!(
        "http://127.0.0.1:{port}/auth/callback?state={state}&code={CODE}&client_id=issued-client-1"
    );

    let result = finish_with_pasted_url(&store, &endpoints, login, pasted).await;
    assert!(
        matches!(result, Err(LoginError::SignIn(SignInError::IdToken(_)))),
        "{result:?}"
    );

    let requests = server.requests();
    assert!(!requests.is_empty(), "token 端點應收到換取請求");
    assert_eq!(requests[0].line, "POST /token");
    let form: HashMap<String, String> = requests[0].form.iter().cloned().collect();
    assert_eq!(form.get("code"), Some(&CODE.to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_pasted_url_is_refused() {
    let server = server().await;
    let endpoints = server.endpoints();

    // 錯的 state：結構正確，state 不符 → Callback(State)
    {
        let (_dir, store) = signed_in(account_with_tokens());
        let before = file(&_dir);
        let login = Login::start(&store, None).await.expect("開始登入應成功");
        let port = login.port();
        let state = state_of(login.url());
        let pasted = format!(
            "http://127.0.0.1:{port}/auth/callback?state={state}-tampered&code={CODE}&client_id=issued-client-1"
        );
        let result = login.finish(&store.clone(), &endpoints, async move { pasted }).await;
        assert!(
            matches!(result, Err(LoginError::Callback(CallbackError::State))),
            "{result:?}"
        );
        assert_eq!(file(&_dir), before, "帳號檔不得變動");
        assert_eq!(server.requests().len(), 0, "token 端點不得收到請求");
    }

    // port 不同、localhost、path 錯誤、不是網址 → InvalidUrl
    let sample_port = {
        let (_dir, store) = signed_in(account_with_tokens());
        Login::start(&store, None).await.expect("開始登入應成功").port()
    };
    for bad in [
        format!("http://localhost:{sample_port}/auth/callback?state=x&code=c"),
        format!("http://127.0.0.1:1/auth/callback?state=x&code=c"),
        format!("http://127.0.0.1:{sample_port}/auth/x?state=x&code=c"),
        "not-a-url".to_string(),
    ] {
        let (_dir, store) = signed_in(account_with_tokens());
        let before = file(&_dir);
        let login = Login::start(&store, None).await.expect("開始登入應成功");
        let result = login
            .finish(&store.clone(), &endpoints, async move { bad.clone() })
            .await;
        assert!(matches!(result, Err(LoginError::InvalidUrl)), "{result:?}");
        assert_eq!(file(&_dir), before, "帳號檔不得變動");
        assert_eq!(server.requests().len(), 0, "token 端點不得收到請求");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_returning_account_keeps_its_client_id() {
    let (_dir, store) = signed_in(account_with_tokens());

    // 第一次登入建立主機識別
    let _first = Login::start(&store, None).await.expect("開始登入應成功");
    let host_id = store.host_id().expect("主機識別應存在");

    let returning = Account {
        client_id: CLIENT.to_string(),
        subject: SUBJECT.to_string(),
        email: Some("user@example.com".to_string()),
        tokens: None,
    };
    let login = Login::start(&store, Some(&returning)).await.expect("開始再次登入應成功");
    let pairs: Vec<(String, String)> = login
        .url()
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let get = |key: &str| pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    assert_eq!(get("client_id"), Some(CLIENT));
    assert_eq!(get("login_hint"), Some("user@example.com"));
    assert!(get("agent_name_hint").is_none(), "再次登入不得送 agent_name_hint");
    assert!(get("id_token_hint").is_none(), "不得送 id_token_hint");
    assert_eq!(get("ext_agent_host_id"), Some(host_id.as_str()), "主機識別與第一次相同");
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_do_not_contain_secrets() {
    let (_dir, store) = signed_in(account_with_tokens());
    let login = Login::start(&store, None).await.expect("開始登入應成功");
    let state = state_of(login.url());
    drop(login);

    let errors: Vec<LoginError> = vec![
        LoginError::InvalidUrl,
        LoginError::Callback(CallbackError::State),
        LoginError::Callback(CallbackError::Denied),
        LoginError::Callback(CallbackError::Provider("access_denied".into())),
        LoginError::SignIn(SignInError::NotSignedIn),
        LoginError::Store("儲存失敗".into()),
        LoginError::Listen("埠被佔用".into()),
    ];
    for err in errors {
        let shown = format!("{err} {err:?}");
        assert!(!shown.contains(&state), "state 不得出現在錯誤：{shown}");
        assert!(!shown.contains(CODE), "授權碼不得出現在錯誤：{shown}");
    }
}
