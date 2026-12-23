//! D-018: interactive-mode echo behaviour under a real pty.
//!
//! Regression coverage for GitHub issue #1: typed characters produced no
//! visible echo until Enter was pressed, and the whole line was then printed
//! at once. The fix keeps the tty line discipline in its default state
//! (ICANON + ECHO) for the whole interactive session, so the kernel echoes
//! each typed character and handles erase/backspace. These tests assert,
//! with the slave side in its default (ECHO-on) configuration:
//!
//! - d018_per_key_echo_visible_before_enter: characters appear in the
//!   pty output before Enter is pressed (AC-1).
//! - d018_backspace_edits_line: erase edits the pending line; the submitted
//!   line is what remains after editing (AC-1).
//! - d018_pretyped_input_not_double_echoed: bytes written before the prompt
//!   appears are delivered as the first input and echoed exactly once
//!   (kernel echo at type time), never re-printed after submission
//!   (FR-154-04/05; AC-2).
//! - d018_echo_restored_after_session_exit: ECHO is still set on the pty
//!   after the session exits (AC-3; `stty -a` equivalent via tcgetattr and
//!   a real `stty -F <slave> -a` probe).
//!
//! Model traffic goes to a local mock Anthropic Messages endpoint on
//! 127.0.0.1. HOME / OMD_SESSIONS_DIR are isolated per test.
// pty harness 直接呼叫 POSIX libc（fork／posix_openpt…），僅 unix 編譯（D-040）。
#![cfg(unix)]

use std::ffi::CString;
use std::net::TcpListener;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);
const ANSWER: &str = "MOCK_ANSWER_154";

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-d018-{tag}-"))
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

/// A live pty session running `ommd <args>`. The slave side is kept open in
/// the parent so tests can inspect the termios after the child exits.
struct PtySession {
    master: i32,
    slave: i32,
    slave_name: String,
    pid: libc::pid_t,
    out: Vec<u8>,
}

impl PtySession {
    fn spawn(tag: &str, args: &[&str], extra_env: &[(&str, String)]) -> Self {
        let home = isolated_dir(&format!("{tag}-home"));
        let sessions = isolated_dir(&format!("{tag}-sessions"));

        let mut envs: Vec<(String, String)> = vec![
            ("HOME".into(), home.path().to_string_lossy().into_owned()),
            (
                "OMD_SESSIONS_DIR".into(),
                sessions.path().to_string_lossy().into_owned(),
            ),
            ("ANTHROPIC_AUTH_TOKEN".into(), "test-fake-token".into()),
            // D-064: no implicit default model any more; pin one explicitly.
            ("OMMD_MODEL".into(), "moda".into()),
            ("OMMD_TRUST_WORKSPACE".into(), "1".into()),
            ("NO_COLOR".into(), "1".into()),
        ];
        if let Ok(path) = std::env::var("PATH") {
            envs.push(("PATH".into(), path));
        }
        for (k, v) in extra_env {
            envs.push(((*k).to_string(), v.clone()));
        }

        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            assert!(master >= 0, "posix_openpt failed");
            assert_eq!(libc::grantpt(master), 0, "grantpt failed");
            assert_eq!(libc::unlockpt(master), 0, "unlockpt failed");
            // ptsname() 回傳共用的靜態緩衝區：平行測試會互相覆寫而開到別人的 pty，改用 ptsname_r。
            let mut name_buf = [0 as libc::c_char; 128];
            let slave_name_ptr = name_buf.as_mut_ptr();
            assert_eq!(libc::ptsname_r(master, slave_name_ptr, name_buf.len()), 0);
            let slave_name = std::ffi::CStr::from_ptr(slave_name_ptr)
                .to_string_lossy()
                .into_owned();
            // Default termios (ECHO on): this is the D-018 contract.
            let slave = libc::open(slave_name_ptr, libc::O_RDWR | libc::O_NOCTTY);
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
                let mut argv_ptrs: Vec<*const libc::c_char> =
                    argv.iter().map(|c| c.as_ptr()).collect();
                argv_ptrs.push(std::ptr::null());
                let env_c: Vec<CString> = envs
                    .iter()
                    .map(|(k, v)| CString::new(format!("{k}={v}")).unwrap())
                    .collect();
                let mut env_ptrs: Vec<*const libc::c_char> =
                    env_c.iter().map(|c| c.as_ptr()).collect();
                env_ptrs.push(std::ptr::null());
                libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
                libc::_exit(127);
            }

