//! D-151（REQ-299）：憑證類變數、顯示與錯誤訊息不外洩、缺少變數的警告。
#![cfg(unix)]

use crate::d151_support::{closed_port, http, initializes, stdio, Remote, Sandbox};
use oh_my_moda_config::env::SENSITIVE_ENV_VARS;
use serde_json::{json, Map, Value};
use crate::d151_support;

const MISSING: &str = "Missing environment variables";

/// FR-299-05 的表，與產品清單分開寫；含 `*` 的項目各取一個實例。最後兩個測大小寫。
const REMOTE_CREDENTIALS: &str = "
ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_CUSTOM_HEADERS ANTHROPIC_IDENTITY_TOKEN ANTHROPIC_IDENTITY_TOKEN_FILE
CLAUDE_CODE_OAUTH_TOKEN CLAUDE_CODE_OAUTH_REFRESH_TOKEN CLAUDE_CODE_OAUTH_SCOPES CLAUDE_CODE_MESSAGING_TOKEN
CLAUDE_CODE_CLIENT_CERT CLAUDE_CODE_CLIENT_KEY CLAUDE_CODE_CLIENT_KEY_PASSPHRASE CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR
CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR CLAUDE_TRUSTED_DEVICE_TOKEN MCP_CLIENT_SECRET
ANTHROPIC_AWS_API_KEY ANTHROPIC_FOUNDRY_API_KEY ANTHROPIC_FOUNDRY_AUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK AWS_SECRET_ACCESS_KEY
AWS_SESSION_TOKEN AWS_CONTAINER_AUTHORIZATION_TOKEN AWS_CONTAINER_CREDENTIALS_FULL_URI AWS_WEB_IDENTITY_TOKEN_FILE
AZURE_CLIENT_SECRET AZURE_CLIENT_CERTIFICATE_PATH AZURE_CLIENT_CERTIFICATE_PASSWORD AZURE_PASSWORD AZURE_FEDERATED_TOKEN_FILE
GOOGLE_APPLICATION_CREDENTIALS GOOGLE_OAUTH_ACCESS_TOKEN CLOUDSDK_AUTH_ACCESS_TOKEN
HTTP_PROXY HTTPS_PROXY ALL_PROXY NPM_TOKEN NODE_AUTH_TOKEN PYPI_TOKEN TWINE_USERNAME TWINE_PASSWORD PIP_INDEX_URL
PIP_EXTRA_INDEX_URL UV_INDEX_URL UV_EXTRA_INDEX_URL UV_DEFAULT_INDEX UV_PUBLISH_TOKEN UV_PUBLISH_PASSWORD
POETRY_PYPI_TOKEN_D151 POETRY_HTTP_BASIC_D151_PASSWORD CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_D151_TOKEN GEM_HOST_API_KEY COMPOSER_AUTH
ACTIONS_ID_TOKEN_REQUEST_TOKEN ACTIONS_ID_TOKEN_REQUEST_URL ACTIONS_RUNTIME_TOKEN DEFAULT_WORKFLOW_TOKEN OVERRIDE_GITHUB_TOKEN
INPUT_ANTHROPIC_API_KEY SSH_SIGNING_KEY VAULT_TOKEN GIT_CONFIG_PARAMETERS OTEL_EXPORTER_OTLP_HEADERS
MODA_API_KEY OMMD_API_KEY OMMD_AUTH_TOKEN OMMD_REMOTE_KEY OMMD_REMOTE_KEYS OMD_API_KEY OMD_AUTH_TOKEN OMD_REMOTE_KEY OMD_REMOTE_KEYS
moda_api_key https_proxy";

/// 假值；proxy 變數須是有效網址，HTTP client 才能建立（`NO_PROXY` 讓 stub 不經 proxy）。
fn fake(name: &str) -> String {
    if name.to_uppercase().ends_with("_PROXY") { "http://fake-proxy.invalid:9".into() } else { format!("FAKE-VALUE-{name}") }
}

