//! D-330（REQ-323 第 1a 批）：供應商定義無效時只停用該筆，moda 金鑰照常使用。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::json;
use support::Sandbox;

#[test]
fn d330_invalid_provider_does_not_affect_the_moda_key() {
    let sb = Sandbox::ommd_endpoint();
    sb.write("home/.ommd/settings.json", &json!({"providers": {
        "acme": {"apiKey": "FAKE-D330-ACME"},
        "moda": {"apiKey": "FAKE-D330-MODA"},
    }}));
    let out = sb.print("hi");
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    sb.assert_only_key("FAKE-D330-MODA", &out);
    sb.assert_not_printed("FAKE-D330-MODA", &out);
    sb.assert_absent("FAKE-D330-ACME", &out);
    let warnings: Vec<&str> = out.stderr.lines().filter(|l| l.contains("providers.acme")).collect();
    assert_eq!(warnings.len(), 1, "{}", out.stderr);
    assert!(
        warnings[0].contains("settings.json") && warnings[0].contains("baseURL"),
        "{}",
        warnings[0]
    );
}
