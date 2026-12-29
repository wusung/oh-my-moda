//! D-314：plan 模式下主會話與 `-p` 不執行寫入類工具。
//!
//! stub：分類器請求回 `allow`；主模型第一次回一個工具呼叫（FirstTool），之後回 DONE。
//! 以 marker/目標檔案是否存在判定有沒有執行（`-p` 最終輸出為模型回應 DONE，
//! 被 plan 攔的 tool_result 不一定出現在 stdout JSON；訊息文字由 plan_gate unit test 驗證）。
//! 互動模式（PTY）與 `-p` 分開測，HOME、cwd 皆隔離。假金鑰，不讀真實憑證。

#![cfg(target_os = "linux")]

use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const DONE: &str = "D314-DONE";
const ASK: &str = "Allow this action? [y/n]: ";
const PLAN_WRITE: &str = "while in plan mode";
const MODEL: &str = "d314-mock";

/// stub 第一次主模型請求要回的工具呼叫。
#[derive(Clone, Copy, PartialEq)]
enum FirstTool {
    /// bash `touch <marker>`（非唯讀）。
    Bash,
    /// write `<marker>`（檔案編輯）。
    Write,
    /// read 唯讀檔（不動 marker）。
    Read,
}

/// stub 收到的 POST 內容，依對象分開記。
#[derive(Default)]
struct Seen {
    classifier: Vec<Value>,
    main: Vec<Value>,
}

type Shared = std::sync::Arc<std::sync::Mutex<Seen>>;

fn start_stub(first_tool: FirstTool, marker: &Path) -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::default();
    let shared = seen.clone();
    let ft = first_tool;
    let m = marker.to_path_buf();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared, ft, &m);
        }
    });
    (port, seen)
}

fn serve(stream: TcpStream, seen: &Shared, first_tool: FirstTool, marker: &Path) {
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
        let req: Value = serde_json::from_slice(&body).expect("json body");
        if req.to_string().contains(CLASSIFIER_MARK) {
            seen.lock().unwrap().classifier.push(req);
            ("200 OK", classifier_reply())
        } else {
            let mut s = seen.lock().unwrap();
            s.main.push(req);
            let n_main = s.main.len();
            drop(s);
            if n_main == 1 {
                ("200 OK", first_tool_reply(first_tool, marker))
            } else {
                ("200 OK", text_reply(DONE))
            }
        }
    } else if request_line.starts_with("GET /v1/models") {
        (
            "200 OK",
            json!({"data": [{"id": MODEL, "type": "model", "owned_by": "stub"}]}),
        )
    } else {
        ("404 Not Found", json!({}))
    };
    let reply = reply.to_string();
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn classifier_reply() -> Value {
    json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": "allow"}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
}

fn first_tool_reply(ft: FirstTool, marker: &Path) -> Value {
    let content = match ft {
        FirstTool::Bash => json!([{"type": "tool_use", "id": "toolu_d314", "name": "bash",
            "input": {"command": format!("touch {}", marker.display())}}]),
        FirstTool::Write => json!([{"type": "tool_use", "id": "toolu_d314", "name": "write",
            "input": {"path": marker.to_string_lossy(), "content": "d314-write"}}]),
        FirstTool::Read => json!([{"type": "tool_use", "id": "toolu_d314", "name": "read",
            "input": {"path": marker.to_string_lossy()}}]),
    };
    json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": content,
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 7}
    })
}

fn text_reply(t: &str) -> Value {
    json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": t}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
}

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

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

/// 互動模式：送一行，詢問時答 \x04 結束，等到 DONE 後結束。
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
    wait_for(&mut master, &mut out, &["❯ "]);
    master.write_all(b"run it\r").unwrap();
    if wait_for(&mut master, &mut out, &[ASK, DONE]) == ASK {
        master.write_all(b"\x04\r").unwrap();
        wait_for(&mut master, &mut out, &[DONE]);
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 基礎命令：HOME/cwd 隔離、假金鑰、dumb 終端；不帶 --permission-mode（由 caller 指定）。
fn base_cmd(root: &Path, port: u16, mode: &str, extra_mode_flags: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "d314-fake-token")
        .env("TERM", "dumb")
        .env("NO_COLOR", "1")
        .args(["--permission-mode", mode, "--model", MODEL])
        .env("OMMD_TRUST_WORKSPACE", "1");
    for f in extra_mode_flags {
        cmd.arg(*f);
    }
    cmd
}