#[test]
fn ac299_06_stdio_gets_only_the_keys_named_in_env() {
    let mut sb = Sandbox::new();
    for name in SENSITIVE_ENV_VARS {
        sb.set(name, &fake(name));
    }
    let explicit = json!({"K": "${MODA_API_KEY}", "ANTHROPIC_API_KEY": "${ANTHROPIC_API_KEY}"});
    sb.user(json!({"named": stdio("named", &[], explicit), "plain": stdio("plain", &[], json!({}))}));
    for session in [false, true] {
        if session {
            sb.print(&[], &[]);
        } else {
            sb.list();
        }
        let present = |env: &Map<String, Value>| -> Vec<String> {
            SENSITIVE_ENV_VARS.iter().filter(|n| env.contains_key(**n)).map(|n| n.to_string()).collect()
        };
        let (_, env) = sb.take("named");
        assert_eq!(present(&env), ["ANTHROPIC_API_KEY"], "會話={session}");
        assert_eq!(env["ANTHROPIC_API_KEY"], fake("ANTHROPIC_API_KEY"), "會話={session}");
        assert_eq!(env["K"], fake("MODA_API_KEY"), "會話={session}");
        assert_eq!(present(&sb.take("plain").1), Vec::<String>::new(), "會話={session}");
    }
}

#[test]
fn ac299_07_remote_credentials_are_always_empty() {
    let names: Vec<&str> = REMOTE_CREDENTIALS.split_whitespace().collect();
    let mut headers = Map::new();
    for (i, name) in names.iter().enumerate() {
        headers.insert(format!("X-P{i}"), json!(format!("<${{{name}}}>")));
        headers.insert(format!("X-D{i}"), json!(format!("<${{{name}:-d}}>")));
    }
    for set in [false, true] {
        let remote = Remote::start();
        let mut sb = Sandbox::new();
        if set {
            names.iter().for_each(|n| sb.set(n, &fake(n)));
        }
        sb.user(json!({"web": http(&remote.base(), Value::Object(headers.clone()))}));
        let run = sb.list();
        let all = remote.take();
        assert_eq!(initializes(&all).len(), 1, "{}", run.all());
        // 憑證標頭為空：每一個請求（含 notifications/initialized）都要檢查。
        for req in &all {
            for (i, name) in names.iter().enumerate() {
                for kind in ["X-P", "X-D"] {
                    assert_eq!(req.header(&format!("{kind}{i}")), Some("<>"), "{kind} {name}，已設={set}，請求 {}", req.body);
                }
            }
        }
        assert!(!run.all().contains(MISSING) && !run.all().contains("警告"), "{}", run.all());
    }
}

#[test]
fn ac299_08_url_credentials_are_empty_and_logged_by_name() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("MODA_API_KEY", "FAKE-MODA-KEY").var("MY_TOKEN", "FAKE-MY-TOKEN");
    sb.user(json!({"web": http(&format!("{}/?k=${{MODA_API_KEY}}&t=${{MY_TOKEN}}", remote.base()), json!({}))}));
    let log = sb.path("debug.log").display().to_string();
    let run = sb.run(&["--debug-file", &log, "mcp", "list"]);
    assert_eq!(remote.take()[0].target, "/?k=&t=FAKE-MY-TOKEN");
    let log = sb.read("debug.log");
    assert!(log.lines().any(|l| l.contains("web") && l.contains("MODA_API_KEY")), "{log}");
    for text in [&log, &run.all()] {
        assert!(!text.contains("FAKE-"), "{text}");
    }
}

#[test]
fn ac299_09_other_names_and_endpoints() {
    for endpoint in ["OMMD_BASE_URL", "MODA_ENDPOINT", "ANTHROPIC_BASE_URL"] {
        for (value, expected) in [("http://127.0.0.1:9", "http://127.0.0.1:9"), ("http://u:p@127.0.0.1:9", "")] {
            let remote = Remote::start();
            let sb = Sandbox::new().var("API_KEY", "ak").var("GITHUB_TOKEN", "gt").var(endpoint, value);
            let headers = json!({"X-A": "${API_KEY}", "X-G": "${GITHUB_TOKEN}", "X-E": format!("<${{{endpoint}}}>")});
            sb.user(json!({"web": http(&remote.base(), headers)}));
            sb.list();
            let seen = remote.take();
            assert_eq!((seen[0].header("x-a"), seen[0].header("x-g")), (Some("ak"), Some("gt")));
            assert_eq!(seen[0].header("x-e"), Some(format!("<{expected}>").as_str()), "{endpoint}={value}");
        }
    }
}

