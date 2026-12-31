//! `era::decide` 純函式單元測試（D-307 第 1 批）。
//! `Reply` = `Result<Value, Value>`（JSON-RPC 結果或錯誤）。

use super::decide;
use super::Decision;
use serde_json::{json, Value};

type Reply = Result<Value, Value>;

fn reply_ok(versions: &[&str]) -> Reply {
    Ok(json!({"supportedVersions": versions}))
}

fn reply_err(code: i64, data: Option<Value>) -> Reply {
    Err(json!({"code": code, "message": "x", "data": data}))
}

#[test]
fn decide_discover_result_new_version_is_modern() {
    assert!(matches!(decide(&reply_ok(&["2026-07-28"])), Decision::Modern));
    assert!(matches!(
        decide(&reply_ok(&["2025-06-18", "2026-07-28"])),
        Decision::Modern
    ));
}

#[test]
fn decide_discover_result_only_old_is_legacy() {
    assert!(matches!(decide(&reply_ok(&["2025-06-18"])), Decision::Legacy));
    assert!(matches!(decide(&reply_ok(&["2025-11-25"])), Decision::Legacy));
    assert!(matches!(decide(&reply_ok(&[])), Decision::Legacy));
}

/// 沒有版本清單（`Ok({})`）→ 判為舊版（lead 審查三）。
#[test]
fn decide_discover_result_no_versions_is_legacy() {
    assert!(matches!(decide(&reply_ok(&[])), Decision::Legacy));
    assert!(matches!(decide(&Ok(json!({}))), Decision::Legacy));
}

#[test]
fn decide_discover_result_only_future_is_incompatible() {
    match decide(&reply_ok(&["2027-01-01"])) {
        Decision::Incompatible(v) => assert_eq!(v, vec!["2027-01-01".to_string()]),
        d => panic!("expected Incompatible, got {d:?}"),
    }
}

#[test]
fn decide_err_unsupported_reads_data_supported() {
    // `-32022` 讀 `data.supported`（官方 spec），不是 `supportedVersions`。
    assert!(matches!(
        decide(&reply_err(-32022, Some(json!({"supported": ["2025-06-18"]})))),
        Decision::Legacy
    ));
    assert!(matches!(
        decide(&reply_err(-32022, Some(json!({"supported": ["2027-01-01"]})))),
        Decision::Incompatible(_)
    ));
    // `data.supported` 空 → legacy（不視為不相容）。
    assert!(matches!(
        decide(&reply_err(-32022, Some(json!({"supported": []})))),
        Decision::Legacy
    ));
    // `-32022` 沒有 `data` → `supported` 缺少 → legacy。
    assert!(matches!(decide(&reply_err(-32022, None)), Decision::Legacy));
}

#[test]
fn decide_method_errors_are_legacy() {
    assert!(matches!(decide(&reply_err(-32601, None)), Decision::Legacy));
    assert!(matches!(decide(&reply_err(-32602, None)), Decision::Legacy));
    assert!(matches!(decide(&reply_err(-32000, None)), Decision::Legacy));
}

#[test]
fn decide_transport_error_is_legacy() {
    assert!(matches!(decide(&Err(json!(null))), Decision::Legacy));
}
