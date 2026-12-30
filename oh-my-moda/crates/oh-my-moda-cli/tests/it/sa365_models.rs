//! SA-365 第 2 個 commit：模型檢查與清單整合測試（FR-323-10、11、22、40、41）。
//!
//! 沿用 `d330_support` 的 `Env`、`Out`、`pong`（與 `d330_routing` 共用）。
//! 所有測試皆在隔離行程中以假金鑰與 127.0.0.1 假伺服器執行，不連線實際服務。

#![cfg(target_os = "linux")]

use crate::d330_support::{Env, pong, Stub};
use serde_json::json;

/// `heads()` 中以 `GET ` 開頭的請求數量。
fn gets(stub: &Stub) -> usize {
    stub.heads().iter().filter(|h| h.starts_with("GET ")).count()
}

/// `out.all.lines()` 中去空白後與 `exact` 完全相等的行數。
fn line_count(all: &str, exact: &str) -> usize {
    all.lines().filter(|l| l.trim() == exact).count()
}

/// AC-19：`providers.acme.models` 與 `/models` 查詢的模型可用性檢查。
#[test]
fn ac19_model_availability_check() {
    // 第 1 列：models 有 m1，acme/m1 可用，不查詢 /models。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(gets(&env.acme), 0, "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 2 列：models 有 m1，acme/m2 不在 models，查詢 /models 後可用。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(gets(&env.acme), 1, "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 3 列：acme/m3 不在 models，查詢 /models 後仍不可用 → 結束碼 1、
    // 輸出含 acme/m3 與 providers.acme.models，posts 0。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m3", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("acme/m3"), "{}", out.all);
    assert!(out.all.contains("providers.acme.models"), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 0, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 4 列：/models 回 404，acme/m2 報錯，posts 0。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    env.acme.set_models(404, json!({}));
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 0, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 5 列：/models 回 404，acme/m1 在 models 內 → 可用（不查詢）。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    env.acme.set_models(404, json!({}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 6 列：acme baseURL 指向不存在的埠 9，acme/m2 結束碼 1、輸出含 not available at provider。
    let env = Env::with_acme(
        pong,
        json!({"models": {"m1": {}}, "baseURL": "http://127.0.0.1:9/v1"}),
    );
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("not available at provider"), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 7 列：acme/m1 在 models 內 → 可用，輸出不含 not available at provider（不檢查結束碼）。
    let env = Env::with_acme(
        pong,
        json!({"models": {"m1": {}}, "baseURL": "http://127.0.0.1:9/v1"}),
    );
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert!(!out.all.contains("not available at provider"), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
}

/// `--list-models` 列出 moda 與各自訂供應商。
#[test]
fn list_models_covers_moda_and_custom_providers() {
    // 第 1 列：預設。
    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(line_count(&out.all, "m1"), 1, "{}", out.all);
    assert_eq!(line_count(&out.all, "acme/m1"), 1, "{}", out.all);

    // 第 2 列：acme /models 回 500。
    let env = Env::with_acme(pong, json!({}));
    env.acme.set_models(500, json!({}));
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(line_count(&out.all, "m1") >= 1, "{}", out.all);
    assert!(out.all.contains("ommd: acme:"), "{}", out.all);
    assert_eq!(line_count(&out.all, "acme/m1"), 0, "{}", out.all);

    // 第 3 列：無 moda 金鑰。
    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
    assert!(out.all.contains("ommd: moda:"), "{}", out.all);
    assert!(line_count(&out.all, "acme/m1") >= 1, "{}", out.all);

    // 第 4 列：第 2、3 列同時成立 → 結束碼 1。
    let env = Env::with_acme(pong, json!({}));
    env.acme.set_models(500, json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
}
