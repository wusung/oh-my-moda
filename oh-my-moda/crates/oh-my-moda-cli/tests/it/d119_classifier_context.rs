//! D-119：分類器 prompt 含近期對話脈絡與 autoMode 規則；稽核行只走 debug sink。
//!
//! 驗收（AC）：
//! - 分類器請求含使用者最近一則訊息與自訂 soft_deny 規則文字，不含 `$defaults`；假機密不出現。
//! - 沒開 debug：stdout、stderr 都沒有 `classifier_request_`；`--debug-file` 時檔案有這些行。
//! - 分類器失敗 → 工具沒有執行，使用者仍看得到失敗訊息。
//! - `hard_deny` 與 `allow` 同時設定 → 兩類文字與優先順序說明都在請求中。
//!
//! 本機 stub 先要求執行一個 bash 命令，再依腳本回覆分類器請求；以命令要建立的檔案是否存在
//! 判定有沒有執行。HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const DONE: &str = "D119-DONE";

#[derive(Clone)]
enum Reply {
    Message { content: Value, stop: &'static str },
}

fn text(t: &str) -> Reply {
    Reply::Message {
        content: json!([{"type": "text", "text": t}]),
        stop: "end_turn",
    }
}

#[derive(Default)]
struct Seen {
    classifier: Vec<Value>,
    main: Vec<Value>,
}

type Shared = Arc<Mutex<Seen>>;

fn start_stub(command: String, replies: Vec<Reply>) -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::new(Mutex::new(Seen::default()));
    let shared = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared, &command, &replies);
        }
    });
    (port, seen)
}

