//! D-409：`deniedModels` 只寫模型名稱時，自訂供應商的預設模型也要擋下。
//!
//! 隔離 HOME、127.0.0.1 假伺服器、假金鑰；managed 設定是沙盒內的檔案。

use crate::d217_support::Sandbox;
use crate::d330_support::{pong, Stub};
use serde_json::{json, Value};
use std::process::Stdio;

struct Out {
    ok: bool,
    /// 送到自訂供應商的模型名稱。
    sent: Vec<String>,
    /// 兩個假伺服器收到的請求總數。
    hits: usize,
    stderr: String,
}

/// 以 `OMMD_MODEL=model` 跑一次 `-p`。
fn run(managed: Value, model: &str, envs: &[(&str, &str)]) -> Out {
    let (moda, acme) = (Stub::start(pong), Stub::chat(pong));
    let sb = Sandbox::new();
    sb.settings(json!({"providers": {"acme": {"apiKey": "FAKE-D409-ACME", "baseURL": format!("http://127.0.0.1:{}/v1", acme.port)}}}));
    std::fs::write(sb.path("managed.json"), managed.to_string()).unwrap();
    let mut cmd = sb.command(moda.port, &["-p", "hi"]);
    cmd.env("OMMD_MODEL", model).envs(envs.iter().copied()).stdin(Stdio::null());
    let out = cmd.output().unwrap();
    Out {
        ok: out.status.success(),
        sent: acme.models(),
        hits: moda.hits() + acme.hits(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn assert_blocked(out: &Out) {
    assert!(!out.ok && out.hits == 0, "應啟動失敗且沒有請求：{:?} {}", out.sent, out.stderr);
}

fn assert_sent(out: &Out, model: &str) {
    assert!(out.ok && out.sent == [model], "應送出 {model}：{:?} {}", out.sent, out.stderr);
}

#[test]
fn d409_a_bare_name_blocks_the_custom_default() {
    assert_blocked(&run(json!({"deniedModels": ["m1"]}), "acme/m1", &[]));
    assert_sent(&run(json!({"deniedModels": ["m2"]}), "acme/m1", &[]), "m1");
}

#[test]
fn d409_an_alias_that_expands_to_a_custom_model_is_blocked() {
    let envs = [("OMMD_DEFAULT_OPUS_MODEL", "acme/m1")];
    assert_blocked(&run(json!({"deniedModels": ["m1"]}), "opus", &envs));
    assert_sent(&run(json!({"deniedModels": ["m2"]}), "opus", &envs), "m1");
}

#[test]
fn d409_enforced_reroute_skips_a_denied_name() {
    let policy = |denied: &[&str]| {
        json!({"availableModels": ["acme/m1", "acme/m3"], "enforceAvailableModels": true, "deniedModels": denied})
    };
    assert_sent(&run(policy(&["m1"]), "acme/m1", &[]), "m3");
    assert_sent(&run(policy(&[]), "acme/m1", &[]), "m1");
}

/// 未開 `enforceAvailableModels` 時，預設模型不在清單內仍可啟動（FR-175-07）。
#[test]
fn d409_without_enforcement_only_the_denial_applies() {
    let policy = |denied: &[&str]| json!({"availableModels": ["acme/m3"], "deniedModels": denied});
    assert_sent(&run(policy(&[]), "acme/m1", &[]), "m1");
    assert_blocked(&run(policy(&["m1"]), "acme/m1", &[]));
}

#[test]
fn d409_a_full_name_still_blocks() {
    assert_blocked(&run(json!({"deniedModels": ["acme/m1"]}), "acme/m1", &[]));
}
