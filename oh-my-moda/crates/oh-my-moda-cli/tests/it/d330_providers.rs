//! D-330（REQ-323 第 1a 批）：供應商定義無效時只停用該筆，moda 金鑰照常使用。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::{json, Value};
use crate::d217_support::stub::Stub;
use crate::d330_support;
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

/// AC-323-30：文件的範例可用。只把 `baseURL` 換成本機假伺服器，請求照範例的金鑰與輸出上限送出，
/// 沒有任何設定警告。對照：把 `baseURL` 拿掉，同一個供應商就會停用並警告。
#[test]
fn documented_example_works() {
    let mut ids: Vec<String> = documented_example()["providers"].as_object().unwrap().keys().cloned().collect();
    ids.sort();
    assert_eq!(ids, ["ollama", "openai", "openrouter"]);
    for id in ids {
        for broken in [false, true] {
            let acme = d330_support::Stub::chat(d330_support::pong);
            acme.set_models(200, json!({"data": [{"id": "qwen/qwen3-coder"}]}));
            let mut settings = documented_example();
            let provider = settings["providers"][&id].as_object_mut().unwrap();
            if broken {
                provider.remove("baseURL");
            } else {
                provider["baseURL"] = json!(format!("http://127.0.0.1:{}/v1", acme.port));
            }
            let variable = provider.get("env").map(|names| names[0].as_str().unwrap().to_string());
            let sb = crate::d217_support::Sandbox::new();
            sb.settings(settings);
            let (stub, port) = Stub::start(vec![]);
            let model = format!("{id}/qwen/qwen3-coder");
            let mut cmd = sb.command(port, &["--model", &model, "-p", "hi"]);
            cmd.stdin(std::process::Stdio::null()).envs(variable.iter().map(|name| (name, "FAKE-D330-DOC")));
            let out = cmd.output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(i32::from(broken)), "{stderr}");
            assert_eq!(stderr.contains(&format!("providers.{id}")), broken, "{stderr}");
            assert_eq!(stub.received(), 0, "改送到 moda");
            assert_eq!(acme.models(), vec!["qwen/qwen3-coder"; usize::from(!broken)], "{stderr}");
            if !broken {
                let head = acme.heads().concat();
                assert_eq!(head.contains("Bearer FAKE-D330-DOC"), variable.is_some(), "{id}");
                let limit = if id == "openrouter" { json!(65536) } else { Value::Null };
                assert_eq!(acme.posts()[0]["max_tokens"], limit, "{id}");
            }
        }
    }
}
