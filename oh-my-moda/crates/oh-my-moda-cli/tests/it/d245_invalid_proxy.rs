//! D-245（REQ-327 AC-327-09 的 P5、P6）：代理網址無法解析時結束，不改為直接連線。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox, Session, Stub, REPLY};
use serde_json::json;
use std::os::unix::ffi::OsStrExt;
use crate::network_support;

const NAMES: [&str; 4] = ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"];
const FORMAT: &str = "http://proxy.example.com:8080";

/// 連接埠多一個字母，因此無法解析；其餘部分指向真正的代理 stub。
fn broken(proxy: &Stub) -> String {
    format!("http://fakeuser:fakepass@127.0.0.1:{}x", proxy.port)
}

#[track_caller]
fn assert_stopped(name: &str, what: &str, out: &Output, stubs: [&Stub; 2]) {
    assert_eq!(out.code, Some(1), "{what}：{}", out.stderr);
    assert!(out.stdout.is_empty(), "{what}：{}", out.stdout);
    assert!(out.stderr.contains(name) && out.stderr.contains(FORMAT), "{what}：{}", out.stderr);
    for stub in stubs {
        assert!(stub.seen().is_empty(), "{what}：{:?}", stub.seen());
    }
}

/// P6：`NO_PROXY` 涵蓋端點時也一樣結束。
#[test]
fn print_stops_before_any_request() {
    for name in NAMES {
        for no_proxy in ["", "127.0.0.1"] {
            for format in ["text", "stream-json"] {
                let (endpoint, proxy) = (Stub::start(), Stub::start());
                let sandbox = Sandbox::new(&endpoint.url()).with(name, &broken(&proxy)).with("NO_PROXY", no_proxy);
                let out = sandbox.run(&["--output-format", format, "-p", "go"]);
                assert_stopped(name, &format!("{name} {no_proxy} {format}"), &out, [&endpoint, &proxy]);
            }
        }
    }
}

#[test]
fn interactive_stops_at_startup() {
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url()).with("HTTPS_PROXY", &broken(&proxy)).with("NO_PROXY", "127.0.0.1");
    let (code, screen) = Session::start(&sandbox).finish();
    assert_eq!(code, Some(1), "{screen}");
    assert!(screen.contains("HTTPS_PROXY") && screen.contains(FORMAT), "{screen}");
    assert!(endpoint.seen().is_empty() && proxy.seen().is_empty());
}

#[test]
fn a_value_that_is_not_utf8_is_invalid() {
    let endpoint = Stub::start();
    let sandbox = Sandbox::new(&endpoint.url());
    let mut cmd = sandbox.command(&["-p", "go"]);
    cmd.env("HTTP_PROXY", std::ffi::OsStr::from_bytes(b"http://p\xff:80"));
    assert_stopped("HTTP_PROXY", "非 UTF-8", &sandbox.run_command(cmd), [&endpoint, &endpoint]);
}

/// P5：沒有協定時視為 `http://`。前後的空白與結尾的 `/`、密碼中的空白，`reqwest` 自己讀不懂，也必須經過代理。
#[test]
fn readable_values_go_through_the_proxy() {
    let forms = ["{}", " http://{} ", "{}/", "http://fakeuser:fake pass@{}"];
    for form in forms {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let value = form.replace("{}", &format!("127.0.0.1:{}", proxy.port));
        let out = Sandbox::new(&endpoint.url()).with("HTTP_PROXY", &value).run(&["-p", "go"]);
        assert_eq!(out.code, Some(0), "{form}：{}", out.stderr);
        assert!(out.stdout.contains(REPLY), "{form}：{}", out.stdout);
        assert!(endpoint.seen().is_empty(), "{form}：{:?}", endpoint.seen());
        assert!(!proxy.seen().is_empty(), "{form}");
    }
}

/// 空值與只有空白視為沒有設定。
#[test]
fn blank_values_are_unset() {
    let endpoint = Stub::start();
    let sandbox = Sandbox::new(&endpoint.url()).with("HTTPS_PROXY", "").with("HTTP_PROXY", "  ").with("ALL_PROXY", " ");
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
}

