//! SA-341（REQ-305 FR-305-01～15）端到端驗收：HTTP hook。
//!
//! 模型、hook 服務與 proxy 都是 127.0.0.1 stub；位址、名稱解析與 TLS 的細項在 hooks crate 的 `http/` 測試。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[path = "sa341_http_hook/stub.rs"]
mod stub;

use harness::Env;
use serde_json::{Value, json};
use std::time::Duration;
use stub::{Outcome, Stub, blocking, pre_tool, respond, run};

fn http(url: &str) -> Value {
    json!({"type": "http", "url": url, "timeout": 10})
}

fn deny(reason: &str) -> String {
    json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason}}).to_string()
}

fn run_handler(handler: Value, vars: &[(&str, &str)]) -> Outcome {
    let env = Env::new();
    env.user(&pre_tool(handler));
    run(&env, vars)
}

/// AC-305-01：空內容與 204 → 執行；請求內容與標頭正確，沒有「不支援」警告。
#[test]
fn empty_reply_allows_and_request_matches_command_hook() {
    for status in [200, 204] {
        let hook = Stub::fixed(status, "");
        let got = run_handler(http(&hook.url()), &[]);
        assert!(got.ran, "{status}: {}", got.stderr);
        assert!(!got.stderr.contains("not supported by ommd"), "{}", got.stderr);
        let requests = hook.requests();
        assert_eq!(requests.len(), 1, "{status}");
        let r = &requests[0];
        assert_eq!(r.line(), "POST /hook HTTP/1.1");
        assert_eq!(r.header("content-type"), Some("application/json"));
        assert!(r.header("user-agent").unwrap().starts_with("ommd/"), "{}", r.head);
        assert_eq!(r.header("accept-encoding"), None);
        let body = r.json();
        assert_eq!(body["hook_event_name"], "PreToolUse");
        assert_eq!(body["tool_name"], "Bash");
        assert!(body["tool_input"]["command"].as_str().unwrap().starts_with("touch "), "{body}");
        assert!(body["session_id"].is_string() && body["cwd"].is_string(), "{body}");
    }
}

