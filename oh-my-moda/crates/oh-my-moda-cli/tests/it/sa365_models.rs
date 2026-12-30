//! SA-365 第 2 個 commit：模型檢查與清單整合測試（FR-323-10、11、22、40、41）。
//!
//! 沿用 `d330_support` 的 `Env`、`Out`、`ACME_KEY`、`pong`（與 `d330_routing` 共用）。
//! 所有測試皆在隔離行程中以假金鑰與 127.0.0.1 假伺服器執行，不連線實際服務。

#![cfg(target_os = "linux")]

use crate::d330_support::{ACME_KEY, Env, pong};
use serde_json::{json, Map, Value};

fn models_json(status: u16, ids: &[&str]) -> (u16, serde_json::Value) {
    (
        status,
        serde_json::json!({"data": ids.iter().map(|id| serde_json::json!({"id": *id})).collect::<Vec<_>>()}),
    )
}

/// AC-19：`providers.acme.models` 與 `/models` 查詢的模型可用性檢查。
#[test]
fn ac19_model_availability_check() {
    // `models` 寫了 m1 → acme 沒有收到 GET /models，由 acme 回答 POST。
    let env = Env::new(
        pong,
        json!({"providers": {"acme": {"models": {"m1": {}}}}}),
    );
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);
    assert!(
        env.acme
            .heads()
            .iter()
            .all(|h| !h.starts_with("GET /models")),
        "acme 不應收到 GET /models：{:?}",
        env.acme.heads()
    );

    // m2 不在 models 內，查詢 /models 後可用。
    let env = Env::new(pong, json!({}));
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.acme.heads().iter().any(|h| h.starts_with("GET /models")),
        "{}",
        out.all
    );
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);

    // m3 → 結束碼 1、有提示、沒有 POST。
    let env = Env::new(pong, json!({}));
    env.assert_refused(&["--model", "acme/m3", "-p", "hi"], &[], "not available at provider");
    assert_eq!(env.acme.posts().len(), 0, "acme 不應收到 POST");

    // `/models` 回 404 → m2 報錯、m1 可用。
    let env = Env::start_with_models(pong, |_| models_json(404, &[]), json!({}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
}

/// `--list-models`。
#[test]
fn list_models_lists_moda_and_custom_providers() {
    let env = Env::new(
        pong,
        json!({"providers": {"acme": {"models": {"m1": {}}}}}),
    );
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    // moda 的 m1 印 m1、acme 的 m1 印完整的 acme/m1。
    assert!(
        out.all.lines().any(|l| l.trim() == "m1"),
        "moda 應列出 m1：{}",
        out.all
    );
    assert!(
        out.all.lines().any(|l| l.trim() == "acme/m1"),
        "acme 應列出完整的 acme/m1：{}",
        out.all
    );

    // acme 回 500 → moda 仍列出、stderr 有 acme、結束碼 0。
    let env = Env::start_with_models(pong, |_| models_json(500, &[]), json!({}));
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("acme"), "{}", out.all);

    // 移除 moda 金鑰 → moda 收到 0 個請求（acme 仍列出，結束碼 0）。
    let env = Env::new(pong, json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "moda 不應收到任何請求：{}", out.all);

    // 兩邊都失敗 → 結束碼 1。
    let env = Env::start_with_models(pong, |_| models_json(500, &[]), json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
}

/// AC-42：額外標頭的假值不得外洩。
#[test]
fn ac42_headers_do_not_leak() {
    let secret = "FAKE-D330-SECRET-VALUE";
    let env = Env::new(
        pong,
        json!({"providers": {"acme": {"apiKey": ACME_KEY, "headers": {"x-fake": secret}}}}),
    );
    // --list-models：acme 的 GET /models 帶 x-fake 與假值。
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.acme
            .heads()
            .iter()
            .any(|h| h.contains("x-fake") && h.contains(secret)),
        "acme GET /models 應帶 x-fake 標頭：{:?}",
        env.acme.heads()
    );
    // 對話 POST 也帶 x-fake。
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(env.acme.posts().len() >= 1, "acme 應收到 POST：{}", out.all);

    // 同一設定改選 moda → moda 的任何請求都沒有 x-fake。
    let out = env.run(&["--model", "m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.moda
            .heads()
            .iter()
            .all(|h| !h.contains("x-fake") && !h.contains(secret)),
        "moda 請求不應含 x-fake：{:?}",
        env.moda.heads()
    );

    // stdout、stderr、doctor 搜尋假值 → 0 筆。
    let doctor = env.run(&["doctor"], &[], "");
    assert_eq!(doctor.code, Some(0), "{}", doctor.all);
    assert!(!doctor.all.contains(secret), "doctor 不應洩漏標頭值：{}", doctor.all);
    assert!(!out.all.contains(secret), "輸出不應洩漏標頭值：{}", out.all);
}

/// AC-43：禁用標頭與含換行的值在啟動時警告，選用時結束碼 1。
#[test]
fn ac43_forbidden_headers_rejected() {
    let cases: &[(&str, &str)] = &[
        ("authorization", "Bearer x"),
        ("HOST", "example.com"),
        ("Content-Type", "application/json"),
        ("user-agent", "evil"),
        ("x-ok", "a\nb"),
    ];
    for (name, value) in cases {
        let mut headers = Map::new();
        headers.insert(name.to_string(), Value::String(value.to_string()));
        let env = Env::new(
            pong,
            json!({"providers": {"acme": {"apiKey": ACME_KEY, "headers": headers}}}),
        );
        let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
        assert_eq!(out.code, Some(1), "{name}={value}: {}", out.all);
        assert!(
            out.all.contains(name) || out.all.contains(&name.to_ascii_lowercase()),
            "警告應含標頭名稱 {name}: {}",
            out.all
        );
        assert!(!out.all.contains(value), "警告不應含標頭值 {value}: {}", out.all);
    }
}

/// AC-44：User-Agent 完全等於 `ommd/<版本>`。
#[test]
fn ac44_user_agent_is_ommd_version() {
    let env = Env::new(pong, json!({"providers": {"acme": {"apiKey": ACME_KEY}}}));
    let expected = format!("user-agent: omod/{}", env!("CARGO_PKG_VERSION"));
    // 對話。
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.acme.heads().iter().any(|h| h == &expected),
        "acme 對話 User-Agent 應等於 {expected}: {:?}",
        env.acme.heads()
    );
    // --list-models。
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.acme.heads().iter().any(|h| h == &expected),
        "acme --list-models User-Agent 應等於 {expected}: {:?}",
        env.acme.heads()
    );
}
