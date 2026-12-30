//! SA-376（REQ-327 FR-327-03、04、11、12）：CA 憑證來源整合測試（交接單 commit 2 測試表第 1～8 列）。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox, REPLY};
use crate::sa376_support::{self_signed_without_ca, signed_by_ca};
use serde_json::json;

const EXTRA: &str = "NODE_EXTRA_CA_CERTS";
const STORE: &str = "CLAUDE_CODE_CERT_STORE";
const HINT: &str = "set NODE_EXTRA_CA_CERTS to its PEM file";

#[track_caller]
fn assert_ok(what: &str, out: &Output) {
    assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{what}：{}", out.stdout);
}

/// 連線因憑證失敗；回傳全部輸出。
#[track_caller]
fn assert_refused(what: &str, out: &Output) -> String {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert_eq!(out.code, Some(1), "{what}：{all}");
    assert!(!all.contains(REPLY), "{what}：{all}");
    assert!(all.contains("invalid peer certificate"), "{what}：{all}");
    all
}

fn warnings(out: &Output) -> Vec<&str> {
    out.stderr.lines().filter(|line| line.starts_with("ommd: warning: ")).collect()
}

/// 第 1 列：沒有設定 → 連線失敗，並提示 `NODE_EXTRA_CA_CERTS`。
#[test]
fn unknown_ca_is_refused_with_a_hint() {
    let endpoint = signed_by_ca();
    let out = Sandbox::new(&endpoint.url).run(&["-p", "go"]);
    let all = assert_refused("沒有設定", &out);
    assert!(all.contains(HINT), "{all}");
    assert!(warnings(&out).is_empty(), "{}", out.stderr);
}

/// 第 2 列：指向測試 CA → 成功、沒有警告，debug log 有路徑與張數。
#[test]
fn extra_ca_is_trusted() {
    let endpoint = signed_by_ca();
    let sandbox = Sandbox::new(&endpoint.url);
    let ca = sandbox.write("corp-ca.pem", &endpoint.ca).display().to_string();
    let sandbox = sandbox.with(EXTRA, &ca);
    let out = sandbox.run(&["-p", "go"]);
    assert_ok("測試 CA", &out);
    assert!(warnings(&out).is_empty(), "{}", out.stderr);
    let log = std::fs::read_to_string(sandbox.path("debug.log")).unwrap();
    assert!(log.contains(&format!("NODE_EXTRA_CA_CERTS: using 1 certificate(s) from {ca}")), "{log}");
    assert!(!log.contains("BEGIN CERTIFICATE"), "{log}");
}

/// 第 3 列：第二張損壞、第三張才是測試 CA → 成功，恰好一行警告。
#[test]
fn broken_certificate_in_the_file_is_skipped() {
    let (other, endpoint) = (signed_by_ca(), signed_by_ca());
    let sandbox = Sandbox::new(&endpoint.url);
    let broken = "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n";
    let ca = sandbox.write("corp-ca.pem", format!("{}{broken}{}", other.ca, endpoint.ca)).display().to_string();
    let out = sandbox.with(EXTRA, &ca).run(&["-p", "go"]);
    assert_ok("第二張損壞", &out);
    let expected = format!("ommd: warning: NODE_EXTRA_CA_CERTS: ignored 1 unreadable certificate(s) in {ca}; the others are used");
    assert_eq!(warnings(&out), [expected]);
}

/// 第 4 列：檔案不是 PEM 或不存在 → 只警告；端點由系統憑證信任時照常連線。
#[test]
fn unusable_file_only_warns() {
    let endpoint = signed_by_ca();
    for (name, content, expected) in [
        ("text.pem", Some("not a certificate"), "NODE_EXTRA_CA_CERTS: no usable certificate in "),
        ("missing.pem", None, "NODE_EXTRA_CA_CERTS: could not read "),
    ] {
        let sandbox = Sandbox::new(&endpoint.url);
        if let Some(content) = content {
            sandbox.write(name, content);
        }
        let file = sandbox.path(name).display().to_string();
        let system = sandbox.write("system.pem", &endpoint.ca).display().to_string();
        let expected = format!("ommd: warning: {expected}{file}");

        let sandbox = sandbox.with(EXTRA, &file);
        let out = sandbox.run(&["-p", "go"]);
        assert_refused(name, &out);
        assert_eq!(warnings(&out).len(), 1, "{}", out.stderr);
        assert!(warnings(&out)[0].starts_with(&expected), "{}", out.stderr);

        let out = sandbox.with("SSL_CERT_FILE", &system).run(&["-p", "go"]);
        assert_ok(name, &out);
        assert_eq!(warnings(&out).len(), 1, "{}", out.stderr);
        assert!(warnings(&out)[0].starts_with(&expected), "{}", out.stderr);
    }
}

/// 第 5 列（AC-327-02）：指向沒有 CA 標示的自簽憑證 → 拒絕並說明原因，不提示再設一次。
#[test]
fn extra_certificate_without_the_ca_flag_is_refused() {
    let endpoint = self_signed_without_ca();
    let sandbox = Sandbox::new(&endpoint.url);
    let ca = sandbox.write("self-signed.pem", &endpoint.ca).display().to_string();
    let all = assert_refused("沒有 CA 標示", &sandbox.with(EXTRA, &ca).run(&["-p", "go"]));
    assert!(all.contains("certificate is not a CA"), "{all}");
    assert!(!all.contains(HINT), "{all}");
}

/// 第 6 列（AC-327-03）：`bundled` 不用系統憑證，`NODE_EXTRA_CA_CERTS` 仍然有效。
#[test]
fn cert_store_selects_the_source() {
    let endpoint = signed_by_ca();
    let sandbox = Sandbox::new(&endpoint.url);
    let ca = sandbox.write("ca.pem", &endpoint.ca).display().to_string();
    let sandbox = sandbox.with("SSL_CERT_FILE", &ca);
    assert_ok("系統憑證", &sandbox.run(&["-p", "go"]));
    let sandbox = sandbox.with(STORE, "bundled");
    assert_refused("bundled", &sandbox.run(&["-p", "go"]));
    assert_ok("bundled 加額外憑證", &sandbox.with(EXTRA, &ca).run(&["-p", "go"]));
}

/// 第 7 列：無法辨識的值 → 一行警告，照預設使用系統憑證。
#[test]
fn unknown_cert_store_value_warns_once() {
    let endpoint = signed_by_ca();
    let sandbox = Sandbox::new(&endpoint.url);
    let ca = sandbox.write("ca.pem", &endpoint.ca).display().to_string();
    let out = sandbox.with("SSL_CERT_FILE", &ca).with(STORE, "foo").run(&["-p", "go"]);
    assert_ok("foo", &out);
    assert_eq!(warnings(&out).len(), 1, "{}", out.stderr);
    assert!(warnings(&out)[0].contains(STORE), "{}", out.stderr);
}

/// 第 8 列：使用者層設定檔的 `env` 也有效。
#[test]
fn user_settings_env_sets_the_extra_ca() {
    let endpoint = signed_by_ca();
    let sandbox = Sandbox::new(&endpoint.url);
    let ca = sandbox.write("corp-ca.pem", &endpoint.ca).display().to_string();
    sandbox.write("home/.ommd/settings.json", json!({"env": {EXTRA: ca}}));
    assert_ok("使用者設定", &sandbox.run(&["-p", "go"]));
}