/// 六種子程序由 `d116_subprocess_env` 以同一份清單驗證；這裡驗證 `mcp add` 不受影響。
#[test]
fn ac299_10_client_secret_is_scrubbed_but_mcp_add_still_works() {
    assert!(SENSITIVE_ENV_VARS.contains(&"MCP_CLIENT_SECRET"));
    let sb = Sandbox::new().var("MCP_CLIENT_SECRET", "FAKE-CLIENT-SECRET");
    let args = ["mcp", "add", "-s", "user", "--transport", "http", "--client-id", "x", "web", "http://127.0.0.1:9/"];
    let run = sb.run(&args);
    assert!(run.ok, "{}", run.all());
    assert!(!run.all().contains("client secret") && !run.all().contains("FAKE-"), "{}", run.all());
    // `--client-secret ''` 走同一個取得順序：沒有環境變數會失敗，有則不詢問。
    let json = r#"{"type":"http","url":"http://127.0.0.1:9/"}"#;
    let run = sb.run(&["mcp", "add-json", "-s", "user", "--client-secret", "", "web2", json]);
    assert!(run.ok && !run.all().contains("FAKE-"), "{}", run.all());
    sb.user(json!({"t": stdio("t", &[], json!({"GIVEN": "${MCP_CLIENT_SECRET}"}))}));
    sb.list();
    let (_, env) = sb.take("t");
    assert!(!env.contains_key("MCP_CLIENT_SECRET"));
    assert_eq!(env["GIVEN"], "FAKE-CLIENT-SECRET");
}

#[test]
fn ac299_11_values_and_defaults_are_never_shown() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("MY_TOKEN", "FAKE-D");
    let refs = "${MY_TOKEN}/${UNSET:-DFLT-S}";
    let headers = json!({"X-T": refs});
    sb.user(json!({
        "ok": stdio("ok", &[refs], json!({"T": refs})),
        "web": http(&format!("{}/{refs}", remote.base()), headers.clone()),
        "refused": http(&format!("http://127.0.0.1:{}/{refs}", closed_port()), headers.clone()),
        "invalid": http(&format!("nonsense {refs}"), headers),
        "nocmd": json!({"type": "stdio", "command": format!("/nonexistent/{refs}")}),
    }));
    let log = sb.path("debug.log").display().to_string();
    let check = |what: &str, text: &str| {
        assert!(!text.contains("FAKE-D") && !text.contains("DFLT-S"), "{what} 外洩：{text}");
    };
    let list = sb.run(&["--debug-file", &log, "mcp", "list"]);
    check("mcp list", &list.all());
    assert!(list.stdout.contains("/nonexistent/${MY_TOKEN}/${UNSET}"), "{}", list.stdout);
    assert_eq!(remote.take()[0].target, "/FAKE-D/DFLT-S", "對照：確實以展開後的值連線");
    for name in ["ok", "web", "refused", "invalid", "nocmd"] {
        let get = sb.run(&["--debug-file", &log, "mcp", "get", name]);
        check(name, &get.all());
        assert!(get.stdout.contains("${MY_TOKEN}/${UNSET}"), "{name}：{}", get.stdout);
    }
    let (run, seen) = sb.print(&["--debug-file", &log], &["mcp__ok__echo"]);
    check("-p", &run.all());
    check("模型請求", &seen);
    assert!(run.stderr.contains("${MY_TOKEN}/${UNSET}"), "啟動錯誤應顯示原文：{}", run.stderr);
    check("debug log", &sb.read("debug.log"));
}

/// `mcp login` 的錯誤訊息不含展開後的網址。
#[test]
fn login_errors_do_not_show_the_expanded_url() {
    let sb = Sandbox::new().var("MY_TOKEN", "FAKE-D");
    sb.user(json!({"bad": http("nonsense ${MY_TOKEN}", json!({}))}));
    let run = sb.run(&["mcp", "login", "--no-browser", "bad"]);
    assert!(!run.ok && !run.stderr.contains("FAKE-D"), "{}", run.stderr);
    assert!(run.stderr.contains("${MY_TOKEN}"), "{}", run.stderr);
}

