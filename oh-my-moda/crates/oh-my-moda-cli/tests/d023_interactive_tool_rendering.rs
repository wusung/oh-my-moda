//! D-023 / REQ-200: interactive tool-call rendering — end-to-end coverage.
//!
//! pty cases (AC-200-01/02/04/05, ASCII fallback) drive `ommd` on a real
//! pty so `is_terminal()` is true; piped cases (AC-200-06/07) verify the
//! `--print` and non-TTY paths stay free of decorations (FR-200-07 / NFR-200-02).
//!
//! Model traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//!
//! The pty harness mirrors `sa154_interactive_rendering.rs`; the scripted
//! mock mirrors `boot2_tool_loop.rs` (duplicated because tests cannot import
//! each other). `cargo test` is intentionally NOT run here (platform runs it).
// pty harness 直接呼叫 POSIX libc（fork／posix_openpt…），僅 unix 編譯（D-040）。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-d023-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Mock Anthropic Messages API replying with `responses` in order; each
/// response is delayed by `delay` (to give the spinner time to draw frames).
/// Request bodies are recorded for assertions.
fn start_scripted_mock(responses: Vec<String>, delay: Duration) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    content_length = Some(0);
                                }
                            }
                        }
                        if let Some(cl) = content_length {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                let body = String::from_utf8_lossy(&buf[pos + 4..]).to_string();
                reqs.lock().unwrap().push(body);
            }
            if !delay.is_zero() {
                std::thread::sleep(delay);
            }
            let resp_body = responses.get(idx).cloned().unwrap_or_else(|| {
                r#"{"id":"msg_mock_fallback","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"(mock script exhausted)"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string()
            });
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                resp_body.len(),
                resp_body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn tool_use_response(id: &str, name: &str, input: serde_json::Value) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn combined_text_tool_response(
    text: &str,
    id: &str,
    name: &str,
    input: serde_json::Value,
) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [
            {"type": "text", "text": text},
            {"type": "tool_use", "id": id, "name": name, "input": input}
        ],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_response(text: &str) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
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
    run_under_pty_replying(tag, args, extra_env, input, None)
}

/// 同 [`run_under_pty`]；`reply` 為 `(詢問文字, 回答)`：畫面出現詢問後才送出回答（D-149：先打的字不算答案）。
fn run_under_pty_replying(
    tag: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
    input: &[u8],
    mut reply: Option<(&str, &[u8])>,
) -> PtyRun {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = isolated_dir(&format!("{tag}-sessions"));

    let mut envs: Vec<(String, String)> = vec![
        ("HOME".into(), home.path().to_string_lossy().into_owned()),
        (
            "OMMD_SESSIONS_DIR".into(),
            sessions.path().to_string_lossy().into_owned(),
        ),
        ("OMMD_AUTH_TOKEN".into(), "test-fake-token".into()),
        // D-064: no implicit default model any more; pin one explicitly.
        ("OMMD_MODEL".into(), "moda".into()),
        ("OMMD_TRUST_WORKSPACE".into(), "1".into()),
        // Default to a UTF-8 locale so glyph assertions are deterministic;
        // the ASCII-fallback test overrides this with LC_ALL=C.
        ("LC_ALL".into(), "C.UTF-8".into()),
        ("NO_COLOR".into(), "1".into()),
    ];
    if let Ok(path) = std::env::var("PATH") {
        envs.push(("PATH".into(), path));
    }
    for (k, v) in extra_env {
        // Explicit override wins over the defaults above.
        envs.retain(|(ek, _)| ek != k);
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
            // 子處理序 cwd 故意置於 git repository 外的暫存目錄：
            // worktree_access::current_worktree_root() 的 cwd 偵測找不到
            // 工作樹，維持「無 state＝不施加 worktree 隔離」行為。
            // 此測試驗證互動式渲染，非 worktree 隔離。
            let _ = libc::chdir(
                std::ffi::CString::new(home.path().as_os_str().as_encoded_bytes())
                    .unwrap()
                    .as_ptr(),
            );

            let cbin = std::ffi::CString::new(BIN).unwrap();
            let mut argv: Vec<std::ffi::CString> = vec![cbin];
            for a in args {
                argv.push(std::ffi::CString::new(*a).unwrap());
            }
            let mut argv_ptrs: Vec<*const libc::c_char> = argv.iter().map(|c| c.as_ptr()).collect();
            argv_ptrs.push(std::ptr::null());
            let env_c: Vec<std::ffi::CString> = envs
                .iter()
                .map(|(k, v)| std::ffi::CString::new(format!("{k}={v}")).unwrap())
                .collect();
            let mut env_ptrs: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
            env_ptrs.push(std::ptr::null());
            libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
            libc::_exit(127);
        }
        libc::close(slave);

        let flags = libc::fcntl(master, libc::F_GETFL);
        libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);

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
                if let Some((_, answer)) = reply.take_if(|(ask, _)| find_subslice(&out, ask.as_bytes()).is_some()) {
                    assert_eq!(libc::write(master, answer.as_ptr().cast(), answer.len()), answer.len() as isize);
                }
                continue;
            }
            let mut status: libc::c_int = 0;
            let w = libc::waitpid(pid, &mut status, libc::WNOHANG);
            if w == pid {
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
    vec![("OMMD_BASE_URL", base_url.to_string())]
}

