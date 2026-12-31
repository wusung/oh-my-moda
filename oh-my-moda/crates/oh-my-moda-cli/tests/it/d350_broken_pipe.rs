//! D-350：輸出的讀端提早關閉時不 panic，結束碼與讀端沒有關閉時相同。
#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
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

    /// 隔離環境的 `ommd <args>`；stdin 空、stdout 與 stderr 接管線。
    fn command(&self, port: u16, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("HOME", self.at("home"))
            .env("OMMD_SESSIONS_DIR", self.at("sessions"))
            .env("OMMD_BACKGROUND_SESSIONS_DIR", self.at("bg"))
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
        cmd
    }

    fn run(&self, port: u16, reader: Reader, args: &[&str]) -> Out {
        let mut cmd = self.command(port, args);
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

/// 寫端已沒有讀者的管線。
fn closed() -> std::io::PipeWriter {
    let (read, write) = std::io::pipe().unwrap();
    drop(read);
    write
}

/// 限時內結束時回傳結束碼；仍在執行回 `None`。
fn exit_within(child: &mut Child, limit: Duration) -> Option<i32> {
    let start = Instant::now();
    while start.elapsed() < limit {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

/// 測試結束時一定殺掉子行程。
struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 端點不回應，背景工作階段一直執行；`attach` 只有在讀端關閉時自行結束。
#[test]
fn d350_attach_stops_following_when_stdout_closes() {
    let hang = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = hang.local_addr().unwrap().port();
    let env = Env::new();
    let started = env.command(port, &["--bg", "keep-running"]).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    assert!(started.success());
    let deadline = Instant::now() + Duration::from_secs(30);
    let (id, log) = loop {
        let files: Vec<PathBuf> = std::fs::read_dir(env.at("bg")).unwrap().flatten().map(|e| e.path()).collect();
        let record = files.iter().find(|p| p.extension().is_some_and(|x| x == "json"));
        let record: Option<Value> = record.and_then(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok());
        let log = files.iter().find(|p| p.extension().is_some_and(|x| x == "log"));
        if let (Some(record), Some(log)) = (record, log)
            && std::fs::metadata(log).is_ok_and(|m| m.len() > 0)
        {
            break (record["short_id"].as_str().unwrap().to_string(), log.clone());
        }
        assert!(Instant::now() < deadline, "背景工作階段沒有輸出");
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut open = Kill(env.command(port, &["attach", &id]).spawn().unwrap());
    let mut first = [0u8; 1];
    open.0.stdout.as_mut().unwrap().read_exact(&mut first).unwrap();
    let still_following = exit_within(&mut open.0, Duration::from_secs(1));
    let mut cmd = env.command(port, &["attach", &id]);
    cmd.stdout(closed());
    let mut shut = Kill(cmd.spawn().unwrap());
    drop(cmd);
    let code = exit_within(&mut shut.0, Duration::from_secs(30));
    let _ = env.command(port, &["stop", &id]).output();
    assert_eq!(still_following, None, "對照：讀端開著時持續跟隨 {}", log.display());
    assert_eq!(code, Some(0));
}

/// 假的遠端控制伺服器：每行輸入回一行與回覆結束記號。
fn remote_server() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut writer = stream.try_clone().unwrap();
            let mut lines = BufReader::new(stream).lines().map_while(Result::ok);
            let (Some(_auth), Ok(())) = (lines.next(), writer.write_all(b"OK s\n")) else { continue };
            let (Some(_hello), Ok(())) = (lines.next(), writer.write_all(b"\x04conversation new c1\n")) else { continue };
            for line in lines {
                if writer.write_all(format!("echo: {line}\n\x04\n").as_bytes()).is_err() {
                    break;
                }
            }
        }
    });
    port
}

/// stdin 不結束：讀端開著時用戶端持續執行，關閉時以 0 結束。
#[test]
fn d350_remote_client_exits_when_stdout_closes() {
    let target = format!("127.0.0.1:{}", remote_server());
    for shut in [false, true] {
        let env = Env::new();
        let mut cmd = env.command(1, &["--remote-control-client", &target]);
        cmd.env("OMMD_REMOTE_KEY", "test-fake-key").stdin(Stdio::piped());
        if shut {
            cmd.stdout(closed());
        }
        let mut child = Kill(cmd.spawn().unwrap());
        drop(cmd);
        let mut input = child.0.stdin.take().unwrap();
        let _ = input.write_all(b"one\ntwo\n");
        let code = exit_within(&mut child.0, Duration::from_secs(if shut { 30 } else { 2 }));
        assert_eq!(code, shut.then_some(0), "shut={shut}");
        drop(input);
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
