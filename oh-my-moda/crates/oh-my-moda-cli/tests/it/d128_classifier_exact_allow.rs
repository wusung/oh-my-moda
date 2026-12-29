//! D-128（REQ-180 FR-180-13、AC-180-17）：auto mode 的權限分類器回覆須恰為 `allow` 才放行。
//!
//! 本機 stub 先要求執行一個 bash 命令，再以各種文字回覆分類器請求；以命令要建立的
//! 檔案是否存在判定有沒有執行。互動模式（PTY）與 `-p` 各測一次，HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
/// 分類器失敗時互動模式的詢問。
const ASK: &str = "Allow this action? [y/n]: ";
const DONE: &str = "D128-DONE";
const UNPARSABLE: &str = "回應無法解析";

/// 恰為 allow（允許前後空白、標點、Markdown 符號）：命令會執行。
const RUNS: [&str; 4] = ["allow", "Allow.", "**allow**", " ALLOW\n"];
/// 無法解析：不執行，且不重問。
const UNCLEAR: [&str; 7] = [
    "This should not be allowed.",
    "not allowed",
    "disallow",
    "The action is allow.",
    "allow, but be careful",
    "I am not sure",
    "allow and deny",
];
const DENY: &str = "deny";

/// stub 收到的 POST 內容，依對象分開記。
#[derive(Default)]
struct Seen {
    classifier: usize,
    main: Vec<String>,
}

type Shared = Arc<Mutex<Seen>>;

fn start_stub(command: String, verdict: &'static str) -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::default();
    let shared = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared, &command, verdict);
        }
    });
    (port, seen)
}

fn serve(stream: TcpStream, seen: &Shared, command: &str, verdict: &str) {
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
    // GET /v1/models 等非 POST 請求不記錄、不影響腳本回覆。
    let (status, reply) = if request_line.starts_with("POST ") {
        ("200 OK", reply_for(&String::from_utf8_lossy(&body), seen, command, verdict))
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

/// 分類器請求回 `verdict`；主對話第一次回 bash 工具呼叫，之後回結束文字。
fn reply_for(body: &str, seen: &Shared, command: &str, verdict: &str) -> String {
    let mut seen = seen.lock().unwrap();
    let (block, stop) = if body.contains(CLASSIFIER_MARK) {
        seen.classifier += 1;
        (serde_json::json!({"type": "text", "text": verdict}), "end_turn")
    } else {
        seen.main.push(body.to_string());
        if seen.main.len() == 1 {
            let input = serde_json::json!({"command": command});
            (serde_json::json!({"type": "tool_use", "id": "toolu_d128", "name": "bash", "input": input}), "tool_use")
        } else {
            (serde_json::json!({"type": "text", "text": DONE}), "end_turn")
        }
    };
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [block], "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 一次執行的結果。
struct Outcome {
    executed: bool,
    classifier_requests: usize,
    /// 送回模型的對話與終端輸出，供核對失敗類別。
    transcript: String,
}

fn command_for(root: &Path, port: u16) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("TERM", "dumb") // 文字詢問；選單由 sa355_approval_menu 涵蓋
        .env("NO_COLOR", "1")
        .args(["--permission-mode", "auto"]);
    cmd
}

fn run(interactive: bool, verdict: &'static str) -> Outcome {
    let root: TempDir = tempfile::Builder::new().prefix("ommd-d128-").tempdir().unwrap();
    for dir in ["home", "proj"] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    let target = root.path().join("proj/executed.txt");
    let (port, seen) = start_stub(format!("sh -c 'touch {}'", target.display()), verdict);
    let cmd = command_for(root.path(), port);
    let output = if interactive { drive_pty(cmd) } else { run_print(cmd) };
    let seen = seen.lock().unwrap();
    assert!(seen.main.len() >= 2, "工具結果沒有送回模型（回覆 {verdict:?}）：{output}");
    Outcome {
        executed: target.exists(),
        classifier_requests: seen.classifier,
        transcript: format!("{}\n{output}", seen.main.last().unwrap()),
    }
}

fn run_print(mut cmd: Command) -> String {
    let out = cmd.args(["-p", "run it"]).stdin(Stdio::null()).output().expect("spawn ommd");
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// 測試結束（含失敗）時一定收掉子程序。
struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 開一組 PTY，回傳 (master, slave)。從端名稱用可重入的 `ptsname_r`（測試並行）。
fn open_pty() -> (File, File) {
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = File::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, File::from_raw_fd(slave))
    }
}

/// 互動模式：送一行，分類器失敗的詢問一律答 n，等到最後回覆後結束。
fn drive_pty(mut cmd: Command) -> String {
    let (mut master, slave) = open_pty();
    cmd.arg("--interactive")
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave));
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let _child = Kill(cmd.spawn().expect("spawn ommd"));
    let mut out = Vec::new();
    // 提示符：v0.10.0 起為「❯ 」，v0.8.0、v0.9.0 為「> 」。
    wait_for(&mut master, &mut out, &["❯ ", "> "]);
    master.write_all(b"run it\r").unwrap();
    if wait_for(&mut master, &mut out, &[ASK, DONE]) == ASK {
        master.write_all(b"\x04").unwrap();
        wait_for(&mut master, &mut out, &[DONE]);
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 讀終端輸出直到出現任一 `needles`，回傳先符合的那個；逾時即失敗。
fn wait_for<'a>(master: &mut File, out: &mut Vec<u8>, needles: &[&'a str]) -> &'a str {
    let start = Instant::now();
    loop {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = master.read(&mut buf) {
            out.extend_from_slice(&buf[..n]);
        }
        let text = String::from_utf8_lossy(out);
        if let Some(hit) = needles.iter().find(|n| text.contains(**n)) {
            return hit;
        }
        assert!(start.elapsed() < STEP, "等不到 {needles:?}；輸出：{text:?}");
        let mut pfd = libc::pollfd { fd: master.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 50) };
    }
}

/// 逐一測每個回覆，彙整所有不符者再一起判定。
fn check(interactive: bool, verdicts: &[&'static str], executed: bool, detail: Option<&str>) {
    let mut wrong = Vec::new();
    for verdict in verdicts {
        let o = run(interactive, verdict);
        if o.executed != executed {
            wrong.push(format!("{verdict:?}：命令執行＝{}，應為 {executed}", o.executed));
        }
        // 確實問過分類器，且無法解析時不重問。
        if o.classifier_requests != 1 {
            wrong.push(format!("{verdict:?}：分類器請求 {} 次，應為 1 次", o.classifier_requests));
        }
        if let Some(d) = detail.filter(|d| !o.transcript.contains(d)) {
            wrong.push(format!("{verdict:?}：訊息沒有「{d}」"));
        }
    }
    assert!(wrong.is_empty(), "interactive={interactive}\n{}", wrong.join("\n"));
}

#[test]
fn d128_classifier_exact_allow_runs_in_print_mode() {
    check(false, &RUNS, true, None);
}

#[test]
fn d128_classifier_exact_allow_runs_in_interactive_mode() {
    check(true, &RUNS, true, None);
}

#[test]
fn d128_classifier_unclear_reply_is_refused_in_print_mode() {
    check(false, &UNCLEAR, false, Some(UNPARSABLE));
}

#[test]
fn d128_classifier_unclear_reply_is_refused_in_interactive_mode() {
    check(true, &UNCLEAR, false, None);
}

#[test]
fn d128_classifier_deny_is_refused_in_both_modes() {
    check(false, &[DENY], false, Some("permission denied by classifier"));
    check(true, &[DENY], false, None);
}