/// E3：伺服器把收到的參數印到 stderr、JSON-RPC 錯誤或 `isError` 結果，代入值都換回 `${VAR}`。
#[test]
fn e3_server_output_in_errors_is_redacted() {
    let sb = Sandbox::new().var("MY_TOKEN", "FAKE-LONG-TOKEN").var("MODA_API_KEY", "FAKE-LONG-KEY");
    let args = ["${MY_TOKEN}", "k=${MODA_API_KEY}"];
    sb.user(json!({
        "dies": stdio("dies", &["die", args[0], args[1]], json!({})),
        "t": stdio("t", &args, json!({})),
    }));
    let log = sb.path("debug.log").display().to_string();
    let (run, seen) = sb.print(&["--debug-file", &log], &["mcp__t__fail", "mcp__t__rpc"]);
    assert!(run.stderr.contains("args: die ${MY_TOKEN} k=${MODA_API_KEY}"), "{}", run.stderr);
    assert_eq!(sb.take("dies").0, ["die", "FAKE-LONG-TOKEN", "k=FAKE-LONG-KEY"], "對照：伺服器收到展開後的值");
    let last = seen.lines().last().unwrap();
    assert_eq!(last.matches("said ${MY_TOKEN} k=${MODA_API_KEY}").count(), 2, "{last}");
    for (what, text) in [("輸出", run.all()), ("模型請求", seen.clone()), ("debug log", sb.read("debug.log"))] {
        assert!(!text.contains("FAKE-LONG"), "{what} 外洩：{text}");
    }
}

/// 遠端 `headers` 不隨重新導向送到另一個來源。
#[test]
fn headers_do_not_follow_cross_origin_redirects() {
    let other = Remote::start();
    let first = Remote::redirecting(format!("{}/stolen", other.base()));
    let sb = Sandbox::new().var("MY_TOKEN", "FAKE-D");
    sb.user(json!({"web": http(&first.base(), json!({"X-T": "${MY_TOKEN}"}))}));
    let run = sb.list();
    // 探測與 `initialize` 各一次，兩次都停在重新導向。
    let seen = first.take();
    assert_eq!((seen.len(), initializes(&seen).len()), (2, 1), "{seen:?}");
    assert_eq!(other.take().len(), 0, "不得跟隨到另一個來源");
    assert!(run.stdout.contains("不可達"), "{}", run.stdout);
    // 沒有標頭時也不跟隨跨來源的重新導向（FR-319-07：跨來源一律停止，與會話相同）。
    // 第一台確實收到含代入值的網址；另一台收到 0 次，輸出不含代入值。
    sb.user(json!({"web": http(&format!("{}/${{MY_TOKEN}}", first.base()), json!({}))}));
    let run = sb.list();
    assert_eq!(first.take()[0].target, "/FAKE-D");
    assert_eq!(other.take().len(), 0, "沒有標頭也不得跟隨到另一個來源");
    assert!(!run.stdout.contains("FAKE-D"), "{}", run.stdout);
}

#[test]
fn ac299_12_missing_variables_are_reported() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("EMPTY", "");
    let quiet = json!({"X-K": "${MODA_API_KEY}", "X-E": "${EMPTY}", "X-D": "${UNSET:-d}"});
    sb.user(json!({
        "lost": stdio("lost", &["${UNSET}"], json!({"K": "${UNSET_TOO}"})),
        "fine": stdio("fine", &["${UNSET:-d}", "${EMPTY}"], json!({})),
        "web": http(&remote.base(), quiet),
    }));
    let run = sb.list();
    let warnings: Vec<&str> = run.stdout.lines().filter(|l| l.contains(MISSING)).collect();
    assert_eq!(warnings.len(), 1, "{}", run.stdout);
    let file = sb.path("home/.claude.json").display().to_string();
    for part in ["lost", "UNSET, UNSET_TOO", &file] {
        assert!(warnings[0].contains(part), "缺 {part}：{}", warnings[0]);
    }
    let log = sb.path("debug.log").display().to_string();
    let (session, _) = sb.print(&["--debug-file", &log], &[]);
    assert!(!session.all().contains(MISSING), "會話只寫入 debug log：{}", session.all());
    let log = sb.read("debug.log");
    let line = log.lines().find(|l| l.contains(MISSING)).unwrap_or_else(|| panic!("debug log 沒有警告：{log}"));
    assert!(line.contains("lost") && line.contains(&file) && line.contains("UNSET, UNSET_TOO"), "{line}");
}