/// AC-305-02：deny 擋下工具；Stop 的 block 把理由交給模型並繼續。
#[test]
fn deny_and_stop_block_are_applied() {
    let hook = Stub::fixed(200, deny("SA341 no"));
    let got = run_handler(http(&hook.url()), &[]);
    assert!(!got.ran && got.stdout.contains("SA341 no"), "{}", got.stdout);

    let hook = Stub::start(|n, _, s| {
        respond(s, 200, if n == 1 { r#"{"decision":"block","reason":"SA341 keep going"}"# } else { "" });
    });
    let env = Env::new();
    env.user(&json!({"hooks": {"Stop": [{"hooks": [http(&hook.url())]}]}}));
    let got = run(&env, &[]);
    assert_eq!(hook.requests().len(), 2, "{}", got.stderr);
    assert!(got.stdout.contains("reply-3"), "擋下後要再跑一回合：{}", got.stdout);
}

/// AC-305-03：每種失敗預設放行；`"block"` 時不執行，訊息含網址與細節。
#[test]
fn failures_continue_by_default_and_block_on_request() {
    let target = Stub::fixed(200, "");
    let location = target.url();
    let redirect = move |_: usize, _: &stub::Request, s: &mut std::net::TcpStream| {
        use std::io::Write;
        let _ = write!(s, "HTTP/1.1 307 X\r\nlocation: {location}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
    };
    let refused = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let slow = Stub::start(|_, _, _| std::thread::sleep(Duration::from_secs(8)));
    let cases = [
        (Stub::fixed(200, "plain text").url(), "HTTP hook must return JSON, but got non-JSON response body: plain text"),
        (Stub::fixed(200, "[1]").url(), "HTTP hook must return JSON, but got non-JSON response body: [1]"),
        (Stub::fixed(200, r#"{"hookSpecificOutput":{"permissionDecision":"maybe"}}"#).url(), "Hook JSON output validation failed"),
        (Stub::fixed(500, deny("not used")).url(), "HTTP 500 from http://127.0.0.1:"),
        (Stub::start(redirect).url(), "HTTP 307 from http://127.0.0.1:"),
        (format!("http://127.0.0.1:{refused}/hook"), "connect ECONNREFUSED 127.0.0.1:"),
        (slow.url(), "timed out"),
    ];
    std::thread::scope(|scope| {
        for (url, detail) in &cases {
            scope.spawn(move || {
                let mut handler = http(url);
                if *detail == "timed out" {
                    handler["timeout"] = json!(1);
                }
                let got = run_handler(handler.clone(), &[]);
                assert!(got.ran, "{detail}: {}", got.stderr);
                let got = run_handler(blocking(handler), &[]);
                assert!(!got.ran, "{detail}: {}", got.stderr);
                assert!(got.stdout.contains(&format!("PreToolUse:Bash hook error: [{url}]: ")), "{detail}: {}", got.stdout);
                assert!(got.stdout.contains(detail), "{detail}: {}", got.stdout);
                assert!(!got.stdout.contains("not used"), "{}", got.stdout);
            });
        }
    });
    assert!(target.requests().is_empty(), "不得跟隨轉址");
}

/// AC-305-04：只展開兩份清單都允許的變數；CRLF 不能插入標頭。
#[test]
fn headers_expand_only_allowed_variables() {
    let vars = [("MY_TOKEN", "SA341-MARK\r\nX-Injected: 1"), ("OTHER", "SA341-OTHER")];
    for (limit, want) in [(None, "Bearer SA341-MARKX-Injected: 1"), (Some(json!(["OTHER"])), "Bearer")] {
        let hook = Stub::fixed(200, "");
        let mut handler = http(&hook.url());
        handler["headers"] = json!({"Authorization": "Bearer $MY_TOKEN", "X-Other": "${OTHER}"});
        handler["allowedEnvVars"] = json!(["MY_TOKEN"]);
        let mut settings = pre_tool(handler);
        if let Some(limit) = limit {
            settings["httpHookAllowedEnvVars"] = limit;
        }
        let env = Env::new();
        env.user(&settings);
        let got = run(&env, &vars);
        let requests = hook.requests();
        assert_eq!(requests.len(), 1, "{}", got.stderr);
        assert_eq!(requests[0].header("authorization"), Some(want));
        assert_eq!(requests[0].header("x-other"), Some(""));
        assert_eq!(requests[0].header("x-injected"), None);
        assert!(!got.leaks("SA341-MARK") && !got.leaks("SA341-OTHER"), "{}", got.stderr);
    }
}

/// AC-305-05：憑證變數即使列在 `allowedEnvVars` 也不展開，並警告名稱。
#[test]
fn credentials_are_never_expanded() {
    let hook = Stub::fixed(200, "");
    let mut handler = http(&hook.url());
    handler["headers"] = json!({"X-A": "a$ANTHROPIC_AUTH_TOKEN", "X-B": "b${OMMD_AUTH_TOKEN}"});
    handler["allowedEnvVars"] = json!(["ANTHROPIC_AUTH_TOKEN", "OMMD_AUTH_TOKEN"]);
    let got = run_handler(handler, &[("ANTHROPIC_AUTH_TOKEN", "SA341-SECRET")]);
    let requests = hook.requests();
    assert_eq!(requests.len(), 1, "{}", got.stderr);
    assert_eq!((requests[0].header("x-a"), requests[0].header("x-b")), (Some("a"), Some("b")));
    for name in ["ANTHROPIC_AUTH_TOKEN", "OMMD_AUTH_TOKEN"] {
        assert_eq!(got.stderr.lines().filter(|l| l.contains("warning") && l.contains(name)).count(), 1, "{}", got.stderr);
    }
    assert!(!got.leaks("SA341-SECRET") && !got.leaks("test-fake-token"), "{}", got.stderr);
}

/// AC-305-06：不符白名單時不送出請求；各層的清單合併。
#[test]
fn url_allowlist_is_enforced_and_merged_across_layers() {
    for list in [json!(["https://hooks.example.invalid/*"]), json!([])] {
        let hook = Stub::fixed(200, "");
        for block in [false, true] {
            let handler = if block { blocking(http(&hook.url())) } else { http(&hook.url()) };
            let mut settings = pre_tool(handler);
            settings["allowedHttpHookUrls"] = list.clone();
            let env = Env::new();
            env.user(&settings);
            let got = run(&env, &[]);
            assert_eq!(got.ran, !block, "{list}: {}", got.stderr);
            assert_eq!(got.stdout.contains("allowedHttpHookUrls"), block, "{list}: {}", got.stdout);
        }
        assert!(hook.requests().is_empty(), "{list}");
    }
    let hook = Stub::fixed(200, "");
    let env = Env::new();
    let mut settings = pre_tool(http(&hook.url()));
    settings["allowedHttpHookUrls"] = json!(["https://hooks.example.invalid/*"]);
    env.user(&settings);
    env.project(&json!({"allowedHttpHookUrls": ["http://127.0.0.1:*"]}));
    run(&env, &[]);
    assert_eq!(hook.requests().len(), 1);
}

/// AC-305-07：連結本機位址立即擋下；`localhost` 正常。
#[test]
fn link_local_is_blocked_and_localhost_works() {
    let got = run_handler(blocking(http("http://169.254.1.1/")), &[]);
    assert!(!got.ran && got.stdout.contains("169.254.1.1 is a link-local, cloud metadata or reserved address"), "{}", got.stdout);

    let hook = Stub::fixed(200, "");
    let got = run_handler(blocking(http(&hook.url().replace("127.0.0.1", "localhost"))), &[]);
    assert!(got.ran, "{}", got.stdout);
    assert_eq!(hook.requests().len(), 1);
}

/// AC-305-08：相同 handler 只送一次；空的 `url` 不載入並警告，同檔 `permissions` 不套用。
#[test]
fn duplicates_run_once_and_invalid_url_is_dropped() {
    let hook = Stub::fixed(200, "");
    let env = Env::new();
    let same = http(&hook.url());
    let mut other = same.clone();
    other["timeout"] = json!(11);
    env.user(&json!({"hooks": {"PreToolUse": [
        {"matcher": "Bash", "hooks": [same, same]},
        {"matcher": "*", "hooks": [same, other]}
    ]}}));
    let got = run(&env, &[]);
    assert_eq!(hook.requests().len(), 2, "欄位不同的 handler 另算一個：{}", got.stderr);

    let got = run_handler(blocking(http("")), &[]);
    let line = got.stderr.lines().find(|l| l.contains("Invalid http hook")).unwrap_or_default();
    assert!(line.contains("settings.json") && line.contains("hooks.PreToolUse.0.hooks.0.url"), "{}", got.stderr);
    assert!(got.ran, "沒有載入的 hook 不擋工具：{}", got.stdout);
}

/// AC-305-10：連結本機位址不送到 proxy；名稱以 CONNECT 交給 proxy；loopback 直接連線。
#[test]
fn proxy_is_used_for_names_only() {
    let proxied = |url: &str, no_proxy: &str, https: bool| {
        let proxy = Stub::proxy(true);
        let address = format!("http://127.0.0.1:{}", proxy.port);
        let mut vars = vec![("HTTP_PROXY", address.as_str()), ("NO_PROXY", no_proxy)];
        if https {
            vars.push(("HTTPS_PROXY", address.as_str()));
        }
        (run_handler(blocking(http(url)), &vars), proxy.non_model_lines())
    };
    for (url, no_proxy) in [
        ("http://169.254.1.1/", ""),
        ("https://169.254.1.1/", ""),
        ("http://[fe80::1]/", ""),
        ("http://169.254.1.1/", "169.254.1.1"),
    ] {
        let (got, lines) = proxied(url, no_proxy, true);
        assert!(!got.ran && got.stdout.contains("is a link-local"), "{url}: {}", got.stdout);
        assert!(lines.is_empty(), "{url}: {lines:?}");
    }
    let (got, lines) = proxied("http://sa-hook.invalid/x", "", true);
    assert!(got.ran, "{}", got.stdout);
    assert_eq!(lines, ["CONNECT sa-hook.invalid:80 HTTP/1.1", "POST /x HTTP/1.1"]);
    for https in [true, false] {
        // stub 不會 TLS，因此 hook 失敗；重點是 CONNECT 有送到。
        let (got, lines) = proxied("https://sa-hook.invalid/", "", https);
        assert!(!got.ran, "{}", got.stdout);
        assert_eq!(lines.first().map(String::as_str), Some("CONNECT sa-hook.invalid:443 HTTP/1.1"), "{}", got.stdout);
    }
    let hook = Stub::fixed(200, "");
    for url in [hook.url(), hook.url().replace("127.0.0.1", "localhost")] {
        let (got, lines) = proxied(&url, "", true);
        assert!(got.ran && lines.is_empty(), "{url}: {lines:?} {}", got.stdout);
    }
    assert_eq!(hook.requests().len(), 2);
}

/// AC-305-10：proxy 拒絕或無法連線 → hook 失敗，不改為直接連線；proxy 帳密不外洩。
#[test]
fn refusing_proxy_fails_without_leaking_credentials() {
    let proxy = Stub::proxy(false);
    let url = format!("http://SA341-USER:SA341-PASS@127.0.0.1:{}", proxy.port);
    let got = run_handler(blocking(http("http://sa-hook.invalid/")), &[("HTTP_PROXY", &url)]);
    assert!(!got.ran && got.stdout.contains("proxy refused the connection"), "{}", got.stdout);
    let connect = proxy.requests().into_iter().find(|r| r.line().starts_with("CONNECT")).unwrap();
    assert!(connect.header("proxy-authorization").unwrap().starts_with("Basic "), "{}", connect.head);
    assert!(!got.leaks("SA341-USER") && !got.leaks("SA341-PASS"), "{}", got.stderr);
}

/// 做法 11：成功、失敗、逾時、被擋四種情況都搜尋不到標頭值、變數、網址帳密與查詢字串，即使伺服器原樣送回。
#[test]
fn secrets_never_reach_output_or_transcript() {
    let echo = |status: u16| {
        Stub::start(move |_, r, s| {
            let seen = format!("{} {}", r.line(), r.head.replace(['\r', '\n'], " "));
            respond(s, status, &if status == 200 { deny(&seen) } else { seen });
        })
    };
    let plain = Stub::start(|_, r, s| respond(s, 200, &r.head));
    let slow = Stub::start(|_, _, _| std::thread::sleep(Duration::from_secs(8)));
    let cases = [
        ("deny", echo(200), false),
        ("status", echo(500), false),
        ("non-json", plain, false),
        ("timeout", slow, false),
        ("blocked", Stub::fixed(200, ""), true),
    ];
    for (name, hook, blocked) in cases {
        let url = hook.url().replace("http://", "http://SA341MARK-user:SA341MARK-pass@") + "?key=SA341MARK-query";
        let mut handler = blocking(http(&url));
        handler["timeout"] = json!(2);
        handler["headers"] = json!({"Authorization": "Bearer $MY_TOKEN", "X-Static": "SA341MARK-static"});
        handler["allowedEnvVars"] = json!(["MY_TOKEN"]);
        let mut settings = pre_tool(handler);
        if blocked {
            settings["allowedHttpHookUrls"] = json!([]);
        }
        let env = Env::new();
        env.user(&settings);
        let got = run(&env, &[("MY_TOKEN", "SA341MARK-token")]);
        assert!(!got.ran, "{name}: {}", got.stdout);
        assert!(got.files.contains("[hooks]"), "{name}: 要有 debug log 才算檢查過");
        assert_eq!(hook.requests().is_empty(), blocked, "{name}");
        for (place, text) in [("stdout", &got.stdout), ("stderr", &got.stderr), ("files", &got.files)] {
            assert!(!text.contains("SA341MARK"), "{name}/{place}: {text}");
        }
    }
}

/// AC-305-11：Stop 的 `mcp_tool` 設 `"block"` → 警告照印但不宣稱會擋下，回合照常結束。
#[test]
fn unsupported_stop_hook_with_block_does_not_claim_to_block() {
    let env = Env::new();
    let handler = json!({"type": "mcp_tool", "server": "s", "tool": "t", "onFailure": "block"});
    let path = env.user(&json!({"hooks": {"Stop": [{"hooks": [handler]}]}}));
    let got = run(&env, &[]);
    let want = format!("warning: {path}: hooks.Stop: \"mcp_tool\" hooks are not supported by ommd and will not run (1 hook(s)).");
    assert_eq!(got.stderr.lines().filter(|l| l.contains("not supported by ommd")).collect::<Vec<_>>(), [want]);
    assert!(!got.stderr.contains("Matching actions are blocked"), "{}", got.stderr);
    assert!(got.ran && got.stdout.contains("reply-2") && !got.stdout.contains("reply-3"), "{}", got.stdout);
}
