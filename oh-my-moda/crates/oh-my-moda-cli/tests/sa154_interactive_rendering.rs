//! SA-154 (REQ-154): interactive-mode rendering — role markers, blank lines,
//! pre-typed input handling. Driven under a real pty so the terminal
//! properties (TTY, ECHO handling) are the real thing, not a pipe.
//!
//! The pty harness is implemented with libc directly. The slave's ECHO flag
//! is left at its default (enabled), matching interactive sessions: typed
//! bytes are kernel-echoed as they arrive, and the app never re-prints a
//! submitted line (D-018). Echo assertions below therefore see the kernel
//! echo only.
//!
//! Model traffic goes to a local mock Anthropic Messages endpoint on
//! 127.0.0.1. HOME / OMMD_SESSIONS_DIR are isolated per test.
// pty harness 直接呼叫 POSIX libc（fork／posix_openpt…），僅 unix 編譯（D-040）。
#![cfg(unix)]

use std::ffi::CString;
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);
const ANSWER: &str = "MOCK_ANSWER_154";
/// REQ-207 FR-207-02/07 (2026-12-08, supersedes the REQ-154 `assistant`
/// marker line): the assistant reply starts with `● ` on its own line and no
/// standalone `assistant` role-label line is printed. `mock_env` sets a
/// UTF-8 locale; without one the bullet degrades to `*` (REQ-200 OQ-1).
const ASSISTANT_PREFIX: &str = "● ";

