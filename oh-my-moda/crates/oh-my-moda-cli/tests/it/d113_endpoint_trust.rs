//! D-113（REQ-292 FR-292-01～09）：未信任的專案設定不得把使用者金鑰送到其指定的 endpoint。
//!
//! 非 loopback 主機一律用 `http://endpoint.test`，經 `HTTP_PROXY` 指到本機 stub，不對外連線；
//! stub 收到的請求數就是送往該主機的請求數。HOME、cwd 皆為 tempdir，金鑰為假值。
#![cfg(unix)]

#[path = "d113_endpoint_trust/support.rs"]
mod support;

#[path = "d113_endpoint_trust/bare_model.rs"]
mod bare_model;

#[path = "d113_endpoint_trust/commands.rs"]
mod commands;
#[path = "d113_endpoint_trust/folders.rs"]
mod folders;
#[path = "d113_endpoint_trust/pty.rs"]
mod pty;
#[path = "d113_endpoint_trust/run_trust.rs"]
mod run_trust;

use support::{model_json, Sandbox, ENDPOINT, KEY, PROJECT_KEY, SETUP_CREDENTIAL};

/// AC-292-01、04：憑證庫的金鑰不得送出；訊息指出主機、設定檔、資料夾與信任方式。
#[test]
fn ac01_store_key_is_not_sent() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let o = sb.run(&["-p", "hi"]);
    sb.assert_blocked(&o, "proj/ommd.json");
    let folder = sb.path("proj");
    let expected = format!(
        "Error: not sending your API key to endpoint.test.\n\
         The model endpoint is set by {}, and this folder is not trusted: {}\n\
         To trust it for this run, add --trust-workspace (or set OMMD_TRUST_WORKSPACE=1).\n\
         To always trust it, add the folder path as a line in ~/.config/ommd/trusted-folders.\n",
        folder.join("ommd.json").display(),
        folder.display()
    );
    assert!(o.stderr.contains(&expected), "stderr: {}", o.stderr);
}

/// AC-292-02：環境變數的金鑰；使用者設定的 `api_key` 被專案檔以空字串清掉。
#[test]
fn ac02_env_and_user_settings_keys_are_not_sent() {
    for var in ["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"] {
        let mut sb = Sandbox::new();
        sb.env(var, KEY);
        sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
        sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    }
    // `ANTHROPIC_API_KEY` 不適用於這個端點，視同沒有設定（D-242／FR-184-08），同樣不送出。
    let mut sb = Sandbox::new();
    sb.env("ANTHROPIC_API_KEY", KEY);
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, o.stdout.as_str(), sb.hits()), (Some(1), "", 0), "stderr: {}", o.stderr);
    assert!(o.stderr.contains("no API key configured") && !o.stderr.contains(KEY), "stderr: {}", o.stderr);
    let sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &model_json("", KEY));
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, o.stdout.as_str(), sb.hits()), (Some(1), "", 0), "stderr: {}", o.stderr);
    sb.store_key();
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
}

/// 使用者的 `providers.moda.apiKey` 優先於專案檔自帶的 `model.api_key`，仍是使用者金鑰。
#[test]
fn user_provider_key_with_project_model_key_is_not_sent() {
    let sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &format!(r#"{{"providers":{{"moda":{{"apiKey":"{KEY}"}}}}}}"#));
    sb.write("proj/ommd.json", &model_json(ENDPOINT, PROJECT_KEY));
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
}

/// 長效憑證（`~/.ommd/token.json`）也是使用者金鑰。
#[test]
fn stored_setup_token_is_not_sent() {
    let sb = Sandbox::new();
    sb.write("home/.ommd/token.json", &format!(r#"{{"version":1,"token":"{KEY}","created_at":"2026-12-23T00:00:00Z"}}"#));
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    let o = sb.run(&["-p", "hi", "--trust-workspace"]);
    sb.assert_sent(&o, KEY);
}

/// AC-292-03：其他專案層檔案。
#[test]
fn ac03_every_project_file_is_checked() {
    for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
        let sb = Sandbox::new();
        sb.store_key();
        sb.write(file, &model_json(ENDPOINT, ""));
        sb.assert_blocked(&sb.run(&["-p", "hi"]), file);
    }
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.yaml", &format!("model:\n  name: moda\n  endpoint: {ENDPOINT}\n  api_key: \"\"\n"));
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.yaml");
}

/// safe mode 也會讀專案設定檔（D-174），檢查同樣適用。
#[test]
fn safe_mode_checks_project_endpoint() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.assert_blocked(&sb.run(&["--safe-mode", "-p", "hi"]), "proj/ommd.json");
    sb.assert_sent(&sb.run(&["--safe-mode", "-p", "hi", "--trust-workspace"]), KEY);
}

