//! D-345：`--bare` 下以 `--agents`＋`--agent` 選的代理，系統提示與工具限制都套用。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;

const BODY: &str = "D345-AGENT-BODY";

/// `--bare --agents <reviewer> -p go` 加 `extra`；回傳結束碼與收到的請求。
fn run(extra: &[&str]) -> (Option<i32>, Vec<Value>) {
    let sb = Sandbox::new();
    let agents = json!({"name": "reviewer", "description": "d", "prompt": BODY, "tools": ["read"]}).to_string();
    let (stub, port) = Stub::start(vec![]);
    let args = [&["--bare", "--agents", &agents], extra, &["-p", "go"]].concat();
    let code = sb.command(port, &args).stdin(Stdio::null()).output().unwrap().status.code();
    let requests = (1..=stub.received()).map(|n| stub.request(n)).collect();
    (code, requests)
}

fn system(request: &Value) -> String {
    request["system"].to_string()
}

#[test]
fn d345_bare_applies_the_selected_agent() {
    let (code, requests) = run(&["--agent", "reviewer"]);
    assert_eq!(code, Some(0));
    assert!(system(&requests[0]).contains(BODY), "{}", system(&requests[0]));
    let tools: Vec<&str> = requests[0]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(tools, ["read"]);
}

/// 對照：沒有 `--agent` 時不含代理內文；名稱不存在時不送請求。
#[test]
fn d345_bare_without_a_known_agent() {
    let (code, requests) = run(&[]);
    assert_eq!(code, Some(0));
    assert!(!system(&requests[0]).contains(BODY), "{}", system(&requests[0]));
    let (code, requests) = run(&["--agent", "nosuch"]);
    assert_eq!((code, requests.len()), (Some(1), 0));
}