fn has_standalone_assistant_label(text: &str) -> bool {
    text.lines().any(|l| l.trim() == "assistant")
}

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa154-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Mock Anthropic Messages API; always answers with `ANSWER`.
fn start_mock() -> (u16, Arc<Mutex<Vec<serde_json::Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let bodies_clone = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let bodies = bodies_clone.clone();
            std::thread::spawn(move || {
                use std::io::Write;
                let mut buf = Vec::with_capacity(4096);
                let mut tmp = [0u8; 4096];
                loop {
                    match std::io::Read::read(&mut stream, &mut tmp) {
                        Ok(0) => break,
                        Ok(n) => {
                            buf.extend_from_slice(&tmp[..n]);
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                                let content_length: usize = headers
                                    .lines()
                                    .find_map(|l| l.strip_prefix("content-length:"))
                                    .and_then(|v| v.trim().parse().ok())
                                    .unwrap_or(0);
                                if buf.len() >= pos + 4 + content_length {
                                    break;
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                let header_end = find_subslice(&buf, b"\r\n\r\n").unwrap_or(buf.len());
                let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
                let request_line = head.lines().next().unwrap_or("").to_string();
                let body_bytes = &buf[header_end.min(buf.len())..];
                let (status, body) = if request_line.starts_with("POST")
                    && request_line.contains("/v1/messages")
                {
                    if let Ok(v) =
                        serde_json::from_slice::<serde_json::Value>(body_bytes.trim_ascii())
                    {
                        bodies.lock().expect("lock").push(v);
                    }
                    (
                        "200 OK",
                        format!(
                            r#"{{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{{"type":"text","text":"{ANSWER}"}}],"stop_reason":"end_turn","usage":{{"input_tokens":1,"output_tokens":1}}}}"#
                        ),
                    )
                } else {
                    ("404 Not Found", r#"{"error":"not found"}"#.to_string())
                };
                let resp = format!(
                    "HTTP/1.1 {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    status,
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            });
        }
    });
    (port, bodies)
}

struct PtyRun {
    exit_code: i32,
    /// Raw output with CR stripped (pty translates \n to \r\n).
    text: String,
}

/// Spawn `ommd <args>` attached to a fresh pty (default termios, ECHO on),
/// write `input` immediately, and collect output until the child exits or
/// the deadline passes.
fn run_under_pty(tag: &str, args: &[&str], extra_env: &[(&str, &str)], input: &[u8]) -> PtyRun {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = isolated_dir(&format!("{tag}-sessions"));

    let mut envs: Vec<(String, String)> = vec![
        ("HOME".into(), home.path().to_string_lossy().into_owned()),
        (
            "OMMD_SESSIONS_DIR".into(),
            sessions.path().to_string_lossy().into_owned(),
        ),
        ("OMMD_AUTH_TOKEN".into(), "test-fake-token".into()),
        ("OMMD_MODEL".into(), "moda".into()),
        ("OMMD_TRUST_WORKSPACE".into(), "1".into()),
    ];
    if let Ok(path) = std::env::var("PATH") {
        envs.push(("PATH".into(), path));
    }
    for (k, v) in extra_env {
        envs.push(((*k).to_string(), (*v).to_string()));
    }

    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0, "posix_openpt failed");
        assert_eq!(libc::grantpt(master), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(master), 0, "unlockpt failed");
        let slave_name = libc::ptsname(master);
        assert!(!slave_name.is_null());
        let slave = libc::open(slave_name, libc::O_RDWR | libc::O_NOCTTY);
        assert!(slave >= 0, "open pty slave failed");

        let pid = libc::fork();
        assert!(pid >= 0, "fork failed");
        if pid == 0 {
            libc::setsid();
            libc::dup2(slave, 0);
            libc::dup2(slave, 1);
            libc::dup2(slave, 2);
            libc::ioctl(0, libc::TIOCSCTTY, 0);
            libc::close(slave);
            libc::close(master);

            let cbin = CString::new(BIN).unwrap();
            let mut argv: Vec<CString> = vec![cbin];
            for a in args {
                argv.push(CString::new(*a).unwrap());
            }
            let mut argv_ptrs: Vec<*const libc::c_char> = argv.iter().map(|c| c.as_ptr()).collect();
            argv_ptrs.push(std::ptr::null());
            let env_c: Vec<CString> = envs
                .iter()
                .map(|(k, v)| CString::new(format!("{k}={v}")).unwrap())
                .collect();
            let mut env_ptrs: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
            env_ptrs.push(std::ptr::null());
            libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
            libc::_exit(127);
        }
        libc::close(slave);

        // Non-blocking reads with deadline.
        let flags = libc::fcntl(master, libc::F_GETFL);
        libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);

        // Write the (possibly pre-typed) input immediately.
        let mut written = 0usize;
        while written < input.len() {
            let n = libc::write(
                master,
                input[written..].as_ptr() as *const _,
                input.len() - written,
            );
            if n > 0 {
                written += n as usize;
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        let start = Instant::now();
        let mut out: Vec<u8> = Vec::new();
        let mut buf = [0u8; 4096];
        let exit_code;
        loop {
            let n = libc::read(master, buf.as_mut_ptr() as *mut _, buf.len());
            if n > 0 {
                out.extend_from_slice(&buf[..n as usize]);
                continue;
            }
            let mut status: libc::c_int = 0;
            let w = libc::waitpid(pid, &mut status, libc::WNOHANG);
            if w == pid {
                // Drain whatever the child wrote before exiting.
                loop {
                    let n = libc::read(master, buf.as_mut_ptr() as *mut _, buf.len());
                    if n > 0 {
                        out.extend_from_slice(&buf[..n as usize]);
                    } else {
                        break;
                    }
                }
                exit_code = if libc::WIFEXITED(status) {
                    libc::WEXITSTATUS(status)
                } else {
                    -1
                };
                break;
            }
            if start.elapsed() > DEADLINE {
                libc::kill(pid, libc::SIGKILL);
                let mut status: libc::c_int = 0;
                libc::waitpid(pid, &mut status, 0);
                panic!(
                    "ommd did not exit within {DEADLINE:?}; output so far: {:?}",
                    String::from_utf8_lossy(&out)
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        libc::close(master);
        let raw = String::from_utf8_lossy(&out).replace('\r', "");
        PtyRun {
            exit_code,
            text: raw,
        }
    }
}

fn mock_env(base_url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("OMMD_BASE_URL", base_url.to_string()),
        ("NO_COLOR", "1".to_string()),
        ("LC_ALL", "C.UTF-8".to_string()),
    ]
}

fn env_refs<'a>(env: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
    env.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

#[test]
fn ac154_01_pretyped_line_echoed_once_and_answered() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "ac01",
        &["--interactive"],
        &env_refs(&env),
        b"2+3=?\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    // Pre-typed line submitted to the model exactly once.
    assert_eq!(
        run.text.matches("2+3=?").count(),
        1,
        "input must be echoed exactly once:\n{}",
        run.text
    );
    // Assistant block: blank line, `● ` + answer, blank line (FR-207-02).
    assert!(
        run.text.contains(&format!("\n\n{ASSISTANT_PREFIX}{ANSWER}\n")),
        "assistant block missing:\n{}",
        run.text
    );
    assert_eq!(run.text.matches(ASSISTANT_PREFIX).count(), 1);
    assert!(
        !has_standalone_assistant_label(&run.text),
        "no standalone `assistant` label line (FR-207-07):\n{}",
        run.text
    );
    assert!(
        run.text.contains(ANSWER),
        "model answer missing:\n{}",
        run.text
    );
    // Echo precedes the assistant block (FR-154-04); buffered input does not
    // reappear after the answer (AC-154-04).
    let echo_at = run.text.find("2+3=?").expect("echo present");
    let marker_at = run.text.find(ASSISTANT_PREFIX).expect("marker present");
    assert!(
        echo_at < marker_at,
        "echo must precede assistant block:\n{}",
        run.text
    );
    assert!(
        run.text.contains("Goodbye!"),
        "session must exit cleanly:\n{}",
        run.text
    );
    assert_eq!(
        bodies.lock().unwrap().len(),
        1,
        "exactly one model call expected"
    );
}

#[test]
fn ac154_02_pretyped_slash_command_runs_like_typed() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "ac02",
        &["--interactive"],
        &env_refs(&env),
        b"/help\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("Available slash commands:"),
        "pre-typed /help must execute like a typed /help:\n{}",
        run.text
    );
    assert_eq!(
        bodies.lock().unwrap().len(),
        0,
        "/help must not call the model"
    );
    assert!(run.text.contains("Goodbye!"));
}

#[test]
fn ac154_03_block_structure_and_exactly_once() {
    let (port, _bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "ac03",
        &["--interactive"],
        &env_refs(&env),
        b"2+3=?\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    // Blank line before the `● ` reply, blank line after the answer
    // (FR-154-01 spacing, FR-207-02 prefix).
    assert!(
        run.text.contains(&format!("\n\n{ASSISTANT_PREFIX}{ANSWER}\n")),
        "missing blank line before marker:\n{}",
        run.text
    );
    assert!(
        run.text.contains(&format!("{ANSWER}\n\n")),
        "missing blank line after answer:\n{}",
        run.text
    );
}

#[test]
fn ac154_multi_line_pretype_in_order() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "multi",
        &["--interactive"],
        &env_refs(&env),
        b"2+3=?\n2+3=?\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert_eq!(
        run.text.matches("2+3=?").count(),
        2,
        "each pre-typed line echoed exactly once (kernel echo, D-018):\n{}",
        run.text
    );
    assert_eq!(
        run.text.matches(ASSISTANT_PREFIX).count(),
        2,
        "two answers expected:\n{}",
        run.text
    );
    assert_eq!(bodies.lock().unwrap().len(), 2);
    // D-018: with kernel echo on, pre-typed lines are echoed at type time,
    // i.e. before the first answer; they must still arrive in order.
    let first_echo = run.text.find("2+3=?").unwrap();
    let first_marker = run.text.find(ASSISTANT_PREFIX).unwrap();
    assert!(
        first_echo < first_marker,
        "kernel echo happens at type time:\n{}",
        run.text
    );
    let body_texts: Vec<String> = bodies
        .lock()
        .unwrap()
        .iter()
        .map(|b| b.to_string())
        .collect();
    assert!(
        body_texts.iter().all(|b| b.contains("2+3=?")),
        "both model calls must carry the pre-typed line"
    );
}

