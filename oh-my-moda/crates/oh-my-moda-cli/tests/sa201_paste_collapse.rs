//! SA-201: pty integration tests for paste collapsing (REQ-201 AC-201-01/05/06).
//!
//! Drives a real `ommd --interactive` over a pty and feeds bracketed /
//! non-bracketed paste through stdin, then asserts the model receives the
//! pasted content exactly once and in full.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use std::env;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(25);

const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";

/// Mock Anthropic Messages API: captures every request body, answers with a
/// fixed assistant text so the interactive loop prints `MOCK_ANSWER`.
fn start_capture_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let bodies_clone = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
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
            bodies_clone.lock().expect("lock").push(String::from_utf8_lossy(&buf).into_owned());
            let body = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"MOCK_ANSWER"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, bodies)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// A live pty session running `ommd <args>`. Stderr is merged into stdout
/// (both dup2'd to the slave), so the paste-cache-lost notice is observable.
struct PtySession {
    master: i32,
    slave: i32,
    _slave_name: String,
    pid: libc::pid_t,
    out: Vec<u8>,
    killed: bool,
}

impl PtySession {
    fn spawn(tag: &str, args: &[&str], extra_env: &[(&str, String)]) -> Self {
        let home = env::temp_dir().join(format!(
            "ommd-sa201-home-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let sessions = env::temp_dir().join(format!(
            "ommd-sa201-sessions-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&home).expect("create isolated HOME");
        std::fs::create_dir_all(&sessions).expect("create isolated sessions dir");

        let mut envs: Vec<(String, String)> = vec![
            ("HOME".into(), home.to_string_lossy().into_owned()),
            ("OMD_SESSIONS_DIR".into(), sessions.to_string_lossy().into_owned()),
            ("ANTHROPIC_AUTH_TOKEN".into(), "test-fake-token".into()),
            ("NO_COLOR".into(), "1".into()),
        ];
        if let Ok(path) = env::var("PATH") {
            envs.push(("PATH".into(), path));
        }
        for (k, v) in extra_env {
            envs.push((k.to_string(), v.clone()));
        }

        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            assert!(master >= 0, "posix_openpt failed");
            assert_eq!(libc::grantpt(master), 0, "grantpt failed");
            assert_eq!(libc::unlockpt(master), 0, "unlockpt failed");
            let slave_name_ptr = libc::ptsname(master);
            assert!(!slave_name_ptr.is_null());
            let slave_name = std::ffi::CStr::from_ptr(slave_name_ptr)
                .to_string_lossy()
                .into_owned();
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

                let cbin = std::ffi::CString::new(BIN).unwrap();
                let mut argv: Vec<std::ffi::CString> = vec![cbin];
                for a in args {
                    argv.push(std::ffi::CString::new(*a).unwrap());
                }
                let mut argv_ptrs: Vec<*const libc::c_char> =
                    argv.iter().map(|c| c.as_ptr()).collect();
                argv_ptrs.push(std::ptr::null());
                let env_c: Vec<std::ffi::CString> = envs
                    .iter()
                    .map(|(k, v)| std::ffi::CString::new(format!("{k}={v}")).unwrap())
                    .collect();
                let mut env_ptrs: Vec<*const libc::c_char> =
                    env_c.iter().map(|c| c.as_ptr()).collect();
                env_ptrs.push(std::ptr::null());
                libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
                libc::_exit(127);
            }

            let flags = libc::fcntl(master, libc::F_GETFL);
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);

            PtySession {
                master,
                slave,
                _slave_name: slave_name,
                pid,
                out: Vec::new(),
                killed: false,
            }
        }
    }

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

    /// Poll until `needle` appears in the captured output or timeout elapses.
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

impl Drop for PtySession {
    fn drop(&mut self) {
        if !self.killed {
            unsafe {
                let _ = libc::kill(self.pid, libc::SIGTERM);
                let _ = libc::close(self.master);
                let _ = libc::close(self.slave);
            }
        }
    }
}

fn mock_env(base_url: &str) -> Vec<(&'static str, String)> {
    vec![("OMMD_BASE_URL".into(), base_url.to_string())]
}