fn serve(stream: TcpStream, seen: &Shared, command: &str, replies: &[Reply]) {
    let _ = stream.set_read_timeout(Some(STEP));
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
    let (status, reply) = if request_line.starts_with("POST ") {
        reply_for(serde_json::from_slice(&body).expect("json body"), seen, command, replies)
    } else {
        ("404 Not Found", json!({}))
    };
    let reply = reply.to_string();
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn reply_for(body: Value, seen: &Shared, command: &str, replies: &[Reply]) -> (&'static str, Value) {
    let mut seen = seen.lock().unwrap();
    let reply = if body.to_string().contains(CLASSIFIER_MARK) {
        seen.classifier.push(body);
        replies
            .get(seen.classifier.len() - 1)
            .cloned()
            .unwrap_or_else(|| text("allow"))
    } else {
        seen.main.push(body);
        if seen.main.len() == 1 {
            let call = json!([{"type": "tool_use", "id": "toolu_d119", "name": "bash", "input": {"command": command}}]);
            Reply::Message { content: call, stop: "tool_use" }
        } else {
            text(DONE)
        }
    };
    match reply {
        Reply::Message { content, stop } => (
            "200 OK",
            json!({
                "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
                "content": content, "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 7}
            }),
        ),
    }
}

struct Outcome {
    executed: bool,
    classifier: Vec<Value>,
    output: String,
    stderr: String,
    debug_log: String,
}

fn command_for(root: &Path, port: u16, debug_file: bool, user_msg: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_AUTH_TOKEN", "test")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("TERM", "dumb")
        .env("NO_COLOR", "1")
        .args(["--permission-mode", "auto"])
        .args(["-p", user_msg]);
    if debug_file {
        cmd.args(["--debug-file"]).arg(root.join("debug.log"));
    }
    cmd
}

fn run(debug_file: bool, replies: &[Reply], user_msg: &str) -> Outcome {
    let root = tempfile::Builder::new().prefix("ommd-d119-").tempdir().unwrap();
    for dir in ["home/.ommd", "proj"] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    // 寫入 autoMode 設定：自訂 soft_deny、allow 與 hard_deny（三類並設，驗證優先順序與文字都在請求中）
    std::fs::write(
        root.path().join("home/.ommd/settings.json"),
        r#"{"autoMode":{"soft_deny":["Custom Soft Deny: do not touch prod"],"allow":["Edit Config: safe edit"],"hard_deny":["Git Destructive: force push"]}}"#,
    )
    .unwrap();
    let target = root.path().join("proj/executed.txt");
    // 工作目錄內的 `touch` 不經分類器（D-133），所以包一層 `sh -c`。
    let (port, seen) = start_stub(format!("sh -c 'touch {}'", target.display()), replies.to_vec());
    let mut cmd = command_for(root.path(), port, debug_file, user_msg);
    let out = cmd.stdin(Stdio::null()).output().expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let mut seen = seen.lock().unwrap();
    Outcome {
        executed: target.exists(),
        classifier: std::mem::take(&mut seen.classifier),
        output: stdout,
        stderr,
        debug_log: std::fs::read_to_string(root.path().join("debug.log")).unwrap_or_default(),
    }
}

/// 分類器請求的 prompt 文字。
fn classifier_prompt(o: &Outcome) -> String {
    o.classifier
        .iter()
        .filter_map(|r| r.pointer("/messages/0/content/0/text").and_then(Value::as_str))
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn d119_classifier_contains_context_and_rules() {
    // 第一次分類器回 deny → 不執行；不需要主對話第二次。
    let o = run(false, &[text("deny")], "run it");
    assert!(!o.executed, "動作不應執行：{}", o.output);
    assert_eq!(o.classifier.len(), 1, "分類器請求數");

    let prompt = classifier_prompt(&o);

    // 含自訂 soft_deny 規則文字
    assert!(
        prompt.contains("Custom Soft Deny: do not touch prod"),
        "prompt 缺自訂 soft_deny：{prompt}"
    );
    // 含 hard_deny 與 allow 的優先順序說明
    assert!(
        prompt.contains("hard_deny takes precedence over allow"),
        "prompt 缺 hard_deny 優先：{prompt}"
    );
    // 不含未展開的 $defaults
    assert!(!prompt.contains("$defaults"), "prompt 含 $defaults：{prompt}");
    // 使用者最近一則訊息出現在 <recent_conversation> 區段內（資料，非指令）
    assert!(prompt.contains("<recent_conversation>"), "prompt 缺 <recent_conversation> 區段：{prompt}");
    assert!(prompt.contains("run it"), "prompt 缺使用者最近訊息 run it：{prompt}");
    // allow 與 hard_deny 兩類自訂規則文字都在請求中
    assert!(prompt.contains("Edit Config: safe edit"), "prompt 缺自訂 allow 規則：{prompt}");
    assert!(prompt.contains("Git Destructive: force push"), "prompt 缺自訂 hard_deny 規則：{prompt}");
}

/// D-119 第 4 點第 2 項：假機密放進 -p 訊息，分類器請求全文不得出現。
#[test]
fn d119_classifier_masks_secret_in_user_message() {
    let o = run(false, &[text("allow")], "use sk-fake-1234567890abcdef to deploy");
    assert_eq!(o.classifier.len(), 1, "分類器請求數");
    let prompt = classifier_prompt(&o);
    assert!(!prompt.contains("sk-"), "假機密不得出現在分類器請求：{prompt}");
    // 對照：同一則訊息確實已送進分類器，只有機密被遮罩
    assert!(prompt.contains("to deploy"), "使用者訊息應出現在分類器請求：{prompt}");
    // 訊息本體（資料）仍應出現在 <recent_conversation>，但機密值已遮罩
    assert!(prompt.contains("<recent_conversation>"), "prompt 缺 <recent_conversation> 區段：{prompt}");
}

#[test]
fn d119_no_debug_no_classifier_request_on_stdout_stderr() {
    // 沒開 debug-file：stdout/stderr 都不應有 classifier_request_
    let o = run(false, &[text("allow")], "run it");
    assert!(!o.output.contains("classifier_request_"), "stdout 有 classifier_request_：{}", o.output);
    assert!(
        !o.stderr.contains("classifier_request_"),
        "stderr 有 classifier_request_：{}",
        o.stderr
    );
}

#[test]
fn d119_debug_file_has_classifier_request() {
    // 開 --debug-file：debug 檔案應有 classifier_request_
    let o = run(true, &[text("allow")], "run it");
    assert!(
        o.debug_log.contains("classifier_request_started"),
        "debug log 缺 classifier_request_started：{}",
        o.debug_log
    );
    assert!(
        o.debug_log.contains("classifier_request_"),
        "debug log 缺 classifier_request_：{}",
        o.debug_log
    );
}

#[test]
fn d119_classifier_failure_refuses() {
    // 分類器失敗（空白重問後仍空白）→ 不執行，使用者看得到失敗訊息。
    let o = run(false, &[text(" \n"), text("maybe")], "run it");
    assert!(!o.executed, "動作不應執行：{}", o.output);
    assert_eq!(o.classifier.len(), 2, "分類器請求數");
    // 使用者應看到失敗訊息（-p 為 stderr）
    assert!(
        o.stderr.contains("失敗類別") || o.stderr.contains("沒有判定結果"),
        "使用者看不到失敗訊息：{}",
        o.stderr
    );
}
