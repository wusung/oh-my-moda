//! SA-376（REQ-327 FR-327-02、05、12）：用戶端憑證（mTLS）整合測試。憑證輪替見 `sa376_mtls_reload.rs`。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, REPLY, Sandbox};
use crate::sa376_mtls_support::{
    CERT, Ca, KEY, MtlsEndpoint, PASSPHRASE, SECRET, assert_no_secret, configured, debug_log, install,
};
use crate::sa376_support::signed_by_ca;
use serde_json::json;

#[track_caller]
fn assert_ok(sandbox: &Sandbox, out: &Output) {
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{}", out.stdout);
    assert_no_secret(sandbox, out);
}

/// 連線失敗、端點沒有收到請求；回傳全部輸出。
#[track_caller]
fn assert_refused(endpoint: &MtlsEndpoint, sandbox: &Sandbox, out: &Output) -> String {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert_eq!(out.code, Some(1), "{all}");
    assert!(!all.contains(REPLY), "{all}");
    assert_eq!(endpoint.seen().len(), 0, "{all}");
    assert_no_secret(sandbox, out);
    all
}

/// 第 1 列：沒有設定用戶端憑證 → 失敗，並說明要設哪兩個變數。
#[test]
fn endpoint_refuses_without_a_client_certificate() {
    let endpoint = MtlsEndpoint::start(&Ca::new());
    let sandbox = endpoint.sandbox();
    let all = assert_refused(&endpoint, &sandbox, &sandbox.run(&["-p", "go"]));
    assert!(all.contains("the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT"), "{all}");
}

/// 第 2、3 列：未加密與加密的私鑰都能用，端點收到的就是設定的憑證。
#[test]
fn configured_certificate_is_sent() {
    let ca = Ca::new();
    let endpoint = MtlsEndpoint::start(&ca);
    let client = ca.issue("client");
    for (key, passphrase) in [(client.key_pem(), None), (client.encrypted_key_pem(), Some(SECRET))] {
        let before = endpoint.seen().len();
        let mut sandbox = configured(endpoint.sandbox());
        install(&sandbox, &client.cert_pem(), &key);
        if let Some(passphrase) = passphrase {
            sandbox = sandbox.with(PASSPHRASE, passphrase);
        }
        assert_ok(&sandbox, &sandbox.run(&["-p", "go"]));
        let seen = endpoint.seen();
        assert!(seen.len() > before);
        assert!(seen[before..].iter().all(|der| *der == client.der()));
    }
}

/// 端點不信任的憑證 → 失敗，並提示檢查兩個變數。
#[test]
fn rejected_certificate_is_explained() {
    let endpoint = MtlsEndpoint::start(&Ca::new());
    let other = Ca::new().issue("client");
    let sandbox = configured(endpoint.sandbox());
    install(&sandbox, &other.cert_pem(), &other.key_pem());
    let all = assert_refused(&endpoint, &sandbox, &sandbox.run(&["-p", "go"]));
    assert!(all.contains("the server may have rejected the client certificate; check CLAUDE_CODE_CLIENT_CERT"), "{all}");
}

/// 第 4 列：設定不完整或密碼錯誤 → 失敗，訊息有原因與變數名稱。
#[test]
fn incomplete_settings_are_explained() {
    let ca = Ca::new();
    let endpoint = MtlsEndpoint::start(&ca);
    let client = ca.issue("client");
    let sandbox = || {
        let sandbox = configured(endpoint.sandbox());
        install(&sandbox, &client.cert_pem(), &client.encrypted_key_pem());
        sandbox
    };
    let wrong = format!("{SECRET}-wrong");
    for (sandbox, reason) in [
        (sandbox().without(KEY), "CLAUDE_CODE_CLIENT_CERT is set but CLAUDE_CODE_CLIENT_KEY is not; set both"),
        (sandbox().without(CERT), "CLAUDE_CODE_CLIENT_KEY is set but CLAUDE_CODE_CLIENT_CERT is not; set both"),
        (sandbox().with(PASSPHRASE, &wrong), "check CLAUDE_CODE_CLIENT_KEY_PASSPHRASE"),
    ] {
        let all = assert_refused(&endpoint, &sandbox, &sandbox.run(&["-p", "go"]));
        assert!(all.contains("client certificate not used: ") && all.contains(reason), "{all}");
    }
}

/// 第 5、6 列：端點不要求用戶端憑證時，設定有問題也照常使用，問題只寫在 debug log。
#[test]
fn endpoint_without_client_auth_is_unaffected() {
    let endpoint = signed_by_ca();
    let client = Ca::new().issue("client");
    for (key, loaded) in [(client.key_pem(), true), (client.encrypted_key_pem(), false)] {
        let sandbox = configured(Sandbox::new(&endpoint.url)).with(PASSPHRASE, &format!("{SECRET}-wrong"));
        let server_ca = sandbox.write("server-ca.pem", &endpoint.ca).display().to_string();
        let sandbox = sandbox.with("NODE_EXTRA_CA_CERTS", &server_ca);
        install(&sandbox, &client.cert_pem(), &key);
        let out = sandbox.run(&["-p", "go"]);
        assert_ok(&sandbox, &out);
        assert!(!out.stderr.contains("warning"), "{}", out.stderr);
        let log = debug_log(&sandbox);
        assert!(log.contains(&format!("client.pem (loaded: {loaded})")), "{log}");
        assert_eq!(log.contains("client certificate not used: CLAUDE_CODE_CLIENT_KEY: could not decrypt"), !loaded, "{log}");
    }
}

/// 第 7 列：子程序拿得到兩個路徑，拿不到密碼。
#[test]
fn passphrase_is_not_passed_to_commands() {
    let ca = Ca::new();
    let endpoint = MtlsEndpoint::start(&ca);
    let client = ca.issue("client");
    let sandbox = configured(endpoint.sandbox()).with(PASSPHRASE, SECRET);
    install(&sandbox, &client.cert_pem(), &client.encrypted_key_pem());
    endpoint.call_bash("env > env.txt");
    assert_ok(&sandbox, &sandbox.run(&["-p", "--permission-mode", "bypassPermissions", "go"]));
    let env = std::fs::read_to_string(sandbox.path("proj/env.txt")).unwrap();
    assert!(env.contains(&format!("{CERT}=")) && env.contains(&format!("{KEY}=")), "缺少路徑變數");
    assert!(!env.contains(PASSPHRASE) && !env.contains(SECRET), "密碼傳給了子程序");
}

/// 第 11 列：使用者設定檔的 `env` 有效；專案設定檔的 `env` 不能指定憑證。
#[test]
fn only_user_settings_env_can_set_the_paths() {
    let ca = Ca::new();
    let endpoint = MtlsEndpoint::start(&ca);
    let client = ca.issue("client");
    let sandbox = endpoint.sandbox();
    install(&sandbox, &client.cert_pem(), &client.key_pem());
    let env = json!({"env": {CERT: sandbox.path("client.pem"), KEY: sandbox.path("client.key")}});
    sandbox.write("proj/.claude/settings.json", &env);
    assert_refused(&endpoint, &sandbox, &sandbox.run(&["-p", "go"]));
    sandbox.write("home/.ommd/settings.json", &env);
    assert_ok(&sandbox, &sandbox.run(&["-p", "go"]));
    assert!(endpoint.seen().iter().all(|der| *der == client.der()));
}
