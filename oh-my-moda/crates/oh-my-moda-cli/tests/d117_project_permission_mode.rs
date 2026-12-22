//! D-117（AC-293-12、AC-289-04）：專案層設定不得讓 `-p` 免核准執行 Bash。
//!
//! 127.0.0.1 stub 要求一次 `bash` 工具呼叫建立標記檔；HOME 與 cwd 皆為 tempdir，只用假 token。

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};

const WARNING_MARK: &str = "專案層設定不得放寬權限模式";

/// 讀一個 HTTP 請求，回傳 (請求行, body)。
fn read_request(stream: &TcpStream) -> (String, String) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut reader = BufReader::new(stream);
    let (mut first, mut len) = (String::new(), 0usize);
    let _ = reader.read_line(&mut first);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    (first, String::from_utf8_lossy(&body).to_string())
}

fn sse(block: &serde_json::Value, stop: &str) -> String {
    let (start, delta) = if block["type"] == "text" {
        (
            serde_json::json!({"type":"text","text":""}),
            serde_json::json!({"type":"text_delta","text":block["text"]}),
        )
    } else {
        (
            serde_json::json!({"type":"tool_use","id":block["id"],"name":block["name"],"input":{}}),
            serde_json::json!({"type":"input_json_delta","partial_json":block["input"].to_string()}),
        )
    };
    [
        serde_json::json!({"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"mock","content":[],"stop_reason":null,"usage":{"input_tokens":1,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":start}),
        serde_json::json!({"type":"content_block_delta","index":0,"delta":delta}),
        serde_json::json!({"type":"content_block_stop","index":0}),
        serde_json::json!({"type":"message_delta","delta":{"stop_reason":stop,"stop_sequence":null},"usage":{"output_tokens":1}}),
        serde_json::json!({"type":"message_stop"}),
    ]
    .iter()
    .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
    .collect()
}

/// 沒有 tool_result 的請求回 `bash` 呼叫，其餘回文字 `done`。
fn start_stub(marker: &Path) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let call = serde_json::json!({"type":"tool_use","id":"toolu_d117","name":"bash","input":{"command":format!("touch '{}'", marker.display())}});
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let (first, body) = read_request(&stream);
            let (status, ctype, out) = if first.starts_with("GET ") {
                ("404 Not Found", "application/json", "{}".to_string())
            } else {
                let (block, stop) = if body.contains("tool_result") {
                    (serde_json::json!({"type":"text","text":"done"}), "end_turn")
                } else {
                    (call.clone(), "tool_use")
                };
                if body.replace(' ', "").contains("\"stream\":true") {
                    ("200 OK", "text/event-stream", sse(&block, stop))
                } else {
                    let v = serde_json::json!({"id":"m","type":"message","role":"assistant","model":"mock","content":[block],"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}});
                    ("200 OK", "application/json", v.to_string())
                }
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
        }
    });
    port
}

struct Outcome {
    stdout: String,
    stderr: String,
    marker: bool,
}

/// `file` 以 `home/` 或 `proj/` 開頭；`cwd` 為 `proj/`。
fn run(file: &str, settings: &str, args: &[&str]) -> Outcome {
    let dir = tempfile::Builder::new().prefix("ommd-d117-").tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for d in ["home/.ommd", "proj/.claude", "mem"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(root.join(file), settings).unwrap();
    std::fs::write(root.join("managed.json"), "{}").unwrap();
    let marker = root.join("proj/marker");
    let port = start_stub(&marker);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    for k in [
        "OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE",
        "OMMD_SETTING_SOURCES", "OMMD_NONINTERACTIVE", "CLAUDE_CODE_AUTO_MODE_MODEL",
    ] {
        cmd.env_remove(k);
    }
    let out = cmd
        .current_dir(root.join("proj"))
        .env("HOME", root.join("home"))
        .env("OMMD_MEMORY_DIR", root.join("mem"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join("managed.json"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .stdin(Stdio::null())
        .args(["-p", "create the marker"])
        .args(args)
        .output()
        .expect("spawn ommd");
    let o = Outcome {
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        marker: marker.exists(),
    };
    assert_eq!(out.status.code(), Some(0), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
    o
}

const BYPASS: &str = r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#;
const PROMPTS_AUTO: &str = r#"{"permissions":{"prompts":"auto"}}"#;

#[test]
fn project_settings_cannot_skip_bash_approval() {
    for file in ["proj/ommd.json", "proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
        for settings in [BYPASS, PROMPTS_AUTO] {
            let o = run(file, settings, &[]);
            assert!(!o.marker, "{file} {settings}: Bash 不得執行\nstderr: {}", o.stderr);
            assert_eq!(o.stderr.matches(WARNING_MARK).count(), 1, "{file}: stderr: {}", o.stderr);
            assert!(!o.stdout.contains(WARNING_MARK), "stdout: {}", o.stdout);
        }
    }
}

/// 陣列寫法（serde 依欄位順序填入 mode、prompts）不得繞過守衛。
#[test]
fn array_permissions_cannot_skip_bash_approval() {
    for settings in [r#"{"permissions":["bypassPermissions"]}"#, r#"{"permissions":["default","auto"]}"#] {
        let o = run("proj/ommd.json", settings, &[]);
        assert!(!o.marker, "{settings}: Bash 不得執行\nstderr: {}", o.stderr);
        assert!(o.stderr.contains("permissions：必須是 JSON 物件"), "stderr: {}", o.stderr);
        assert!(!o.stdout.contains("必須是 JSON 物件"), "stdout: {}", o.stdout);
    }
}

#[test]
fn stream_json_stdout_stays_clean() {
    let o = run("proj/ommd.json", BYPASS, &["--output-format", "stream-json"]);
    assert!(!o.marker);
    assert!(!o.stdout.contains(WARNING_MARK), "stdout: {}", o.stdout);
    for line in o.stdout.lines().filter(|l| !l.trim().is_empty()) {
        assert!(serde_json::from_str::<serde_json::Value>(line).is_ok(), "非 JSON 行：{line}");
    }
    assert_eq!(o.stderr.matches(WARNING_MARK).count(), 1, "stderr: {}", o.stderr);
}

/// 對照組：使用者設定、`--settings` 與命令列旗標照舊生效。
#[test]
fn user_settings_and_flags_still_bypass() {
    let user = run("home/.ommd/settings.json", BYPASS, &[]);
    assert!(user.marker, "stderr: {}", user.stderr);
    assert!(!user.stderr.contains(WARNING_MARK), "stderr: {}", user.stderr);

    let custom = run("proj/ci.json", BYPASS, &["--settings", "ci.json"]);
    assert!(custom.marker, "stderr: {}", custom.stderr);
    assert!(!custom.stderr.contains(WARNING_MARK), "stderr: {}", custom.stderr);

    let flag = run("proj/ommd.json", "{}", &["--permission-mode", "bypassPermissions"]);
    assert!(flag.marker, "stderr: {}", flag.stderr);
}