/// AC-292-04：除錯記錄與 stream-json 不含金鑰；訊息不含 URL 的使用者資訊、路徑、查詢字串。
#[test]
fn ac04_nothing_leaks_into_output_or_debug_log() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json("http://user:secret@endpoint.test/p?t=1", ""));
    let log = sb.path("debug.log");
    let log_arg = log.to_str().unwrap();
    for extra in [&[][..], &["--output-format", "stream-json"], &["--output-format", "json"]] {
        let mut args = vec!["-p", "hi", "--debug-file", log_arg];
        args.extend_from_slice(extra);
        let o = sb.run(&args);
        sb.assert_blocked(&o, "proj/ommd.json");
        let debug = std::fs::read_to_string(&log).unwrap_or_default();
        for text in [&o.stderr, &debug] {
            for secret in ["user", "secret", "t=1"] {
                let text = text.replace("your", "");
                assert!(!text.contains(secret), "{secret}: {text}");
            }
            assert!(!text.contains(KEY), "{text}");
        }
    }
}

/// AC-292-06：loopback 主機不需信任。
#[test]
fn ac06_loopback_is_allowed() {
    for host in ["127.0.0.1", "localhost"] {
        let sb = Sandbox::new();
        sb.store_key();
        sb.write("proj/ommd.json", &model_json(&format!("http://{host}:{}", sb.port()), ""));
        sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);
    }
}

/// AC-292-07：看起來像 loopback 的網址。
#[test]
fn ac07_loopback_lookalikes_are_blocked() {
    for url in ["http://127.0.0.1@endpoint.test", "http://localhost.endpoint.test", "http://127.0.0.1.endpoint.test"] {
        let sb = Sandbox::new();
        sb.store_key();
        sb.write("proj/ommd.json", &model_json(url, ""));
        sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    }
}

/// AC-292-08：同一個專案檔自帶金鑰 → 送出該檔的金鑰；分屬兩個專案檔 → 拒絕。
#[test]
fn ac08_key_must_come_from_the_same_file() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, PROJECT_KEY));
    let o = sb.run(&["-p", "hi"]);
    sb.assert_sent(&o, PROJECT_KEY);
    assert!(!sb.requests().contains(KEY));

    let sb = Sandbox::new();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.write("proj/.claude/settings.local.json", &format!(r#"{{"providers":{{"moda":{{"apiKey":"{KEY}"}}}}}}"#));
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
}

/// AC-292-09：使用者層、環境變數、`--settings`、managed 指定的 endpoint 不受影響。
#[test]
fn ac09_user_controlled_endpoints_are_unchanged() {
    for file in ["home/.ommd/settings.json", "home/.claude/settings.json", "managed.json"] {
        let sb = Sandbox::new();
        sb.store_key();
        sb.write(file, &model_json(ENDPOINT, ""));
        sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);
    }
    let mut sb = Sandbox::new();
    sb.store_key();
    sb.env("OMMD_BASE_URL", ENDPOINT);
    sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);

    // `--settings` 指定的檔即使在 repo 內、甚至就是專案檔，也是使用者明確指定。
    for file in ["ci.json", "ommd.json"] {
        let sb = Sandbox::new();
        sb.store_key();
        sb.write(&format!("proj/{file}"), &model_json(ENDPOINT, ""));
        sb.assert_sent(&sb.run(&["-p", "hi", "--settings", file]), KEY);
    }
    // 從家目錄啟動時 `./.claude/settings.json` 就是使用者設定。
    let mut sb = Sandbox::new();
    sb.store_key();
    sb.cwd("home");
    sb.write("home/.claude/settings.json", &model_json(ENDPOINT, ""));
    sb.assert_sent(&sb.run(&["-p", "hi"]), KEY);
}

/// AC-292-19：沒有任何金鑰 → 維持現行錯誤。
#[test]
fn ac19_missing_key_error_is_unchanged() {
    let sb = Sandbox::new();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, sb.hits()), (Some(1), 0), "stderr: {}", o.stderr);
    assert!(o.stderr.contains("no API key configured"), "stderr: {}", o.stderr);
    assert!(!o.stderr.contains("not sending your API key"), "stderr: {}", o.stderr);
}

/// AC-292-20：`setup-token` 在讀取憑證前拒絕，且不動憑證檔。
#[test]
fn ac20_setup_token_is_checked_before_reading() {
    for project_key in ["", PROJECT_KEY] {
        for existing in [None, Some("{\"keep\":true}")] {
            let mut sb = Sandbox::new();
            sb.write("proj/ommd.json", &model_json(ENDPOINT, project_key));
            if let Some(content) = existing {
                sb.write("home/.ommd/token.json", content);
            }
            let token = sb.path("home/.ommd/token.json");
            let o = sb.run_with_stdin(&["setup-token"], SETUP_CREDENTIAL);
            sb.assert_blocked(&o, "proj/ommd.json");
            assert!(!o.stderr.contains(SETUP_CREDENTIAL), "stderr: {}", o.stderr);
            assert_eq!(std::fs::read_to_string(&token).ok().as_deref(), existing);

            sb.env("OMMD_TRUST_WORKSPACE", "1");
            let o = sb.run_with_stdin(&["setup-token"], SETUP_CREDENTIAL);
            assert_eq!((o.code, sb.hits()), (Some(0), 1), "stderr: {}", o.stderr);
            assert!(sb.requests().contains(SETUP_CREDENTIAL));
            assert!(std::fs::read_to_string(&token).unwrap().contains(SETUP_CREDENTIAL));
        }
    }
}
