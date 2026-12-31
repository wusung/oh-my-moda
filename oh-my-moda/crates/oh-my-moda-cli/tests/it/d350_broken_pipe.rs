//! D-350：輸出的讀端提早關閉時不 panic，結束碼與讀端沒有關閉時相同。
#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use tempfile::TempDir;

const ID: &str = "11111111-2222-4333-8444-555555555555";
const FORMATS: [&str; 3] = ["text", "json", "stream-json"];

/// 每個 POST 都回 `status` 與 `body` 的假端點。
fn stub(status: &'static str, body: Value) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(&stream);
            let mut len = 0usize;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap_or(0);
                }
            }
            let mut request = vec![0u8; len];
            let _ = reader.read_exact(&mut request);
            let reply = body.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    port
}

fn answer(text: &str) -> u16 {
    stub(
        "200 OK",
        json!({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":text}],
            "stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}),
    )
}

/// 讀端怎麼處理。
#[derive(Clone, Copy, PartialEq)]
enum Reader {
    Open,
    /// 啟動前就關閉 stdout 的讀端。
    NoStdout,
    /// 讀 100 bytes 後關閉 stdout 的讀端。
    Head,
    /// 啟動前就關閉 stderr 的讀端。
    NoStderr,
}

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

struct Env(TempDir);

impl Env {
    fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d350-").tempdir().unwrap();
        for dir in ["home/.ommd", "work", "sessions", "memory", "tmp"] {
            std::fs::create_dir_all(base.path().join(dir)).unwrap();
        }
        Self(base)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    fn run(&self, port: u16, reader: Reader, args: &[&str]) -> Out {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("HOME", self.at("home"))
            .env("OMMD_SESSIONS_DIR", self.at("sessions"))
            .env("OMMD_MEMORY_DIR", self.at("memory"))
            .env("OMMD_TMPDIR", self.at("tmp"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("NO_COLOR", "1")
            .current_dir(self.at("work"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let closed = || {
            let (read, write) = std::io::pipe().unwrap();
            drop(read);
            write
        };
        if reader == Reader::NoStdout {
            cmd.stdout(closed());
        }
        if reader == Reader::NoStderr {
            cmd.stderr(closed());
        }
        let mut child = cmd.spawn().unwrap();
        // `Command` 仍持有寫端；丟掉後管線只剩子行程。
        drop(cmd);
        if reader == Reader::Head {
            let mut pipe = child.stdout.take().unwrap();
            let mut head = [0u8; 100];
            pipe.read_exact(&mut head).unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
        Out { code: out.status.code(), stdout: text(out.stdout), stderr: text(out.stderr) }
    }
}

/// 對照（讀端開著）與讀端關閉的結束碼相同、沒有 panic；回傳對照。
#[track_caller]
fn same_as_open(port: u16, reader: Reader, args: &[&str]) -> Out {
    let open = Env::new().run(port, Reader::Open, args);
    let closed = Env::new().run(port, reader, args);
    assert_eq!(closed.code, open.code, "{args:?}: {}", closed.stderr);
    assert!(!closed.stderr.contains("panicked"), "{args:?}: {}", closed.stderr);
    open
}

#[test]
fn d350_stdout_closed_before_print_output() {
    let port = answer("REPLY-d350");
    for format in FORMATS {
        let open = same_as_open(port, Reader::NoStdout, &["-p", "go", "--output-format", format]);
        assert_eq!(open.code, Some(0), "{format}: {}", open.stderr);
        assert!(open.stdout.contains("REPLY-d350"), "{format}: {}", open.stdout);
    }
}

#[test]
fn d350_stdout_closed_for_version_and_mcp_list() {
    let port = answer("unused");
    for args in [&["--version"][..], &["mcp", "list"]] {
        let open = same_as_open(port, Reader::NoStdout, args);
        assert_eq!(open.code, Some(0), "{args:?}: {}", open.stderr);
        assert!(!open.stdout.is_empty(), "{args:?}");
    }
}

/// 輸出超過管線緩衝後才關閉：工作照常做完，會話檔完整、`Stop` hook 執行一次。
#[test]
fn d350_stdout_closed_midway_still_finishes_the_session() {
    let big = format!("{}END-d350", "x".repeat(1 << 20));
    let port = answer(&big);
    for format in FORMATS {
        let env = Env::new();
        let mark = env.at("tmp/stop");
        let hook = format!("echo ran >> '{}'", mark.display());
        let settings = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": hook}]}]}});
        std::fs::write(env.at("home/.ommd/settings.json"), settings.to_string()).unwrap();
        let out = env.run(port, Reader::Head, &["-p", "go", "--output-format", format, "--session-id", ID]);
        assert_eq!(out.code, Some(0), "{format}: {}", out.stderr);
        assert!(!out.stderr.contains("panicked"), "{format}: {}", out.stderr);
        assert_eq!(std::fs::read_to_string(&mark).unwrap(), "ran\n", "{format}");
        let log = std::fs::read_to_string(env.at(&format!("sessions/{ID}.messages.jsonl"))).unwrap();
        assert!(log.contains("END-d350"), "{format}");
        let open = Env::new().run(port, Reader::Open, &["-p", "go", "--output-format", format]);
        assert!(open.code == Some(0) && open.stdout.contains("END-d350"), "{format}: {}", open.stderr);
    }
}

#[test]
fn d350_endpoint_error_keeps_its_exit_code() {
    let port = stub("400 Bad Request", json!({"type":"error","error":{"type":"invalid_request_error","message":"no"}}));
    for format in FORMATS {
        let open = same_as_open(port, Reader::NoStdout, &["-p", "go", "--output-format", format]);
        assert!(open.code.is_some_and(|c| c != 0), "{format}: {:?}", open.code);
    }
    let open = same_as_open(port, Reader::NoStderr, &["-p", "go"]);
    assert!(open.code.is_some_and(|c| c != 0), "{:?}", open.code);
}

#[test]
fn d350_stderr_closed_keeps_stdout_complete() {
    let port = answer("REPLY-d350");
    let args = ["-p", "go", "--session-id", ID, "--verbose"];
    let open = Env::new().run(port, Reader::Open, &args);
    assert!(open.code == Some(0) && !open.stderr.is_empty(), "{}", open.stderr);
    let closed = Env::new().run(port, Reader::NoStderr, &args);
    assert_eq!((closed.code, closed.stdout), (Some(0), open.stdout));
}
