use super::*;
use crate::auth::chatgpt::test_server::{account, file, signed_in, TestServer, CLIENT, NOW, REFRESH, SUBJECT};
use serde_json::json;
use std::time::{Duration, Instant};

#[tokio::test(flavor = "multi_thread")]
async fn tokens_are_cleared_whatever_the_server_says() {
    let rows: [(&[u16], usize, SignOut); 5] = [
        (&[200], 1, SignOut::Revoked),
        (&[500], 3, SignOut::Unconfirmed),
        (&[500, 200], 2, SignOut::Revoked),
        (&[400], 1, SignOut::Unconfirmed),
        (&[302], 1, SignOut::Unconfirmed),
    ];
    for (statuses, requests, expected) in rows {
        let (dir, store) = signed_in(account(NOW));
        let host = store.host_id().unwrap();
        let replies: Vec<_> = statuses.iter().map(|status| (*status, json!({}))).collect();
        let server = TestServer::start(&[("/revoke", &replies)]).await;
        let got = sign_out(&store, &server.endpoints(), CLIENT, SUBJECT).await.unwrap();
        assert_eq!((got, server.requests().len()), (expected, requests), "{statuses:?}");
        let form = [("client_id", CLIENT), ("token", REFRESH), ("token_type_hint", "refresh_token")];
        for request in server.requests() {
            assert_eq!(request.form, form.map(|(k, v)| (k.to_string(), v.to_string())));
        }
        assert!(!file(&dir).contains(REFRESH), "{statuses:?}");
        let saved = store.load().unwrap();
        assert!(saved.accounts()[0].client_id == CLIENT && saved.accounts()[0].tokens.is_none());
        assert_eq!(store.host_id().unwrap(), host);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreachable_server_still_signs_out() {
    let (dir, store) = signed_in(account(NOW));
    let got = sign_out(&store, &Endpoints::at("http://127.0.0.1:1"), CLIENT, SUBJECT).await.unwrap();
    assert_eq!(got, SignOut::Unconfirmed);
    assert!(!file(&dir).contains(REFRESH));
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_sent_without_tokens() {
    let server = TestServer::start(&[("/revoke", &[(200, json!({}))])]).await;
    let (dir, store) = signed_in(account(NOW));
    let before = file(&dir);
    let got = sign_out(&store, &server.endpoints(), CLIENT, "user-other").await.unwrap();
    assert_eq!((got, file(&dir)), (SignOut::AlreadySignedOut, before));
    // 從沒登入過，目錄也不存在。
    let empty = Store::at(&dir.path().join("none"));
    assert_eq!(sign_out(&empty, &server.endpoints(), CLIENT, SUBJECT).await.unwrap(), SignOut::AlreadySignedOut);
    assert!(server.requests().is_empty() && !dir.path().join("none").exists());
    // 對照：有 token 的帳號會送出請求，再登出一次就不會。
    for expected in [SignOut::Revoked, SignOut::AlreadySignedOut] {
        assert_eq!(sign_out(&store, &server.endpoints(), CLIENT, SUBJECT).await.unwrap(), expected);
        assert_eq!(server.requests().len(), 1);
    }
}

/// 帳號檔壞掉時不可回報「沒有登入」。
#[tokio::test(flavor = "multi_thread")]
async fn a_damaged_file_is_an_error() {
    let (dir, store) = signed_in(account(NOW));
    std::fs::write(dir.path().join("chatgpt/accounts.json"), format!("{{{REFRESH}")).unwrap();
    let error = sign_out(&store, &Endpoints::at("http://127.0.0.1:1"), CLIENT, SUBJECT).await.unwrap_err();
    assert!(!format!("{error:?} {error:#}").contains(REFRESH), "{error:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_sign_out_still_clears_the_tokens() {
    let (dir, store) = signed_in(account(NOW));
    let server = TestServer::delayed(&[("/revoke", &[(200, json!({}))])], Duration::from_millis(300)).await;
    let endpoints = server.endpoints();
    tokio::select! {
        _ = sign_out(&store, &endpoints, CLIENT, SUBJECT) => panic!("伺服器還沒回覆"),
        () = server.received(1) => {}
    }
    let start = Instant::now();
    while file(&dir).contains(REFRESH) {
        assert!(start.elapsed() < Duration::from_secs(20), "token 沒有清除");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// 一個撤銷失敗、一個成功：兩個都從本機清除，各自回報。
#[tokio::test(flavor = "multi_thread")]
async fn every_account_is_signed_out() {
    let (dir, store) = signed_in(account(NOW));
    let mut second = account(NOW);
    second.subject = "user-second".to_string();
    let mut signed_out = account(NOW);
    (signed_out.subject, signed_out.tokens) = ("user-third".to_string(), None);
    store.update(|saved| Ok(saved.remember(second))).unwrap();
    store.update(|saved| Ok(saved.remember(signed_out))).unwrap();
    let server = TestServer::start(&[("/revoke", &[(400, json!({})), (200, json!({}))])]).await;
    let got = sign_out_all(&store, &server.endpoints()).await.unwrap();
    assert_eq!(got, [SignOut::Unconfirmed, SignOut::Revoked]);
    assert_eq!(server.requests().len(), 2);
    assert!(!file(&dir).contains(REFRESH));
    assert_eq!(store.load().unwrap().accounts().len(), 3);
    // 登出不可刪除或改名目錄：沙箱隱藏的是啟動時存在的那一個。
    assert!(dir.path().join("chatgpt").is_dir());

    std::fs::write(dir.path().join("chatgpt/accounts.json"), "{").unwrap();
    assert!(sign_out_all(&store, &server.endpoints()).await.is_err());
}