            // Parent: keep `slave` open so post-exit termios can be inspected.
            let flags = libc::fcntl(master, libc::F_GETFL);
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);

            PtySession {
                master,
                slave,
                slave_name,
                pid,
                out: Vec::new(),
            }
        }
    }

    /// Read everything available right now into the internal buffer.
    fn drain(&mut self) {
        let mut buf = [0u8; 4096];
        loop {
            let n = unsafe { libc::read(self.master, buf.as_mut_ptr() as *mut _, buf.len()) };
            if n > 0 {
                self.out.extend_from_slice(&buf[..n as usize]);
            } else {
                break;
            }
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    /// Poll until `needle` appears in the output or the timeout elapses.
    fn wait_for(&mut self, needle: &str, timeout: Duration) -> bool {
        let start = Instant::now();
        loop {
            self.drain();
            if self.text().contains(needle) {
                return true;
            }
            if start.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn write_all(&mut self, bytes: &[u8]) {
        let mut written = 0usize;
        while written < bytes.len() {
            let n = unsafe {
                libc::write(
                    self.master,
                    bytes[written..].as_ptr() as *const _,
                    bytes.len() - written,
                )
            };
            if n > 0 {
                written += n as usize;
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Drain until the child exits; returns (exit_code, collected text).
    fn finish(mut self) -> (i32, String) {
        let start = Instant::now();
        loop {
            self.drain();
            let mut status: libc::c_int = 0;
            let w = unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) };
            if w == self.pid {
                // Drain whatever the child wrote before exiting.
                loop {
                    let mut buf = [0u8; 4096];
                    let n =
                        unsafe { libc::read(self.master, buf.as_mut_ptr() as *mut _, buf.len()) };
                    if n > 0 {
                        self.out.extend_from_slice(&buf[..n as usize]);
                    } else {
                        break;
                    }
                }
                let code = if libc::WIFEXITED(status) {
                    libc::WEXITSTATUS(status)
                } else {
                    -1
                };
                return (code, self.text());
            }
            if start.elapsed() > DEADLINE {
                unsafe {
                    libc::kill(self.pid, libc::SIGKILL);
                    let mut status: libc::c_int = 0;
                    libc::waitpid(self.pid, &mut status, 0);
                }
                panic!(
                    "ommd did not exit within {DEADLINE:?}; output so far: {:?}",
                    self.text()
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn mock_env(base_url: &str) -> Vec<(&'static str, String)> {
    vec![("ANTHROPIC_BASE_URL", base_url.to_string())]
}

#[test]
fn d018_per_key_echo_visible_before_enter() {
    let mut session = PtySession::spawn("d018a", &["--interactive"], &[]);
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // Type two characters WITHOUT Enter. They must be kernel-echoed well
    // before any newline is sent.
    session.write_all(b"ab");
    let echoed = session.wait_for("ab", Duration::from_secs(5));
    assert!(
        echoed,
        "typed characters must be visible before Enter is pressed (D-018 / AC-1); output: {:?}",
        session.text()
    );
    // Clean up: erase the two chars, leave via /exit.
    session.write_all(b"\x7f\x7f/exit\n");
    let (code, out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly; output: {out}");
}

#[test]
fn d018_backspace_edits_line() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let mut session = PtySession::spawn("d018b", &["--interactive"], &env);
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // Type "2+3=?", erase '?' with backspace, type '!', submit.
    session.write_all(b"2+3=?");
    session.write_all(b"\x7f");
    session.write_all(b"!\n");
    assert!(
        session.wait_for(ANSWER, Duration::from_secs(10)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    {
        let bodies = bodies.lock().unwrap();
        assert_eq!(bodies.len(), 1, "expected exactly one model call");
        let body = bodies[0].to_string();
        assert!(
            body.contains("2+3=!"),
            "submitted line must be the edited line '2+3=!', got body: {body}"
        );
        assert!(
            !body.contains("2+3=?"),
            "erased character must not reach the model, got body: {body}"
        );
    }
    // The kernel must have echoed the erase sequence (BS SP BS).
    assert!(
        session.text().contains('\x08'),
        "erase must be echoed by the line discipline; output: {:?}",
        session.text()
    );
    session.write_all(b"/exit\n");
    let (code, out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly; output: {out}");
}

#[test]
fn d018_pretyped_input_not_double_echoed() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let mut session = PtySession::spawn("d018c", &["--interactive"], &env);
    // Pre-type everything before the prompt appears.
    session.write_all(b"2+3=?\n/exit\n");
    let (code, out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly; output: {out}");
    // FR-154-04: the pre-typed line is the first (and only) model input,
    // delivered verbatim.
    {
        let bodies = bodies.lock().unwrap();
        assert_eq!(bodies.len(), 1, "exactly one model call expected");
        assert!(
            bodies[0].to_string().contains("2+3=?"),
            "pre-typed line must reach the model verbatim: {:?}",
            bodies[0]
        );
    }
    // Kernel echo prints the line once at type time; the application must
    // not print it again after the prompt (no double echo).
    assert_eq!(
        out.matches("2+3=?").count(),
        1,
        "pre-typed line must be echoed exactly once (no re-print at submit):\n{out}"
    );
}

#[test]
fn d018_echo_restored_after_session_exit() {
    let mut session = PtySession::spawn("d018d", &["--interactive"], &[]);
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    session.write_all(b"/exit\n");
    let slave = session.slave;
    let slave_name = session.slave_name.clone();
    let (code, out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly; output: {out}");

    // AC-3: ECHO (and ICANON) must still be set on the pty after exit.
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::tcgetattr(slave, &mut t) };
    assert_eq!(rc, 0, "tcgetattr on slave pty failed after child exit");
    assert!(
        (t.c_lflag & libc::ECHO) != 0,
        "ECHO must be restored (left enabled) after the session ends"
    );
    assert!(
        (t.c_lflag & libc::ICANON) != 0,
        "ICANON must be left enabled after the session ends"
    );

    // Independent cross-check with `stty -a` when available.
    if let Ok(out_stty) = Command::new("stty")
        .arg("-F")
        .arg(&slave_name)
        .arg("-a")
        .output()
    {
        if out_stty.status.success() {
            let text = String::from_utf8_lossy(&out_stty.stdout);
            assert!(
                !text.split_whitespace().any(|f| f == "-echo"),
                "stty -a must not report -echo after exit: {text}"
            );
        }
    }
    unsafe {
        libc::close(slave);
    }
}
