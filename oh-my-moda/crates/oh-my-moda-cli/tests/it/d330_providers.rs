//! D-330（REQ-323 第 1a 批）：供應商定義無效時只停用該筆，moda 金鑰照常使用。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::{json, Value};
use crate::d217_support::stub::Stub;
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

/// `docs/usage.md` 的設定範例（FR-323-31）。
fn documented_example() -> Value {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/usage.md")).unwrap();
    let section = doc.split("\n## 自訂模型供應商：`providers`").nth(1).expect("找不到章節");
    let block = section.split("```json\n").nth(1).unwrap().split("```").next().unwrap();
    serde_json::from_str(block).unwrap()
}

/// 文件的範例原樣可用：每個供應商都認得，沒有任何設定警告。
/// 對照：把 `baseURL` 拿掉，同一個供應商就會停用並警告。
#[test]
fn documented_example_is_accepted() {
    let mut ids: Vec<String> = documented_example()["providers"].as_object().unwrap().keys().cloned().collect();
    ids.sort();
    assert_eq!(ids, ["ollama", "openai", "openrouter"]);
    for id in ids {
        for broken in [false, true] {
            let mut settings = documented_example();
            if broken {
                settings["providers"][&id].as_object_mut().unwrap().remove("baseURL");
            }
            let sb = crate::d217_support::Sandbox::new();
            sb.settings(settings);
            let (stub, port) = Stub::start(vec![]);
            let model = format!("{id}/vendor/model");
            let out = sb.command(port, &["--model", &model, "-p", "hi"]).stdin(std::process::Stdio::null()).output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            let unsupported = format!("provider '{id}' is not supported yet (model '{model}')");
            assert_eq!(out.status.code(), Some(1), "{stderr}");
            assert_eq!(stderr.contains(&unsupported), !broken, "{stderr}");
            assert_eq!(stderr.contains(&format!("providers.{id}")), broken, "{stderr}");
            assert_eq!(stub.received(), 0, "改送到 moda");
        }
    }
}