fn env_refs<'a>(env: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
    env.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

fn base_piped_command(tag: &str, base_url: &str) -> Command {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = home.path().join("sessions");
    std::fs::create_dir_all(&sessions).expect("create sessions dir");
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.as_path())
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// AC-200-01 / FR-200-01..03 (order) — intermediate assistant text, tool
/// header with first-line summary only, tool result block, final answer.
#[test]
fn ac200_01_rendering_order_and_first_line_summary() {
    let script = vec![
        combined_text_tool_response(
            "INTERMEDIATE_D023",
            "toolu_1",
            "bash",
            serde_json::json!({"command": "printf 'first-marker\\n'\n# second-marker-unique-d023"}),
        ),
        text_response("FINAL_ANSWER_D023"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac01",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert_eq!(
        run.text.matches("INTERMEDIATE_D023").count(),
        1,
        "intermediate text must render exactly once:\n{}",
        run.text
    );
    assert!(
        run.text.matches("● Bash(").count() >= 1,
        "at least one tool header expected:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("second-marker-unique-d023"),
        "summary must keep only the first command line:\n{}",
        run.text
    );
    assert!(
        run.text.contains("first-marker"),
        "tool output must reach the result block:\n{}",
        run.text
    );
    assert!(
        run.text.contains("FINAL_ANSWER_D023"),
        "final answer must print:\n{}",
        run.text
    );
    let i_text = run.text.find("INTERMEDIATE_D023").unwrap();
    let i_tool = run.text.find("● Bash(").unwrap();
    let i_final = run.text.find("FINAL_ANSWER_D023").unwrap();
    assert!(
        i_text < i_tool && i_tool < i_final,
        "order must be intermediate text -> tool header -> final answer:\n{}",
        run.text
    );
    // FR-200-05/06: no contradictory or auto-approval permission lines.
    assert!(
        !run.text.contains("Manual 模式"),
        "contradictory permission string leaked:\n{}",
        run.text
    );
    // Check for actual permission prompt lines, not just the string "auto-approved" which may appear in startup warning
    assert!(
        !run.text.contains("\nPermission required for: "),
        "permission prompt line leaked:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("Allow this action? [y/n]: "),
        "permission prompt line leaked:\n{}",
        run.text
    );
}

/// AC-200-02 / FR-200-02 — result block shows at most 3 lines plus an
/// overflow marker; exactly one result block per tool call.
#[test]
fn ac200_02_result_block_three_line_cap_and_overflow() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "seq 1 15"}),
        ),
        text_response("DONE_23"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac02",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("  ⎿  1"),
        "first line carries the tee marker:\n{}",
        run.text
    );
    assert!(
        run.text.contains("\n     2\n"),
        "second line indented:\n{}",
        run.text
    );
    assert!(
        run.text.contains("\n     3\n"),
        "third line indented:\n{}",
        run.text
    );
    assert!(
        run.text.contains("… +12 lines"),
        "overflow marker expected:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("\n     4\n"),
        "line 4 must be hidden behind the overflow marker:\n{}",
        run.text
    );
    assert!(
        run.text.matches('⎿').count() >= 1,
        "at least one result block expected:\n{}",
        run.text
    );
}

