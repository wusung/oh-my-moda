//! `modern` 模組單元測試（D-307 第 2 批）。
//! `with_meta`：三個欄位在 `params._meta`，值正確；原有的 `progressToken` 保留；
//! 同名的被覆蓋；`params` 其他欄位不變。
//! `init_result`：照 `server_discover.md` 的回應範例轉換；缺欄位時沒有該鍵。

use super::init_result;
use super::with_meta;
use serde_json::{json, Value};

#[test]
fn with_meta_adds_three_fields() {
    let params = json!({"method": "tools/call", "params": {"name": "echo"}});
    let out = with_meta(params);
    let meta = out["_meta"].as_object().unwrap();
    assert_eq!(meta["io.modelcontextprotocol/protocolVersion"], json!("2026-07-28"));
    assert_eq!(meta["io.modelcontextprotocol/clientCapabilities"], json!({}));
    assert_eq!(
        meta["io.modelcontextprotocol/clientInfo"],
        json!({"name": "ommd", "version": env!("CARGO_PKG_VERSION")})
    );
    assert_eq!(out["method"], json!("tools/call"));
    assert_eq!(out["params"]["name"], json!("echo"));
}

#[test]
fn with_meta_preserves_existing_fields_and_overwrites_same_name() {
    let mut params = json!({
        "_meta": {"io.modelcontextprotocol/protocolVersion": "2025-06-18", "progressToken": 1},
        "progressToken": 9,
    });
    let out = with_meta(params);
    let meta = out["_meta"].as_object().unwrap();
    assert_eq!(meta["io.modelcontextprotocol/protocolVersion"], json!("2026-07-28"));
    assert_eq!(meta["progressToken"], json!(1));
    assert_eq!(out["progressToken"], json!(9));
}

#[test]
fn with_meta_wraps_non_object_params() {
    let out = with_meta(json!(5));
    assert!(out.is_object());
    let meta = out["_meta"].as_object().unwrap();
    assert_eq!(meta["io.modelcontextprotocol/protocolVersion"], json!("2026-07-28"));
}

#[test]
fn init_result_from_discover_result() {
    let discover = json!({
        "supportedVersions": ["2026-07-28"],
        "capabilities": {"tools": {}},
        "instructions": "INSTRUCTIONS-D307",
        "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "discover-fake-new", "version": "1"}},
    });
    let init = init_result(&discover);
    assert_eq!(init["protocolVersion"], json!("2026-07-28"));
    assert_eq!(init["capabilities"], json!({"tools": {}}));
    assert_eq!(init["instructions"], json!("INSTRUCTIONS-D307"));
    assert_eq!(init["serverInfo"], json!({"name": "discover-fake-new", "version": "1"}));
}

#[test]
fn init_result_omits_missing_fields() {
    let discover = json!({"supportedVersions": ["2026-07-28"]});
    let init = init_result(&discover);
    assert_eq!(init["protocolVersion"], json!("2026-07-28"));
    assert_eq!(init["capabilities"], json!({}));
    assert!(init.get("instructions").is_none());
    assert!(init.get("serverInfo").is_none());
}

#[test]
fn init_result_omits_null_fields() {
    let discover = json!({
        "supportedVersions": ["2026-07-28"],
        "capabilities": {"tools": {}},
        "instructions": null,
        "_meta": {"io.modelcontextprotocol/serverInfo": null},
    });
    let init = init_result(&discover);
    assert_eq!(init["protocolVersion"], json!("2026-07-28"));
    assert_eq!(init["capabilities"], json!({"tools": {}}));
    assert!(init.get("instructions").is_none());
    assert!(init.get("serverInfo").is_none());
}
