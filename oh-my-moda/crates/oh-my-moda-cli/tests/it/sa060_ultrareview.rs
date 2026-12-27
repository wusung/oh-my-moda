//! SA-060／REQ-060：`ommd ultrareview` 黑箱測試（實際執行 ommd 執行檔）。
//! 模型請求全部送到本機假端點（127.0.0.1），記錄每個請求的代理種類。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const FINDING: &str = r#"[{"file":"src/a.rs","line":2,"summary":"off-by-one in loop","suggestion":"use < instead of <=","tags":[]}]"#;

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

fn kind(body: &str) -> &'static str {
    if body.contains("You are verifying") {
        "verify"
    } else if body.contains("correctness bugs introduced") {
        "correctness"
    } else if body.contains("security bugs introduced") {
        "security"
    } else if body.contains("repository conventions") {
        "conventions"
    } else if body.contains("missing tests for the changed behaviour") {
        "regression"
    } else {
        "other"
    }
}

/// 假 moda 端點（Anthropic Messages 格式）：correctness 回 1 筆 finding、其他審查代理回 []，驗證回 [1]。
fn start_mock(log: Arc<Mutex<Vec<String>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { break };
            let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            while let Ok(n) = s.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(p) = find(&buf, b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..p]).to_lowercase();
                    let cl: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    if buf.len() >= p + 4 + cl {
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = s.flush();
                continue;
            }
            let body = String::from_utf8_lossy(&buf).to_string();
            let k = kind(&body);
            log.lock().unwrap().push(k.to_string());
            let text = match k {
                "verify" => "[1]",
                "correctness" => FINDING,
                _ => "[]",
            };
            let payload = serde_json::json!({"id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
                "content": [{"type": "text", "text": text}], "stop_reason": "end_turn",
                "usage": {"input_tokens": 1, "output_tokens": 1}})
            .to_string();
            let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{payload}", payload.len());
            let _ = s.write_all(resp.as_bytes());
        }
    });
    port
}

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git").current_dir(dir).args(args).status().unwrap().success(), "git {args:?}");
}

/// main 有 1 個 commit；feature 分支加 1 個含 bug 的 commit。
fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    git(p, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(p, &["config", k, v]);
    }
    std::fs::create_dir_all(p.join("src")).unwrap();
    std::fs::write(p.join("src/a.rs"), "fn a() {}\n").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-qm", "base"]);
    git(p, &["checkout", "-qb", "feature"]);
    std::fs::write(p.join("src/a.rs"), "fn a() {}\nfor i in 0..=n {}\n").unwrap();
    git(p, &["commit", "-qam", "bug"]);
    d
}

fn ommd(dir: &Path, home: &Path, port: u16, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(dir)
        .args(args)
        .env("HOME", home)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MODEL")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(o: &Output) -> (String, String) {
    (String::from_utf8_lossy(&o.stdout).into(), String::from_utf8_lossy(&o.stderr).into())
}

// AC-060-01、AC-060-02、AC-060-11：子命令註冊、專屬 --help、未知選項點名。
#[test]
fn ac01_02_11_cli_surface() {
    let (d, home) = (repo(), tempfile::tempdir().unwrap());
    let (out, _) = text(&ommd(d.path(), home.path(), 1, &["--help"]));
    assert!(out.contains("ultrareview"), "{out}");
    let o = ommd(d.path(), home.path(), 1, &["help", "ultrareview"]);
    let (out, err) = text(&o);
    assert!(o.status.success() && !err.contains("unrecognized subcommand"), "{err}");
    assert!(out.contains("ommd ultrareview [target] [options]"), "{out}");
    let (out, _) = text(&ommd(d.path(), home.path(), 1, &["ultrareview", "--help"]));
    for opt in ["[target]", "--json", "--post", "--no-post", "--timeout", "--trust-workspace"] {
        assert!(out.contains(opt), "{opt}: {out}");
    }
    assert!(!out.contains("Usage: ommd [OPTIONS] [PROMPT]"), "{out}");
    let o = ommd(d.path(), home.path(), 1, &["ultrareview", "--postt"]);
    assert!(!o.status.success() && text(&o).1.contains("--postt"), "{:?}", text(&o));
}

// AC-060-03：無 target 審查目前分支：4 個審查請求後 1 個驗證請求，印出編號 findings，結束碼 0。
#[test]
fn ac03_end_to_end_four_plus_one() {
    let (d, home, log) = (repo(), tempfile::tempdir().unwrap(), Arc::new(Mutex::new(Vec::new())));
    let port = start_mock(log.clone());
    let o = ommd(d.path(), home.path(), port, &["ultrareview", "--trust-workspace"]);
    let (out, err) = text(&o);
    assert!(o.status.success(), "{out}\n{err}");
    assert!(out.contains("1. src/a.rs:2 — off-by-one in loop") && out.contains("Suggested fix: use < instead of <="), "{out}");
    let log = log.lock().unwrap().clone();
    let mut reviewers = log[..4].to_vec();
    reviewers.sort();
    assert_eq!(reviewers, ["conventions", "correctness", "regression", "security"], "{log:?}");
    assert_eq!(&log[4..], ["verify"], "{log:?}");
}

// AC-060-07：--json 的 stdout 只含可解析的 JSON。
#[test]
fn ac07_json_stdout_only() {
    let (d, home, log) = (repo(), tempfile::tempdir().unwrap(), Arc::new(Mutex::new(Vec::new())));
    let port = start_mock(log);
    let o = ommd(d.path(), home.path(), port, &["ultrareview", "--json", "--trust-workspace"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).expect("stdout is JSON");
    assert_eq!(v["findings"][0]["file"], "src/a.rs");
    assert_eq!(v["findings"][0]["line"], 2);
}

// AC-060-05（錯誤分支）、AC-060-08（非 PR 加 --post）、AC-060-10（未信任＋非 TTY）：明確報錯、非零結束、不卡住。
#[test]
fn errors_are_explicit_and_nonzero() {
    let (d, home, log) = (repo(), tempfile::tempdir().unwrap(), Arc::new(Mutex::new(Vec::new())));
    let port = start_mock(log.clone());
    let cases: [(&[&str], &str); 3] = [
        (&["ultrareview", "no-such-branch", "--trust-workspace"], "no-such-branch"),
        (&["ultrareview", "main", "--post"], "--post only works with a PR number"),
        (&["ultrareview"], "--trust-workspace"),
    ];
    for (args, needle) in cases {
        let o = ommd(d.path(), home.path(), port, args);
        let (out, err) = text(&o);
        assert!(!o.status.success() && err.contains(needle), "{args:?}: {out}\n{err}");
        assert!(!out.contains("1. "), "{args:?}: {out}");
    }
    assert!(log.lock().unwrap().is_empty(), "no model request on errors");
}