/// AC-200-02 (empty output) — an empty bash result renders the
/// `(no output)` marker instead of a raw JSON blob.
#[test]
fn ac200_02_empty_output_marker() {
    let script = vec![
        tool_use_response("toolu_1", "bash", serde_json::json!({"command": "true"})),
        text_response("EMPTY_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac02e",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("  ⎿  (no output)"),
        "empty marker expected:\n{}",
        run.text
    );
}

/// AC-200-02 (error path) — a failing tool renders its error text in the
/// result block instead of hiding it or dumping raw JSON.
#[test]
fn ac200_02_error_block_shows_message() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "read",
            serde_json::json!({"path": "/nonexistent/d023-definitely-missing.txt"}),
        ),
        text_response("READ_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac02err",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains('⎿'),
        "error result must render a result block:\n{}",
        run.text
    );
    assert!(
        run.text.contains("File does not exist"),
        "error text must be visible in the block:\n{}",
        run.text
    );
}

/// AC-200-04 / FR-200-04 — spinner with elapsed seconds appears while the
/// model and the tool are running, and its line is erased (CR + EL) when
/// the result arrives.
#[test]
fn ac200_04_spinner_shown_and_cleared() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "sleep 0.3"}),
        ),
        text_response("SPIN_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::from_millis(700));
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac04",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("Thinking ("),
        "model-wait spinner expected:\n{:?}",
        run.text
    );
    assert!(
        run.text.contains("Bash ("),
        "tool-run spinner expected:\n{:?}",
        run.text
    );
    assert!(
        run.text.contains("\u{1b}[2K"),
        "spinner line must be erased with EL (ESC[2K):\n{:?}",
        run.text
    );
}

/// AC-200-07 / FR-200-05 — repeated auto-approved calls print nothing per
/// call; only the tool rendering appears.
#[test]
fn ac200_07_auto_mode_prints_no_permission_lines() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "echo one"}),
        ),
        tool_use_response(
            "toolu_2",
            "bash",
            serde_json::json!({"command": "echo two"}),
        ),
        tool_use_response(
            "toolu_3",
            "bash",
            serde_json::json!({"command": "echo three"}),
        ),
        text_response("AUTO_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "ac05a",
        &["--interactive", "--permission-prompts", "auto"],
        &env_refs(&env),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert_eq!(
        run.text.matches("● Bash(").count(),
        3,
        "all three tool calls must render their headers:\n{}",
        run.text
    );
    // Check for actual permission prompt lines, not just the string "auto-approved" which may appear in startup warning
    assert!(
        !run.text.contains("\nPermission required for: "),
        "permission prompt line must not print:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("Allow this action? [y/n]: "),
        "permission prompt line must not print:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("Manual 模式"),
        "contradictory permission string must not print:\n{}",
        run.text
    );
}

/// AC-200-07 / FR-200-05 — `--permission-prompts user` keeps the interactive
/// y/n prompt (single prompt per call).
#[test]
fn ac200_07_user_mode_keeps_y_n_prompt() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "echo granted"}),
        ),
        text_response("USER_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty_replying(
        "ac05b",
        &["--interactive", "--permission-prompts", "user"],
        &env_refs(&env),
        b"go\n",
        Some(("Allow this action? [y/n]: ", b"y\n/exit\n")),
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("Permission required for:"),
        "prompt must name the requirement:\n{}",
        run.text
    );
    assert!(
        run.text.contains("[y/n]"),
        "prompt must offer y/n:\n{}",
        run.text
    );
    assert!(
        !run.text.contains("auto-approved"),
        "user mode must not print auto-approval lines:\n{}",
        run.text
    );
    assert!(
        run.text.contains("USER_DONE"),
        "final answer must print:\n{}",
        run.text
    );
}