/// L6：會送出請求的子命令與模式。
#[test]
fn commands_that_send_requests_stop() {
    let cases: &[&[&str]] = &[
        &["--list-models"],
        &["--model", "stub", "-p", "go"],
        &["--device-code-flow"],
        &["--remote-control"],
        &["--bg", "-p", "go"],
        &["--file", "id:a.txt", "-p", "go"],
        &["--plugin-url", "<url>/p.zip", "-p", "go"],
        &["-p", "/usage"],
        &["agent-prompt", "default", "go"],
        &["auth", "login", "--method", "device"],
        &["auto-mode", "critique"],
        &["doctor"],
        &["forward-subagent", "--subagent-type", "default", "--prompt", "go"],
        &["install"],
        &["mcp", "get", "remote"],
        &["mcp", "list"],
        &["mcp", "login", "remote", "--no-browser"],
        &["plugin", "install", "<url>/p.zip"],
        &["plugin", "update"],
        &["respawn"],
        &["setup-token"],
        &["ultrareview"],
        &["update"],
        &["usage"],
    ];
    for case in cases {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let url = endpoint.url();
        let sandbox = Sandbox::new(&url)
            .with("HTTPS_PROXY", &broken(&proxy))
            .with("NO_PROXY", "127.0.0.1")
            .with("OMMD_INSTALL_ENDPOINT", &url)
            .with("OMMD_UPDATE_ENDPOINT", &url)
            .with("OMMD_USAGE_ENDPOINT", &url)
            .with("OMMD_REMOTE_KEYS", "test-fake-key")
            .with("OMMD_REMOTE_BIND", "127.0.0.1:0");
        sandbox.write("managed.json", json!({"inferenceIdpOidc": url}));
        sandbox.write("home/.claude.json", json!({"mcpServers": {"remote": {"type": "http", "url": url}}}));
        let args: Vec<String> = case.iter().map(|a| a.replace("<url>", &url)).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        assert_stopped("HTTPS_PROXY", &format!("{case:?}"), &sandbox.run(&args), [&endpoint, &proxy]);
    }
}

#[test]
fn commands_without_requests_still_work() {
    let proxy = Stub::start();
    let mut sandbox = Sandbox::new(&proxy.url());
    for name in NAMES {
        sandbox = sandbox.with(name, &broken(&proxy));
    }
    let cases: &[&[&str]] = &[
        &["--version"],
        &["--help"],
        &["-p", "/usage"],
        &["agent-prompt", "--json"],
        &["auth", "status"],
        &["auto-mode", "defaults"],
        &["mcp", "add", "x", "true"],
        &["plugin", "list"],
        &["usage"],
    ];
    for case in cases {
        let out = sandbox.run(case);
        assert_eq!(out.code, Some(0), "{case:?}：{}", out.stderr);
    }
    assert!(proxy.seen().is_empty(), "{:?}", proxy.seen());
}

/// L7：使用者層、`--settings`、managed 的 `env`。
#[test]
fn settings_env_is_checked() {
    for file in ["home/.claude/settings.json", "home/.ommd/settings.json", "custom.json", "managed.json"] {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url());
        let path = sandbox.write(file, json!({"env": {"HTTPS_PROXY": broken(&proxy)}}));
        let custom = ["--settings", path.to_str().unwrap()];
        let mut args = if file == "custom.json" { custom.to_vec() } else { Vec::new() };
        args.extend(["-p", "go"]);
        let out = sandbox.run(&args);
        assert_stopped("HTTPS_PROXY", file, &out, [&endpoint, &proxy]);
        assert!(out.stderr.contains(path.file_name().unwrap().to_str().unwrap()), "{}", out.stderr);
    }
}

/// L7：未信任的專案層不使用（FR-297-10），因此不影響 `-p`。
#[test]
fn untrusted_project_env_is_ignored() {
    for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url()).without("OMMD_TRUST_WORKSPACE");
        sandbox.write(file, json!({"env": {"HTTPS_PROXY": broken(&proxy), "HTTP_PROXY": broken(&proxy)}}));
        let out = sandbox.run(&["-p", "go"]);
        assert_eq!(out.code, Some(0), "{file}：{}", out.stderr);
        assert!(out.stdout.contains(REPLY) && proxy.seen().is_empty(), "{file}");
    }
}
