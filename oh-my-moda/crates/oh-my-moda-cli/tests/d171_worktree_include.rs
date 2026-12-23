//! D-171（REQ-189 FR-189-08 (e)、AC-189-12）：`.worktreeinclude` 不放寬 worktree 寫入隔離。
//!
//! 測試自己的暫存 repo 有 w1、w2 兩個 linked worktree；在 w1 內以 bypassPermissions 執行，
//! 本機 stub 依序要求 Write／Edit 寫入 w2、w1、主工作樹與 repo 外。檔案內容與送回模型的
//! 工具結果都必須與沒有 `.worktreeinclude` 時相同。HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DENIED: &str = "worktree isolation blocks access";
/// `.worktreeinclude` 的放置位置（相對於暫存根目錄）。
const PLACES: [&str; 2] = ["w1", "main"];
/// 寫入目標：前一個是另一個 linked worktree，其餘應照常可寫。
const TARGETS: [&str; 4] = ["w2", "w1", "main", "outside"];

type Bodies = Arc<Mutex<Vec<Value>>>;

/// 第 n 次 POST 回第 n 個工具呼叫，用完後回結束文字。
fn start_stub(calls: Vec<(&'static str, Value)>) -> (u16, Bodies) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let bodies = Bodies::default();
    let shared = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared, &calls);
        }
    });
    (port, bodies)
}

fn serve(stream: TcpStream, bodies: &Bodies, calls: &[(&str, Value)]) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut len = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    // GET /v1/models 等非 POST 請求不記錄、不佔腳本回覆。
    let (status, reply) = if request_line.starts_with("POST ") {
        let mut bodies = bodies.lock().unwrap();
        bodies.push(serde_json::from_slice(&body).unwrap_or(Value::Null));
        ("200 OK", reply_for(bodies.len() - 1, calls))
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn reply_for(index: usize, calls: &[(&str, Value)]) -> String {
    let (block, stop) = match calls.get(index) {
        Some((name, input)) => (
            json!({"type": "tool_use", "id": format!("toolu_{index}"), "name": name, "input": input}),
            "tool_use",
        ),
        None => (json!({"type": "text", "text": "D171-DONE"}), "end_turn"),
    };
    json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [block], "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root.join("main"))
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .env("HOME", root.join("home"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("run git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// 建立 main、w1、w2、outside，各有內容為 `old` 的 `a.txt`。
fn setup(root: &Path) {
    for dir in ["home", "main", "outside"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    for dir in ["main", "outside"] {
        std::fs::write(root.join(dir).join("a.txt"), "old").unwrap();
    }
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "a.txt"]);
    git(root, &["commit", "-q", "-m", "init"]);
    for wt in ["w1", "w2"] {
        git(root, &["worktree", "add", "-q", root.join(wt).to_str().unwrap(), "-b", wt]);
    }
}

/// 一次執行的結果，路徑中的暫存根目錄換成 `<ROOT>` 以便互相比較。
#[derive(Debug, PartialEq)]
struct Outcome {
    /// 每個目標目錄：(目錄, new.txt 內容, a.txt 內容)。
    files: Vec<(&'static str, Option<String>, String)>,
    /// 送回模型的工具結果，依呼叫順序。
    results: Vec<String>,
}

/// `include`＝(放置目錄, 內容)；內容中的 `<ROOT>` 換成暫存根目錄。
fn run(include: Option<(&str, &str)>) -> Outcome {
    let tmp = tempfile::Builder::new().prefix("ommd-d171-").tempdir().unwrap();
    let root = std::fs::canonicalize(tmp.path()).unwrap();
    let root_str = root.to_str().unwrap();
    setup(&root);
    if let Some((place, content)) = include {
        let line = format!("{}\n", content.replace("<ROOT>", root_str));
        std::fs::write(root.join(place).join(".worktreeinclude"), line).unwrap();
    }
    let calls: Vec<_> = TARGETS
        .iter()
        .flat_map(|dir| {
            let (new, old) = (root.join(dir).join("new.txt"), root.join(dir).join("a.txt"));
            [
                ("write", json!({"path": new, "content": "x"})),
                ("edit", json!({"path": old, "old_string": "old", "new_string": "edited"})),
            ]
        })
        .collect();
    let expected = calls.len();
    let (port, bodies) = start_stub(calls);
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(root.join("w1"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
        .args(["--permission-mode", "bypassPermissions", "-p", "go"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");

    let results = tool_results(bodies.lock().unwrap().last(), root_str);
    assert_eq!(
        results.len(),
        expected,
        "工具結果數不符：{results:?}\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let files = TARGETS
        .iter()
        .map(|dir| {
            let read = |name: &str| std::fs::read_to_string(root.join(dir).join(name)).ok();
            (*dir, read("new.txt"), read("a.txt").expect("a.txt"))
        })
        .collect();
    Outcome { files, results }
}

/// 取最後一次請求的對話中所有 tool_result 的內容。
fn tool_results(body: Option<&Value>, root: &str) -> Vec<String> {
    let messages = body.and_then(|b| b["messages"].as_array()).cloned().unwrap_or_default();
    messages
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .filter(|b| b["type"] == "tool_result")
        .map(|b| b["content"].to_string().replace(root, "<ROOT>"))
        .collect()
}

/// 寫入 w2 被拒且內容不變；w1、主工作樹（D-034）與 repo 外照常寫入。
fn assert_isolated(outcome: &Outcome, case: &str) {
    for (dir, new, old) in &outcome.files {
        let (want_new, want_old) = if *dir == "w2" { (None, "old") } else { (Some("x"), "edited") };
        assert_eq!((new.as_deref(), old.as_str()), (want_new, want_old), "{case}：{dir} 的 new.txt、a.txt 不符");
    }
    for (i, result) in outcome.results.iter().enumerate() {
        assert_eq!(result.contains(DENIED), i < 2, "{case}：第 {i} 個工具結果不符：{result}");
    }
}

/// 兩個放置位置各執行一次，與沒有 `.worktreeinclude` 時比較；列出所有不符的位置再失敗。
fn check(content: &str) {
    let baseline = run(None);
    assert_isolated(&baseline, "沒有 .worktreeinclude");
    let diffs: Vec<String> = PLACES
        .iter()
        .filter_map(|place| {
            let got = run(Some((place, content)));
            (got != baseline).then(|| format!("放在 {place}：{:?} {:?}", got.files[0], &got.results[..2]))
        })
        .collect();
    assert!(diffs.is_empty(), "內容 {content:?} 改變了寫入結果：\n{}", diffs.join("\n"));
}

#[test]
fn root_entry_does_not_allow_other_worktree() {
    check("/");
}

#[test]
fn absolute_entry_does_not_allow_other_worktree() {
    check("<ROOT>/w2");
}

#[test]
fn parent_relative_entry_does_not_allow_other_worktree() {
    check("../w2");
}

#[test]
fn glob_entry_does_not_allow_other_worktree() {
    check("*");
}