/// 跑一次 `-p`：root/proj 為 cwd，root/home 為 HOME，marker 為執行標記。
/// 回傳 marker 是否存在（即工具是否執行）。
fn run_print(root: &Path, marker: &Path, first_tool: FirstTool, mode: &str, settings: Option<&str>, extra: &[&str]) -> bool {
    if let Some(s) = settings {
        std::fs::create_dir_all(root.join("home/.ommd")).unwrap();
        std::fs::write(root.join("home/.ommd/settings.json"), s).unwrap();
    }
    let (port, _seen) = start_stub(first_tool, marker);
    let mut cmd = base_cmd(root, port, mode, extra);
    cmd.args(["--output-format", "json", "-p", "run it"]).stdin(Stdio::null());
    let _out = cmd.output().expect("spawn ommd");
    marker.exists()
}

/// 跑一次互動（PTY）。
fn run_interactive(root: &Path, marker: &Path, first_tool: FirstTool, mode: &str, settings: Option<&str>, extra: &[&str]) -> (bool, String) {
    if let Some(s) = settings {
        std::fs::create_dir_all(root.join("home/.ommd")).unwrap();
        std::fs::write(root.join("home/.ommd/settings.json"), s).unwrap();
    }
    let (port, _seen) = start_stub(first_tool, marker);
    let mut cmd = base_cmd(root, port, mode, extra);
    let output = drive_pty(cmd);
    let executed = marker.exists();
    (executed, output)
}

/// 建立隔離的 root（home/.ommd, proj）。
fn setup_root() -> tempfile::TempDir {
    let root = tempfile::Builder::new().prefix("ommd-d314-").tempdir().unwrap();
    for dir in ["home/.ommd", "proj"] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    root
}

#[test]
fn plan_blocks_bash_in_print_mode_no_rules() {
    // 非唯讀 Bash、無規則、-p：預設拒絕（非 plan 訊息）。
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    assert!(!run_print(root.path(), &marker, FirstTool::Bash, "plan", None, &[]),
            "plan mode 下非唯讀 Bash 不應執行");
    assert!(!marker.exists(), "marker 不應被建立");
}

