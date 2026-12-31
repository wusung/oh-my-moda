//! SA-177（REQ-177 AC-177-01、03、07～09）：`modelOverrides`。隔離 HOME、假金鑰、本機 stub。
//! stub 的模型清單是 `moda`、`other`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "it/d242_key_endpoint/support.rs"]
mod support;

use serde_json::{Value, json};
use support::{FAIL_MAIN, O, Sandbox};

const USER: &str = "home/.ommd/settings.json";

fn sandbox(settings: Value) -> Sandbox {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    sb.write(USER, &settings);
    sb
}

/// 每個 POST 請求的 `model`，連續相同的只算一次。
fn sent(sb: &Sandbox) -> Vec<String> {
    let requests = sb.stub.requests();
    let posts = requests.iter().filter(|r| r.starts_with("POST "));
    let bodies = posts.filter_map(|r| serde_json::from_str::<Value>(r.lines().last()?).ok());
    let mut models: Vec<String> = bodies.filter_map(|b| Some(b["model"].as_str()?.to_string())).collect();
    models.dedup();
    models
}

#[test]
fn requests_use_the_mapped_id() {
    let overrides = json!({"modelOverrides": {"claude-opus-5": "other"}});
    let sb = sandbox(overrides.clone());
    let o = sb.run(&["--model", "claude-opus-5", "-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_eq!(sent(&sb), ["other"], "{}", o.stderr);

    // OpenAI 相容端點，模型來自環境變數。
    let sb = sandbox(overrides).with("OMMD_MODEL", "claude-opus-5");
    let o = sb.run(&["agent-prompt", "general-purpose", "hi"]);
    assert_eq!(sent(&sb), ["other"], "{}", o.stderr);
}

/// AC-177-03：訊息含兩個名稱與可用清單，不送出對話請求。
#[test]
fn unknown_mapped_id_is_rejected_for_the_model_flag() {
    let sb = sandbox(json!({"modelOverrides": {"claude-opus-5": "missing-id"}}));
    let o = sb.run(&["--model", "claude-opus-5", "-p", "hi"]);
    assert_eq!(o.code, Some(1), "{}", o.stderr);
    assert!(sent(&sb).is_empty());
    assert!(o.stderr.contains("note: 'claude-opus-5' is overridden to 'missing-id' by modelOverrides"), "{}", o.stderr);
    assert!(o.stderr.contains("  moda"), "{}", o.stderr);
}

/// FR-177-11：managed 有設定時整組以 managed 為準，不與使用者層合併。
#[test]
fn managed_overrides_replace_the_user_ones() {
    let user = json!({"modelOverrides": {"claude-opus-5": "moda", "claude-haiku-5": "moda"}});
    let run = |model: &str| {
        let sb = sandbox(user.clone()).with("OMMD_MODEL", model);
        sb.write("managed.json", &json!({"modelOverrides": {"claude-opus-5": "other"}}));
        sb.run(&["-p", "hi"]);
        sent(&sb)
    };
    assert_eq!(run("claude-opus-5"), ["other"]);
    assert_eq!(run("claude-haiku-5"), ["claude-haiku-5"]);
}

/// AC-177-07、08。
#[test]
fn invalid_settings_only_warn() {
    let sb = sandbox(json!({"modelOverrides": {"x": 123, "claude-opus-5": "other"}})).with("OMMD_MODEL", "claude-opus-5");
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, sent(&sb)), (Some(0), vec!["other".to_string()]), "{}", o.stderr);
    assert!(o.stderr.contains("modelOverrides[x]"), "{}", o.stderr);

    let sb = sandbox(json!({"modelOverrides": "text"}));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, sent(&sb)), (Some(0), vec!["moda".to_string()]), "{}", o.stderr);
    assert!(o.stderr.contains("modelOverrides：必須是 JSON 物件"), "{}", o.stderr);
}

/// AC-177-09：fallback 鏈的每個模型各自對應。
#[test]
fn fallback_models_are_mapped_too() {
    let settings = json!({"fallbackModel": ["b"], "modelOverrides": {"a": "moda", "b": "other"}});
    let sb = sandbox(settings).with("OMMD_MODEL", "a");
    let o = sb.run(&["-p", FAIL_MAIN]);
    assert_eq!(sent(&sb), ["moda", "other"], "{}", o.stderr);
}
