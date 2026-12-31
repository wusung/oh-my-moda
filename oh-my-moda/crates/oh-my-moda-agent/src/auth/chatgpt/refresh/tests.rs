use super::*;
use crate::auth::chatgpt::test_server::{account, file, signed_in, TestServer, ACCESS, CLIENT, NOW, REFRESH, SUBJECT};
use serde_json::{json, Value};
use std::time::Instant;

fn answer() -> Value {
    json!({"access_token": "NEW-ACCESS", "refresh_token": "NEW-REFRESH", "id_token": "UNVERIFIED", "scope": "a b", "expires_in": 3600})
}

async fn server(replies: &[(u16, Value)]) -> TestServer {
    TestServer::start(&[("/token", replies)]).await
}

fn access(account: &Account) -> &str {
    &account.tokens.as_ref().unwrap().access_token
}

#[tokio::test(flavor = "multi_thread")]
async fn only_refreshes_when_due() {
    let rows = [(301, None, 0), (300, None, 1), (-10, None, 1), (300, Some(NOW + 1), 0), (300, Some(NOW), 1)];
    for (left, earliest, requests) in rows {
        let mut saved = account(NOW + left);
        saved.tokens.as_mut().unwrap().earliest_refresh_at = earliest;
        let (_dir, store) = signed_in(saved);
        let server = server(&[(200, answer())]).await;
        let got = usable(&store, &server.endpoints(), NOW).await.unwrap();
        assert_eq!(server.requests().len(), requests, "剩 {left} 秒、最早 {earliest:?}");
        assert_eq!(access(&got), if requests == 0 { ACCESS } else { "NEW-ACCESS" });
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refresh_replaces_the_saved_tokens() {
    let (_dir, store) = signed_in(account(NOW));
    let server = server(&[(200, answer())]).await;
    let got = usable(&store, &server.endpoints(), NOW).await.unwrap();
    let expected = Tokens {
        access_token: "NEW-ACCESS".to_string(),
        refresh_token: "NEW-REFRESH".to_string(),
        id_token: "OLD-ID-77aa".to_string(),
        scopes: vec!["a".to_string(), "b".to_string()],
        expires_at: NOW + 3600,
        earliest_refresh_at: None,
    };
    assert!(got.tokens == Some(expected), "{got:?}");
    assert!(store.load().unwrap().active() == Some(&got));
    let mut form = [
        ("grant_type", "refresh_token"),
        ("client_id", CLIENT),
        ("refresh_token", REFRESH),
        ("resource", "https://api.openai.com/v1"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()));
    form.sort();
    assert_eq!(server.requests()[0].form, form);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_fields_keep_the_old_values() {
    let (_dir, store) = signed_in(account(NOW));
    let server = server(&[(200, json!({"access_token": "NEW-ACCESS"}))]).await;
    let tokens = usable(&store, &server.endpoints(), NOW).await.unwrap().tokens.unwrap();
    assert_eq!((tokens.refresh_token.as_str(), tokens.scopes), (REFRESH, vec!["old.scope".to_string()]));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unusable_refresh_token_is_cleared() {
    for code in UNUSABLE {
        // 舊的 access token 還沒到期也一樣。
        let (dir, store) = signed_in(account(NOW + 100));
        let server = server(&[(400, json!({"error": {"code": code, "message": REFRESH}}))]).await;
        let error = usable(&store, &server.endpoints(), NOW).await.unwrap_err();
        assert!(matches!(error, RefreshError::SignInAgain), "{code}：{error:?}");
        assert!(!file(&dir).contains(REFRESH), "{code}");
        let saved = store.load().unwrap();
        let kept = saved.active().unwrap();
        assert!(kept.client_id == CLIENT && kept.subject == SUBJECT && kept.tokens.is_none(), "{code}");
        assert!(matches!(usable(&store, &server.endpoints(), NOW).await, Err(RefreshError::NotSignedIn)));
        assert_eq!(server.requests().len(), 1, "{code}");
    }
}

/// 其他失敗都保留憑證：舊 token 還能用就用它，否則回報暫時失敗。
#[tokio::test(flavor = "multi_thread")]
async fn other_failures_keep_the_saved_tokens() {
    let rows = [
        (503, json!({"error": "invalid_grant"})),
        (401, json!({"error": "invalid_client"})),
        (400, json!({"error": "something_new"})),
        (400, json!({"detail": REFRESH})),
        (200, json!({"refresh_token": "NEW-REFRESH"})),
    ];
    for (status, body) in rows {
        for (left, works) in [(1, true), (0, false)] {
            let (dir, store) = signed_in(account(NOW + left));
            let before = file(&dir);
            let server = server(&[(status, body.clone())]).await;
            let got = usable(&store, &server.endpoints(), NOW).await;
            assert_eq!(server.requests().len(), 1);
            check(got, works, &format!("{status} {body} 剩 {left} 秒"));
            assert_eq!(file(&dir), before, "{status} {body}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_failure_keeps_the_saved_tokens() {
    for (left, works) in [(1, true), (0, false)] {
        let (dir, store) = signed_in(account(NOW + left));
        let before = file(&dir);
        check(usable(&store, &Endpoints::at("http://127.0.0.1:1"), NOW).await, works, "連線失敗");
        assert_eq!(file(&dir), before);
    }
}

fn check(got: Result<Account, RefreshError>, works: bool, case: &str) {
    match got {
        Ok(account) => assert!(works && access(&account) == ACCESS, "{case}"),
        Err(error) => {
            let shown = format!("{error:?} {error}");
            assert!(!works && matches!(error, RefreshError::Temporary(_)), "{case}：{shown}");
            assert!(!shown.contains(REFRESH) && !shown.contains(ACCESS), "{case}：{shown}");
        }
    }
}

/// refresh token 只能用一次：兩個程序同時更新時只送一個請求。
#[tokio::test(flavor = "multi_thread")]
async fn simultaneous_refreshes_send_one_request() {
    let (dir, first) = signed_in(account(NOW));
    let second = Store::at(dir.path());
    let server = TestServer::delayed(&[("/token", &[(200, answer())])], Duration::from_millis(200)).await;
    let endpoints = server.endpoints();
    let (a, b) = tokio::join!(usable(&first, &endpoints, NOW), usable(&second, &endpoints, NOW));
    assert_eq!((access(&a.unwrap()), access(&b.unwrap())), ("NEW-ACCESS", "NEW-ACCESS"));
    assert_eq!(server.requests().len(), 1);
}

/// 使用者中斷時伺服器可能已換發新 token，仍要存檔。
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_refresh_still_saves_the_new_tokens() {
    let (dir, store) = signed_in(account(NOW));
    let server = TestServer::delayed(&[("/token", &[(200, answer())])], Duration::from_millis(300)).await;
    let endpoints = server.endpoints();
    tokio::select! {
        _ = usable(&store, &endpoints, NOW) => panic!("伺服器還沒回覆"),
        () = server.received(1) => {}
    }
    assert!(file(&dir).contains(REFRESH));
    let start = Instant::now();
    while !file(&dir).contains("NEW-REFRESH") {
        assert!(start.elapsed() < Duration::from_secs(20), "新的 token 沒有存檔");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// 等待回覆期間登出：不可把 token 寫回去。重新登入：使用新登入的 token。
#[tokio::test(flavor = "multi_thread")]
async fn changes_made_while_waiting_are_not_overwritten() {
    let refused = (400, json!({"error": "invalid_grant"}));
    for reply in [(200, answer()), refused] {
        for signed_in_again in [false, true] {
            let (_dir, store) = signed_in(account(NOW));
            let server = TestServer::delayed(&[("/token", &[reply.clone()])], Duration::from_millis(300)).await;
            let endpoints = server.endpoints();
            let change = async {
                server.received(1).await;
                let mut new = account(NOW + 3600);
                new.tokens.as_mut().unwrap().refresh_token = "SIGNED-IN-AGAIN".to_string();
                if !signed_in_again {
                    new.tokens = None;
                }
                store.update(|saved| Ok(saved.sign_in(new))).unwrap();
            };
            let (got, ()) = tokio::join!(usable(&store, &endpoints, NOW), change);
            let saved = store.load().unwrap();
            let kept = saved.active().unwrap().tokens.as_ref().map(|t| t.refresh_token.as_str());
            assert_eq!(kept, signed_in_again.then_some("SIGNED-IN-AGAIN"), "{}", reply.0);
            assert_eq!(got.is_ok(), signed_in_again, "{}", reply.0);
        }
    }
}