fn ten_lines() -> String {
    (1..=10).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n") + "\n"
}

fn five_lines() -> String {
    (1..=5).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n") + "\n"
}

/// AC-201-01: bracketed paste 10 行 → model 收到完整 10 行，不含 `[Pasted text`，
/// 僅提交一次。
#[test]
fn sa201_bracketed_paste_10_lines_submitted_once_in_full() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let cache_dir = env::temp_dir().join(format!(
        "ommd-sa201-cache-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&cache_dir).expect("create paste cache dir");
    let cache_arg = cache_dir.to_string_lossy().into_owned();
    let mut session = PtySession::spawn(
        "sa201-ac01",
        &["--interactive", "--paste-cache-dir", cache_arg.as_str()],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("> ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // Bracketed paste of 10 lines, delivered in one write (kernel may split read_line,
    // but 200~/201~ bracket the whole paste so it merges into a single input unit).
    let mut paste = PASTE_START.to_string();
    paste.push_str(&ten_lines());
    paste.push_str(PASTE_END);
    paste.push('\n');
    session.write_all(paste.as_bytes());
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    for i in 1..=10 {
        assert!(
            body.contains(&format!("line{i}")),
            "body must contain full paste line line{i}, got: {body}"
        );
    }
    assert!(
        !body.contains("[Pasted text"),
        "body must not contain the placeholder, got: {body}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-05: non-bracketed paste 5 行 on an interactive TTY → submitted once,
/// content contains all 5 rows (FR-201-02 heuristic: ≥2 newlines in one stdin block).
#[test]
fn sa201_non_bracketed_paste_5_lines_submitted_once() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let cache_dir = env::temp_dir().join(format!(
        "ommd-sa201-cache-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&cache_dir).expect("create paste cache dir");
    let cache_arg = cache_dir.to_string_lossy().into_owned();
    let mut session = PtySession::spawn(
        "sa201-ac05",
        &["--interactive", "--paste-cache-dir", cache_arg.as_str()],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("> ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // No bracketed markers: 5 newlines in one stdin block → one paste unit.
    session.write_all(five_lines().as_bytes());
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    for i in 1..=5 {
        assert!(
            body.contains(&format!("line{i}")),
            "body must contain all 5 paste lines (line{i}), got: {body}"
        );
    }
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

// AC-201-06 general path: placeholder whose id is absent from the paste cache
// (cache lost) → placeholder removed, one-line notice printed, rest of text
// still submitted to the model.
#[test]
fn sa201_cache_lost_placeholder_removed_and_notified() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let mut session = PtySession::spawn(
        "sa201-ac06",
        &["--interactive"],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("> ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // id 999 is never stored → paste cache lost for this placeholder.
    session.write_all(b"[Pasted text #999 +2 lines] keep this text\n");
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let output = session.text();
    assert!(
        output.contains("paste cache lost"),
        "expected a paste-cache-lost notice on stderr, got: {output:?}"
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    assert!(
        body.contains("keep this text"),
        "body must contain the non-placeholder text, got: {body}"
    );
    assert!(
        !body.contains("[Pasted text #999"),
        "placeholder must be removed from submitted body, got: {body}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

// AC-201-06 slash-command path: placeholder whose id is absent from the cache
// inside a `/` command → submission cancelled, model never called, placeholder
// removed + notice printed.
#[test]
fn sa201_cache_lost_slash_command_cancelled() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let mut session = PtySession::spawn(
        "sa201-ac06-slash",
        &["--interactive"],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("> ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    session.write_all(b"/help [Pasted text #999 +2 lines]\n");
    // 佔位符快取遺失：loop 印出通知到 stderr（與 stdout 合併於 pty），並不呼叫模型。
    assert!(
        session.wait_for("paste cache lost", Duration::from_secs(10)),
        "expected a paste-cache-lost notice, got: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert!(
        bodies.is_empty(),
        "slash command with lost placeholder must not reach the model, got {} submissions: {:?}",
        bodies.len(),
        bodies
    );
    let output = session.text();
    assert!(
        output.contains("paste cache lost"),
        "expected a paste-cache-lost notice, got: {output:?}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}