#[test]
fn ac154_no_color_disables_ansi() {
    let (port, _bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url); // sets NO_COLOR=1
    let run = run_under_pty(
        "nocolor",
        &["--interactive"],
        &env_refs(&env),
        b"2+3=?\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    // NO_COLOR 只關顏色（no-color.org；對標 Claude Code：NO_COLOR 下 spinner 仍動畫）。檢查沒有 SGR 顏色碼
    // （ESC [ … m）；spinner 的清行 ESC[2K 屬游標控制、FR-200-04 要求保留（d023 ac200_04 在 NO_COLOR 下驗證）。
    // DEVELOP-REGRESS-37237a7：原判準「不得有任何 ESC」自 SA-200 加入 spinner 起即與 ac200_04 衝突，v0.1.2 就失敗。
    let sgr = regex_lite_sgr(&run.text);
    assert!(
        sgr.is_empty(),
        "NO_COLOR must suppress colour (SGR) escapes, found {sgr:?}:\n{:?}",
        run.text
    );
}

#[test]
fn color_enabled_on_tty_by_default() {
    let (port, _bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    // No NO_COLOR; stdout is a pty => ANSI colour expected.
    let env = [("OMMD_BASE_URL", url)];
    let refs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let run = run_under_pty("color", &["--interactive"], &refs, b"2+3=?\n/exit\n");
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("\x1b[90m"),
        "dividers should be colour-tinted on a TTY:\n{:?}",
        run.text
    );
    assert!(
        !run.text.contains("\x1b[32m"),
        "the prompt uses the default colour (REQ-315 FR-315-03):\n{:?}",
        run.text
    );
}

/// AC-154-05 / FR-154-08: `--print` output is free of interactive decorations
/// and byte-identical across runs.
#[test]
fn ac154_05_print_mode_has_no_interactive_decorations() {
    let (port, _bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let home1 = isolated_dir("print1-home");
    let home2 = isolated_dir("print2-home");
    let run = |home: &std::path::Path| {
        Command::new(BIN)
            .arg("--print")
            .arg("1+1=?")
            .env("HOME", home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_BASE_URL", &url)
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env_remove("OMMD_API_KEY")
            .env("OMMD_MODEL", "moda")
            .env_remove("OMMD_SETTINGS_FILE")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd --print")
    };
    let a = run(home1.path());
    let b = run(home2.path());
    assert!(a.status.success() && b.status.success());
    assert_eq!(
        a.stdout, b.stdout,
        "--print output must be byte-identical across runs"
    );
    let text = String::from_utf8_lossy(&a.stdout);
    assert!(
        !text.contains("assistant"),
        "--print must not print the marker: {text:?}"
    );
    assert!(
        !text.contains(ASSISTANT_PREFIX),
        "--print must not print the assistant prefix: {text:?}"
    );
    assert!(
        !text.contains('\x1b'),
        "--print must not emit ANSI: {text:?}"
    );
    assert!(
        !text.contains("> "),
        "--print must not print the prompt: {text:?}"
    );
}

/// 找出文字中的 SGR 顏色碼（ESC [ 數字;… m），不含 ESC[2K 等游標／清行控制碼。
fn regex_lite_sgr(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == 0x1b && b[i + 1] == b'[' {
            let mut j = i + 2;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b';') {
                j += 1;
            }
            if j < b.len() && b[j] == b'm' {
                out.push(text[i..=j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}