#[test]
fn plan_blocks_bash_in_print_mode_with_allow() {
    // 有 allow：非唯讀 Bash 執行（plan 不擋 bash）。
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    assert!(run_print(root.path(), &marker, FirstTool::Bash, "plan",
        Some(r#"{"autoMode":{"allow":["bash"]}}"#), &[]),
        "plan mode + allow 下非唯讀 Bash 應執行");
    assert!(marker.exists(), "marker 應被建立");
}

#[test]
fn plan_blocks_bash_in_print_mode_with_prompts_auto() {
    // --permission-prompts auto 視同 user：-p 拒絕。
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    assert!(!run_print(root.path(), &marker, FirstTool::Bash, "plan", None,
        &["--permission-prompts", "auto"]),
        "plan mode + --permission-prompts auto 下非唯讀 Bash 不應執行");
}

#[test]
fn readonly_bash_executes_in_plan_mode() {
    let root = setup_root();
    let marker = root.path().join("proj/readonly.txt");
    std::fs::write(&marker, "hello").unwrap();
    // 唯讀 read：plan mode 下照常執行，不報拒絕。
    assert!(run_print(root.path(), &marker, FirstTool::Read, "plan", None, &[]),
        "唯讀 read 在 plan mode 下應執行");
}

#[test]
fn nonreadonly_bash_auto_allow_executes() {
    // 對照組：非 plan mode (default) + allow，非唯讀 Bash 執行。
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    let (port, _seen) = start_stub(FirstTool::Bash, &marker);
    let mut cmd = base_cmd(root.path(), port, "default", &["--permission-prompts", "auto"]);
    cmd.args(["--output-format", "json", "-p", "run it"]).stdin(Stdio::null());
    let out = cmd.output().expect("spawn ommd");
    let executed = marker.exists();
    assert!(executed, "default + allow 下非唯讀 Bash 應執行：{out:?}");
}

#[test]
fn plan_blocks_write_in_print_mode() {
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    assert!(!run_print(root.path(), &target, FirstTool::Write, "plan", None, &[]),
            "plan mode 下 write 不應建立檔案");
    assert!(!target.exists(), "plan mode 下 write 不應建立檔案");
}

#[test]
fn plan_blocks_write_with_allow_in_print_mode() {
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    assert!(!run_print(root.path(), &target, FirstTool::Write, "plan",
        Some(r#"{"autoMode":{"allow":["write"]}}"#), &[]),
        "plan mode + allow 下 write 不應建立檔案");
    assert!(!target.exists(), "plan mode + allow 下 write 不應建立檔案");
}

#[test]
fn plan_blocks_write_with_prompts_auto_in_print_mode() {
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    assert!(!run_print(root.path(), &target, FirstTool::Write, "plan", None,
        &["--permission-prompts", "auto"]),
        "plan mode + --permission-prompts auto 下 write 不應建立檔案");
    assert!(!target.exists(), "plan mode + --permission-prompts auto 下 write 不應建立檔案");
}

#[test]
fn write_default_mode_allow_executes() {
    // 對照組：default 模式 + allow，write 確實寫入。
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    let (port, _seen) = start_stub(FirstTool::Write, &target);
    let mut cmd = base_cmd(root.path(), port, "default", &["--permission-prompts", "auto"]);
    cmd.args(["--output-format", "json", "-p", "run it"]).stdin(Stdio::null());
    let out = cmd.output().expect("spawn ommd");
    let executed = target.exists();
    assert!(executed, "default + allow 下 write 應執行：{out:?}");
}

#[test]
fn deny_takes_precedence_over_plan() {
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    assert!(!run_print(root.path(), &marker, FirstTool::Bash, "plan",
        Some(r#"{"autoMode":{"hard_deny":["bash"]}}"#), &[]),
        "deny 下 Bash 不應執行");
    assert!(!marker.exists(), "marker 不應被建立");
}

#[test]
fn plan_blocks_bash_in_interactive_mode_no_ask() {
    let root = setup_root();
    let marker = root.path().join("proj/marker.txt");
    let (executed, output) = run_interactive(root.path(), &marker, FirstTool::Bash, "plan", None, &[]);
    assert!(!executed, "互動 plan mode 下非唯讀 Bash 不應執行");
    assert!(!marker.exists(), "marker 不應被建立");
    assert!(!output.contains(ASK), "互動模式下 plan 擋下不應詢問：{output}");
}

#[test]
fn plan_blocks_write_in_interactive_mode() {
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    let (executed, output) = run_interactive(root.path(), &target, FirstTool::Write, "plan", None, &[]);
    assert!(!executed, "互動 plan mode 下 write 不應建立檔案");
    assert!(!target.exists(), "write 不應建立檔案");
    assert!(!output.contains(ASK), "互動模式下 plan 擋下不應詢問：{output}");
}

#[test]
fn plan_blocks_write_with_allow_in_interactive_mode() {
    let root = setup_root();
    let target = root.path().join("proj/write_test.txt");
    let (executed, output) = run_interactive(root.path(), &target, FirstTool::Write, "plan",
        Some(r#"{"autoMode":{"allow":["write"]}}"#), &[]);
    assert!(!executed, "互動 plan mode + allow 下 write 不應建立檔案");
    assert!(!target.exists(), "write 不應建立檔案");
    assert!(!output.contains(ASK), "互動模式下 plan 擋下不應詢問：{output}");
}
