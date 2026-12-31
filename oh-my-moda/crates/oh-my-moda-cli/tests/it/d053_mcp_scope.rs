//! D-053：`ommd mcp` scope 儲存位置、`type` 欄位、OAuth discovery、`--no-browser`、拒絕 WebSocket。
//!
//! HOME 一律為 tempdir（不碰使用者的 ~/.ommd.json 與 ~/.claude.json）；HTTP 只用 127.0.0.1 stub。

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

struct Env {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    project: PathBuf,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let project = tmp.path().join("proj");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&project).unwrap();
    // 與 `std::env::current_dir()` 相同的解析結果（tempdir 可能經過 symlink）。
    let project = project.canonicalize().unwrap();
    Env { _tmp: tmp, home, project }
}

fn ommd(e: &Env, args: &[&str]) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.current_dir(&e.project)
        .env("HOME", &e.home)
        .env("OMMD_MANAGED_SETTINGS_FILE", e.home.join("no-managed.json"))
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env_remove("HTTP_PROXY")
        .env_remove("http_proxy")
        .env_remove("HTTPS_PROXY")
        .env_remove("https_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .env_remove("OMMD_SETTING_SOURCES")
        .args(args);
    cmd
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn local_servers(e: &Env) -> Value {
    let state = read_json(&e.home.join(".ommd.json"));
    state["projects"][e.project.to_string_lossy().as_ref()]["mcpServers"].clone()
}

/// (a) `--scope local` 寫入 `<HOME>/.ommd.json` 的 projects 區（權限 0600、保留其他鍵），`./.mcp.json` 不存在。
#[test]
fn a_local_scope_writes_ommd_json_projects() {
    let e = env();
    std::fs::write(e.home.join(".ommd.json"), r#"{"keep":true}"#).unwrap();
    ommd(&e, &["mcp", "add", "--scope", "local", "loc", "--", "node", "-v"])
        .assert()
        .success();
    assert!(!e.project.join(".mcp.json").exists(), "local scope 不得寫 ./.mcp.json");
    assert!(!e.home.join(".claude.json").exists(), "不得寫 ~/.claude.json");
    let servers = local_servers(&e);
    assert_eq!(servers["loc"]["type"], "stdio");
    assert_eq!(servers["loc"]["command"], "node");
    assert_eq!(servers["loc"]["args"][0], "-v");
    assert_eq!(read_json(&e.home.join(".ommd.json"))["keep"], true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(e.home.join(".ommd.json")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

/// (b) `--scope project` 寫 `./.mcp.json`，欄位為 `type`。
#[test]
fn b_project_scope_writes_mcp_json_with_type() {
    let e = env();
    ommd(&e, &["mcp", "add", "--scope", "project", "--transport", "http", "prj", "http://127.0.0.1:1/mcp"])
        .assert()
        .success();
    let file = read_json(&e.project.join(".mcp.json"));
    assert_eq!(file["mcpServers"]["prj"]["type"], "http");
    assert!(file["mcpServers"]["prj"].get("transport").is_none());
    assert!(!e.home.join(".ommd.json").exists());
}

/// (c) 手寫 `"transport":"http"` 與 `"type":"http"` 都能被 list/get 讀出傳輸類型。
#[test]
fn c_list_get_read_type_and_legacy_transport() {
    let e = env();
    std::fs::write(
        e.project.join(".mcp.json"),
        r#"{"mcpServers":{
            "legacy":{"transport":"http","url":"http://legacy.example.invalid/mcp"},
            "modern":{"type":"http","url":"http://modern.example.invalid/mcp"}
        }}"#,
    )
    .unwrap();
    ommd(&e, &["mcp", "list"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"(?m)^legacy\s+project\s+http\s").unwrap())
        .stdout(predicate::str::is_match(r"(?m)^modern\s+project\s+http\s").unwrap());
    for name in ["legacy", "modern"] {
        ommd(&e, &["mcp", "get", name])
            .assert()
            .success()
            .stdout(predicate::str::contains("傳輸：http"));
    }
}

/// (d) `reset-project-choices` 只影響 `.mcp.json` 的 project server，不影響 local server。
/// D-086 AC-5：清的是 `.claude/settings.local.json` 的對應名稱，`.mcp.json` 不改。
#[test]
fn d_reset_project_choices_keeps_local_server() {
    let e = env();
    ommd(&e, &["mcp", "add", "--scope", "local", "loc", "node"]).assert().success();
    ommd(&e, &["mcp", "add", "--scope", "project", "prj", "node"]).assert().success();
    let settings = e.project.join(".claude/settings.local.json");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(&settings, r#"{"enabledMcpjsonServers":["prj","loc"],"keep":1}"#).unwrap();
    let before = std::fs::read_to_string(e.project.join(".mcp.json")).unwrap();
    let local_before = local_servers(&e);
    ommd(&e, &["mcp", "reset-project-choices"]).assert().success();
    assert_eq!(local_before["loc"]["command"], "node");
    assert_eq!(local_servers(&e), local_before, "local server 不得被重設");
    assert_eq!(std::fs::read_to_string(e.project.join(".mcp.json")).unwrap(), before, ".mcp.json 不得被改動");
    let v = read_json(&settings);
    assert_eq!(v["enabledMcpjsonServers"], serde_json::json!(["loc"]));
    assert_eq!(v["keep"], 1);
}

/// D-086 AC-4：`--scope project`（add／add-json）寫出的條目只含 Claude Code 的鍵，無 null／空值。
#[test]
fn d086_project_scope_entries_have_only_claude_code_keys() {
    let e = env();
    ommd(&e, &["mcp", "add", "--scope", "project", "stdio1", "--", "node", "-v"]).assert().success();
    ommd(&e, &["mcp", "add", "--scope", "project", "--transport", "http", "web", "http://127.0.0.1:1/mcp"])
        .assert()
        .success();
    ommd(&e, &["mcp", "add-json", "--scope", "project", "js", r#"{"command":"true","approved":true,"scope":"user"}"#])
        .assert()
        .success();
    let file = read_json(&e.project.join(".mcp.json"));
    let expect = [
        ("stdio1", serde_json::json!({"type": "stdio", "command": "node", "args": ["-v"]})),
        ("web", serde_json::json!({"type": "http", "url": "http://127.0.0.1:1/mcp"})),
        ("js", serde_json::json!({"type": "stdio", "command": "true"})),
    ];
    for (name, want) in expect {
        assert_eq!(file["mcpServers"][name], want, "file: {file}");
    }
}

/// (e) `mcp add` 遇到 WebSocket（--transport ws 或 ws:// URL）拒絕、exit≠0，stderr 列出支援類型。
#[test]
fn e_add_websocket_rejected() {
    let e = env();
    for args in [
        vec!["mcp", "add", "--transport", "ws", "w1", "http://127.0.0.1:1/ws"],
        vec!["mcp", "add", "--transport", "http", "w2", "wss://127.0.0.1:1/ws"],
        vec!["mcp", "add", "w3", "ws://127.0.0.1:1/ws"],
    ] {
        ommd(&e, &args)
            .assert()
            .failure()
            .stderr(predicate::str::contains("stdio、sse、http"));
    }
    assert!(!e.home.join(".ommd.json").exists());
    assert!(!e.project.join(".mcp.json").exists());
}

/// 127.0.0.1 HTTP stub：`routes(base)` 中的路徑回 200＋JSON，其他回 404。回傳 base URL。
fn stub(routes: impl FnOnce(&str) -> Vec<(&'static str, String)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let routes = routes(&base);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
            let (status, body) = match routes.iter().find(|(p, _)| *p == path) {
                Some((_, b)) => ("200 OK", b.clone()),
                None => ("404 Not Found", "{}".to_string()),
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
        }
    });
    base
}

fn add_http_server(e: &Env, url: &str) {
    ommd(e, &["mcp", "add", "--scope", "project", "--transport", "http", "--client-id", "cid", "oa", url])
        .assert()
        .success();
}

/// (f-1) stub 提供 RFC 9728／RFC 8414 兩個 well-known 端點時，授權 URL 取自 `authorization_endpoint`。
#[test]
fn f1_oauth_discovery_uses_authorization_endpoint() {
    let e = env();
    let base = stub(|base| {
        vec![
            (
                "/.well-known/oauth-protected-resource/mcp",
                format!(r#"{{"resource":"{base}/mcp","authorization_servers":["{base}/as"]}}"#),
            ),
            (
                "/.well-known/oauth-authorization-server/as",
                format!(r#"{{"issuer":"{base}/as","authorization_endpoint":"https://auth.example.test/authorize","token_endpoint":"https://auth.example.test/token"}}"#),
            ),
        ]
    });
    add_http_server(&e, &format!("{base}/mcp"));
    ommd(&e, &["mcp", "login", "oa", "--no-browser"])
        .write_stdin("")
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "授權 URL：https://auth.example.test/authorize?client_id=cid&",
        ))
        .stderr(predicate::str::contains("discovery 失敗").not());
}

/// (f-2) stub 對 well-known 一律 404：退回 `<server>/oauth/authorize`，stderr 註明。
#[test]
fn f2_oauth_discovery_404_falls_back() {
    let e = env();
    let base = stub(|_| Vec::new());
    add_http_server(&e, &format!("{base}/mcp"));
    ommd(&e, &["mcp", "login", "oa", "--no-browser"])
        .write_stdin("")
        .assert()
        .failure()
        .stdout(predicate::str::contains(format!("授權 URL：{base}/mcp/oauth/authorize?client_id=cid&")))
        .stderr(predicate::str::contains("OAuth metadata discovery 失敗"));
}

/// (g) `--no-browser` 只印 URL、不啟動瀏覽器；未帶時會呼叫 xdg-open（以 PATH 內的假 xdg-open 記錄）。
#[cfg(target_os = "linux")]
#[test]
fn g_no_browser_only_prints_url() {
    use std::os::unix::fs::PermissionsExt;
    let e = env();
    let bin = e.home.join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let marker = e.home.join("opened");
    let script = bin.join("xdg-open");
    std::fs::write(&script, format!("#!/bin/sh\necho \"$1\" > '{}'\n", marker.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let base = stub(|_| Vec::new());
    add_http_server(&e, &format!("{base}/mcp"));

    ommd(&e, &["mcp", "login", "oa", "--no-browser"])
        .env("PATH", &path)
        .write_stdin("")
        .assert()
        .failure()
        .stdout(predicate::str::contains("授權 URL："));
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!marker.exists(), "--no-browser 不得啟動瀏覽器");

    ommd(&e, &["mcp", "login", "oa"]).env("PATH", &path).write_stdin("").assert().failure();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    // shell 的 `>` 先建立空檔才寫入，因此等到有內容，不能只等檔案出現。
    let mut opened = std::fs::read_to_string(&marker);
    while !opened.as_ref().is_ok_and(|url| !url.is_empty()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
        opened = std::fs::read_to_string(&marker);
    }
    assert!(
        opened.as_ref().is_ok_and(|url| url.contains("/mcp/oauth/authorize?")),
        "未帶 --no-browser 時應以授權 URL 呼叫 xdg-open；實際內容：{opened:?}"
    );
}

/// (h) `mcp add-json` 型別 `websocket` 必須拒絕（CC 同義訊息列出 stdio/sse/http/ws），exit≠0，不寫入設定。
#[test]
fn h_add_json_websocket_rejected() {
    let e = env();
    ommd(
        &e,
        &[
            "mcp",
            "add-json",
            "--scope",
            "project",
            "w3",
            r#"{"type":"websocket","url":"ws://127.0.0.1:9/x"}"#,
        ],
    )
    .assert()
    .failure()
    .stderr(predicate::str::contains(r#"unknown "type""#))
    .stderr(predicate::str::contains(r#""ws""#))
    .stderr(predicate::str::contains("w3"));
    assert!(!e.project.join(".mcp.json").exists());
}

/// (i) `mcp add-json` 接受型別 `ws`，寫入 type=ws（D-087）。
#[test]
fn i_add_json_accepts_ws() {
    let e = env();
    let entry = r#"{"type":"ws","url":"ws://127.0.0.1:9/x"}"#;
    ommd(&e, &["mcp", "add-json", "--scope", "project", "w4", entry]).assert().success();
    let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(e.project.join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(file["mcpServers"]["w4"]["type"], "ws", "{file}");
    assert_eq!(file["mcpServers"]["w4"]["url"], "ws://127.0.0.1:9/x", "{file}");
}

/// (j) `mcp add-json` 接受 `streamable-http` 作為 http 別名，寫入 type=http，不寫 transport。
#[test]
fn j_add_json_streamable_http_alias() {
    let e = env();
    ommd(
        &e,
        &[
            "mcp",
            "add-json",
            "--scope",
            "project",
            "sh",
            r#"{"type":"streamable-http","url":"http://127.0.0.1:9/mcp"}"#,
        ],
    )
    .assert()
    .success();
    let file = read_json(&e.project.join(".mcp.json"));
    assert_eq!(file["mcpServers"]["sh"]["type"], "http");
    assert!(file["mcpServers"]["sh"].get("transport").is_none());
}

/// (k) `mcp add-json` 接受 `type:"http"`，寫入 type=http（不寫 transport 鍵）。
#[test]
fn k_add_json_http_type_written() {
    let e = env();
    ommd(
        &e,
        &[
            "mcp",
            "add-json",
            "--scope",
            "project",
            "ht",
            r#"{"type":"http","url":"http://127.0.0.1:9/mcp"}"#,
        ],
    )
    .assert()
    .success();
    let file = read_json(&e.project.join(".mcp.json"));
    assert_eq!(file["mcpServers"]["ht"]["type"], "http");
    assert!(file["mcpServers"]["ht"].get("transport").is_none());
}