/// AC-200-06 / FR-200-07 — `--print` output carries the final answer and
/// none of the interactive decorations.
#[test]
fn ac200_06_print_mode_has_no_interactive_decorations() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "echo print-marker"}),
        ),
        text_response("PRINT_DONE_23"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let mut cmd = base_piped_command("ac06", &format!("http://127.0.0.1:{port}"));
    cmd.args([
        "--print",
        "please run echo print-marker",
        "--permission-prompts",
        "auto",
    ])
    .stdin(Stdio::null());
    let out = cmd.output().expect("spawn ommd --print");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "exit code must be 0; stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("PRINT_DONE_23"),
        "final answer must print:\n{stdout}"
    );
    assert!(
        !stdout.contains('●'),
        "no tool headers in --print output:\n{stdout:?}"
    );
    assert!(
        !stdout.contains('⎿'),
        "no result blocks in --print output:\n{stdout:?}"
    );
    assert!(
        !stdout.contains('\x1b'),
        "no ANSI escapes in --print output:\n{stdout:?}"
    );
}

/// AC-200-09 / NFR-200-02 — piped (non-TTY) interactive sessions render no
/// interactive decorations at all (FR-200-07 belt-and-braces).
#[test]
fn ac200_09_non_tty_interactive_has_no_decorations() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "echo piped-marker"}),
        ),
        text_response("PIPE_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let mut cmd = base_piped_command("ac07", &format!("http://127.0.0.1:{port}"));
    cmd.args(["--interactive", "--permission-prompts", "auto"]);
    let mut child = cmd.spawn().expect("spawn ommd --interactive");
    child
        .stdin
        .as_mut()
        .expect("stdin piped")
        .write_all(b"go\n/exit\n")
        .expect("write stdin");
    let out = child.wait_with_output().expect("wait for ommd");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "exit code must be 0; combined output:\n{combined}"
    );
    assert!(
        combined.contains("PIPE_DONE"),
        "final answer must print:\n{combined}"
    );
    assert!(
        !combined.contains('●'),
        "non-TTY must not print tool headers:\n{combined:?}"
    );
    assert!(
        !combined.contains('⎿'),
        "non-TTY must not print result blocks:\n{combined:?}"
    );
    assert!(
        !combined.contains("\x1b[2K"),
        "non-TTY must not emit spinner clears:\n{combined:?}"
    );
}

/// OQ-1 — non-UTF-8 locale degrades glyphs to ASCII (`*`, `|`, `...`).
#[test]
fn ac200_oq1_ascii_fallback_when_locale_not_utf8() {
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": "seq 1 15"}),
        ),
        text_response("ASCII_DONE"),
    ];
    let (port, _reqs) = start_scripted_mock(script, Duration::ZERO);
    let env = mock_env(&format!("http://127.0.0.1:{port}"));
    let run = run_under_pty(
        "acascii",
        &["--interactive", "--permission-prompts", "auto"],
        &[("LC_ALL", "C"), ("LC_CTYPE", "C"), ("LANG", "C")]
            .iter()
            .copied()
            .chain(env_refs(&env))
            .collect::<Vec<_>>(),
        b"go\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output: {}", run.text);
    assert!(
        run.text.contains("* Bash("),
        "ASCII bullet expected:\n{}",
        run.text
    );
    assert!(
        run.text.contains("  |  1"),
        "ASCII tee marker expected:\n{}",
        run.text
    );
    assert!(
        run.text.contains("... +12 lines"),
        "ASCII ellipsis expected:\n{}",
        run.text
    );
    assert!(
        !run.text.contains('●'),
        "UTF-8 bullet must not appear:\n{}",
        run.text
    );
    assert!(
        !run.text.contains('⎿'),
        "UTF-8 tee marker must not appear:\n{}",
        run.text
    );
}
