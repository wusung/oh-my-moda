//! SA-008: AGENTS.md hierarchy injection (REQ-008 / FR-008-01..08) and
//! `ommd memory list` CC-compatible output (FR-008-09).
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//!
//! Acceptance criteria covered here (PM re-verifies post-deploy):
//! - AC-008-01: fixture with user + project/local layers; mock-captured system
//!   prompt of `ommd --print` contains every marker.
//! - AC-008-02: all layers missing -> exit 0, output `PONG`.
//! - AC-008-03: one unreadable layer -> ommd still starts, exactly one stderr
//!   warning line for that layer, other layers still injected.
//! - AC-008-04: session resume path (`--session-id` load) injects the same
//!   content. (The literal `--resume` flag does not exist yet; see report.)
//! - AC-008-05: injection order user -> project -> project dotdir -> local
//!   -> local dotdir, asserted on marker positions in the captured prompt.
//! - AC-008-06: `ommd memory list` on a fixture with MEMORY.md prints the
//!   index verbatim (CC-compatible); fallback scan emits CC-format lines.
//! - AC-008-07: `--print`, interactive (piped stdin), and session paths
//!   produce a byte-identical system prompt for the same fixture.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa008-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Spawn a mock Anthropic Messages API on 127.0.0.1:0 that replies with the
/// `responses` in order. Request bodies are recorded into the returned shared
/// vec so tests can assert on what the client sent.
fn start_scripted_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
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

fn system_prompts(requests: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    requests
        .lock()
        .unwrap()
        .iter()
        .map(|body| {
            let v: serde_json::Value =
                serde_json::from_str(body).expect("request body must be JSON");
            v.get("system")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

/// Fixture layout:
///   <base>/home/.claude/AGENTS.md      XYZZY-USER-444
///   <base>/repo/.git/                  (project root marker)
///   <base>/repo/AGENTS.md              XYZZY-PROJECT-111
///   <base>/repo/.claude/AGENTS.md      XYZZY-DOTDIR-222
///   <base>/repo/AGENTS.local.md        XYZZY-LOCAL-333
///   <base>/repo/.claude/AGENTS.local.md XYZZY-DOTLOCAL-555
struct Fixture {
    _base: TempDir,
    home: PathBuf,
    repo: PathBuf,
}

fn build_fixture(tag: &str) -> Fixture {
    let base = isolated_dir(tag);
    let home = base.path().join("home");
    let repo = base.path().join("repo");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(repo.join(".claude")).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(home.join(".claude").join("AGENTS.md"), "XYZZY-USER-444\n").unwrap();
    std::fs::write(repo.join("AGENTS.md"), "XYZZY-PROJECT-111\n").unwrap();
    std::fs::write(repo.join(".claude").join("AGENTS.md"), "XYZZY-DOTDIR-222\n").unwrap();
    std::fs::write(repo.join("AGENTS.local.md"), "XYZZY-LOCAL-333\n").unwrap();
    std::fs::write(
        repo.join(".claude").join("AGENTS.local.md"),
        "XYZZY-DOTLOCAL-555\n",
    )
    .unwrap();
    Fixture { _base: base, home, repo }
}

fn base_command(tag: &str, base_url: &str, home: &Path, cwd: &Path) -> (Command, TempDir) {
    let sessions = isolated_dir(&format!("{tag}-sessions"));
    let cmd = base_command_with_sessions(base_url, home, cwd, sessions.path());
    (cmd, sessions)
}

fn base_command_with_sessions(base_url: &str, home: &Path, cwd: &Path, sessions: &Path) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home)
        .env("OMMD_SESSIONS_DIR", sessions)
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn run_print(tag: &str, fx: &Fixture, port: u16) -> std::process::Output {
    let (mut cmd, _sessions) = base_command(tag, &format!("http://127.0.0.1:{port}"), &fx.home, &fx.repo);
    cmd.args(["--print", "marker 測試"])
        .output()
        .expect("spawn ommd")
}

fn markers_in(system: &str) -> Vec<(&'static str, Option<usize>)> {
    [
        "XYZZY-USER-444",
        "XYZZY-PROJECT-111",
        "XYZZY-DOTDIR-222",
        "XYZZY-LOCAL-333",
        "XYZZY-DOTLOCAL-555",
    ]
    .iter()
    .map(|m| (*m, system.find(m)))
    .collect()
}

/// AC-008-01: all five layers appear in the system prompt captured at the
/// mock, content included, for `ommd --print`.
#[test]
fn ac008_01_print_injects_all_layers() {
    let fx = build_fixture("ac01");
    let (port, requests) = start_scripted_mock(vec![text_response("pong")]);

    let output = run_print("ac01", &fx, port);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );

    let systems = system_prompts(&requests);
    assert_eq!(systems.len(), 1, "expected exactly one model request");
    let system = &systems[0];
    for (marker, pos) in markers_in(system) {
        assert!(
            pos.is_some(),
            "system prompt must contain {marker}, got:\n{system}"
        );
    }
    assert!(
        !stderr.contains("cannot read AGENTS.md layer"),
        "no warning expected when all layers are readable: {stderr}"
    );
}

/// AC-008-02: with every layer missing, `ommd --print` still exits 0 and
/// prints the model's reply.
#[test]
fn ac008_02_all_layers_missing_exits_zero() {
    let base = isolated_dir("ac02");
    let home = base.path().join("home");
    let repo = base.path().join("repo");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let fx = Fixture { _base: base, home, repo };

    let (port, _requests) = start_scripted_mock(vec![text_response("PONG")]);
    let (mut cmd, _sessions) = base_command(
        "ac02",
        &format!("http://127.0.0.1:{port}"),
        &fx.home,
        &fx.repo,
    );
    let output = cmd
        .args(["--print", "reply with exactly: PONG"])
        .output()
        .expect("spawn ommd");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "exit code must be 0, got {:?}",
        output.status.code()
    );
    assert!(
        stdout.contains("PONG"),
        "stdout must contain PONG, got: {stdout:?}"
    );
}

/// AC-008-03: an unreadable layer produces exactly one stderr warning (no
/// file content), the remaining layers are still injected, and the process
/// starts and exits normally.
#[test]
fn ac008_03_unreadable_layer_warns_once_others_load() {
    let fx = build_fixture("ac03");
    // A directory where a file is expected fails read_to_string on every
    // platform and every uid (chmod 000 is a no-op for root).
    let user_layer = fx.home.join(".claude").join("AGENTS.md");
    std::fs::remove_file(&user_layer).unwrap();
    std::fs::create_dir_all(&user_layer).unwrap();

    let (port, requests) = start_scripted_mock(vec![text_response("pong")]);
    let output = run_print("ac03", &fx, port);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "exit must be 0 with an unreadable layer, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    let warnings: Vec<&str> = stderr
        .lines()
        .filter(|l| l.contains("cannot read AGENTS.md layer"))
        .collect();
    assert_eq!(
        warnings.len(),
        1,
        "exactly one warning expected, got {warnings:?} (full stderr: {stderr})"
    );
    assert!(
        warnings[0].contains("user AGENTS.md"),
        "warning must name the failed layer: {}",
        warnings[0]
    );
    assert!(
        !warnings[0].contains("XYZZY"),
        "warning must not leak file content: {}",
        warnings[0]
    );

    let systems = system_prompts(&requests);
    let system = &systems[0];
    assert!(
        !system.contains("XYZZY-USER-444"),
        "unreadable layer must not be injected: {system}"
    );
    for marker in [
        "XYZZY-PROJECT-111",
        "XYZZY-DOTDIR-222",
        "XYZZY-LOCAL-333",
        "XYZZY-DOTLOCAL-555",
    ] {
        assert!(
            system.contains(marker),
            "remaining layer must be injected: {marker}"
        );
    }
}

/// AC-008-04: resuming a session (`--session-id` load path — the literal
/// `--resume` flag does not exist yet, see report) injects the same content.
#[test]
fn ac008_04_session_load_injects() {
    let fx = build_fixture("ac04");
    let uuid = "123e4567-e89b-12d3-a456-426655440000";
    let sessions = isolated_dir("ac04-sessions");

    let (port1, req1) = start_scripted_mock(vec![text_response("first")]);
    let first = base_command_with_sessions(
        &format!("http://127.0.0.1:{port1}"),
        &fx.home,
        &fx.repo,
        sessions.path(),
    )
    .args(["--session-id", uuid, "--print", "marker 測試"])
    .output()
    .expect("spawn ommd (create)");
    assert!(first.status.success());

    let (port2, req2) = start_scripted_mock(vec![text_response("second")]);
    let second = base_command_with_sessions(
        &format!("http://127.0.0.1:{port2}"),
        &fx.home,
        &fx.repo,
        sessions.path(),
    )
    .args(["--session-id", uuid, "--print", "marker 測試"])
    .output()
    .expect("spawn ommd (load)");
    let stderr2 = String::from_utf8_lossy(&second.stderr);
    assert!(
        second.status.success(),
        "reload must exit 0; stderr: {stderr2}"
    );
    assert!(
        stderr2.contains("(loaded)"),
        "second run must report the session as loaded; stderr: {stderr2}"
    );

    let _ = req1;
    let systems = system_prompts(&req2);
    let system = &systems[0];
    for (marker, pos) in markers_in(system) {
        assert!(
            pos.is_some(),
            "resumed session must inject {marker}, got:\n{system}"
        );
    }
}

/// AC-008-05: marker positions in the captured system prompt follow the fixed
/// order user -> project -> project dotdir -> local -> local dotdir.
#[test]
fn ac008_05_injection_order() {
    let fx = build_fixture("ac05");
    let (port, requests) = start_scripted_mock(vec![text_response("pong")]);
    let output = run_print("ac05", &fx, port);
    assert!(output.status.success());

    let systems = system_prompts(&requests);
    let system = &systems[0];
    let pos = |m: &str| {
        system
            .find(m)
            .unwrap_or_else(|| panic!("missing {m} in:\n{system}"))
    };
    let ordered = [
        pos("XYZZY-USER-444"),
        pos("XYZZY-PROJECT-111"),
        pos("XYZZY-DOTDIR-222"),
        pos("XYZZY-LOCAL-333"),
        pos("XYZZY-DOTLOCAL-555"),
    ];
    assert!(
        ordered.windows(2).all(|w| w[0] < w[1]),
        "injection order must be user < project < .claude/AGENTS.md < AGENTS.local.md < .claude/AGENTS.local.md; got {ordered:?}\n{system}"
    );
    // Marker wrappers carry the layer tag and absolute path (FR-008-08).
    assert!(system.contains("<!-- user AGENTS.md: "));
    assert!(system.contains("<!-- /user AGENTS.md -->"));
    assert!(system.contains("<!-- project .claude/AGENTS.md: "));
    assert!(system.contains("<!-- local .claude/AGENTS.local.md: "));
}

/// AC-008-06: `ommd memory list` on a directory whose MEMORY.md exists prints
/// the index verbatim; without MEMORY.md it falls back to CC-format lines.
#[test]
fn ac008_06_memory_list_prints_memory_md() {
    let home = isolated_dir("ac06-home");
    let mem_dir = home
        .path()
        .join(".claude")
        .join("projects")
        .join("myproj")
        .join("memory");
    std::fs::create_dir_all(&mem_dir).unwrap();
    let index = "- [note-one](note-one.md) — 第一則筆記\n- [note-two](note-two.md) — 第二則筆記\n";
    std::fs::write(mem_dir.join("MEMORY.md"), index).unwrap();

    let output = Command::new(BIN)
        .env("HOME", home.path())
        .env_remove("OMMD_MEMORY_DIR")
        .args(["memory", "list", "--project", "myproj"])
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        stdout.as_ref(),
        index,
        "memory list must print the MEMORY.md index verbatim"
    );

    // Fallback: no MEMORY.md -> scan files and emit CC-format lines.
    let mem_dir2 = home
        .path()
        .join(".claude")
        .join("projects")
        .join("myproj2")
        .join("memory");
    std::fs::create_dir_all(&mem_dir2).unwrap();
    std::fs::write(
        mem_dir2.join("alpha.md"),
        "---\nname: alpha\ndescription: alpha desc\nmetadata:\n  node_type: memory\n  type: reference\n---\nbody\n",
    )
    .unwrap();
    let output2 = Command::new(BIN)
        .env("HOME", home.path())
        .env_remove("OMMD_MEMORY_DIR")
        .args(["memory", "list", "--project", "myproj2"])
        .output()
        .expect("spawn ommd");
    let stdout2 = String::from_utf8_lossy(&output2.stdout);
    assert!(
        output2.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output2.stderr)
    );
    assert!(
        stdout2.contains("- [alpha](alpha.md) — alpha desc"),
        "fallback output must be CC-format, got: {stdout2:?}"
    );
}

/// AC-008-07: `--print`, interactive (piped stdin) and session paths produce
/// the same system prompt for the same fixture.
#[test]
fn ac008_07_three_paths_inject_identically() {
    let fx = build_fixture("ac07");

    // Path 1: --print
    let (port1, req1) = start_scripted_mock(vec![text_response("ok")]);
    let (mut cmd1, _sessions1) = base_command(
        "ac07a",
        &format!("http://127.0.0.1:{port1}"),
        &fx.home,
        &fx.repo,
    );
    let out1 = cmd1
        .args(["--print", "marker 測試"])
        .output()
        .expect("spawn ommd --print");
    assert!(out1.status.success());

    // Path 2: interactive loop with piped stdin (stdin is not a TTY, so the
    // process would exit 2 without --interactive; the flag is the supported
    // way to drive the interactive loop non-interactively).
    let (port2, req2) = start_scripted_mock(vec![text_response("ok")]);
    let (mut cmd2, _sessions2) = base_command(
        "ac07b",
        &format!("http://127.0.0.1:{port2}"),
        &fx.home,
        &fx.repo,
    );
    let mut child = cmd2
        .arg("--interactive")
        .spawn()
        .expect("spawn ommd --interactive");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all("marker 測試\n".as_bytes())
        .expect("write to stdin");
    let out2 = child.wait_with_output().expect("wait for ommd");
    assert!(
        out2.status.success(),
        "interactive path must exit 0; stderr: {}",
        String::from_utf8_lossy(&out2.stderr)
    );

    // Path 3: session load (`--session-id`) + --print
    let (port3, req3) = start_scripted_mock(vec![text_response("ok")]);
    let uuid = "123e4567-e89b-12d3-a456-426655440001";
    let (mut cmd3, _sessions3) = base_command(
        "ac07c",
        &format!("http://127.0.0.1:{port3}"),
        &fx.home,
        &fx.repo,
    );
    let out3 = cmd3
        .args(["--session-id", uuid, "--print", "marker 測試"])
        .output()
        .expect("spawn ommd --session-id");
    assert!(out3.status.success());

    // REQ-197-03：系統提示詞會注入 scratchpad 說明段，其中的 session UUID
    // 隨機產生（--print 與 interative 各自不同），與 AGENTS.md 註記無關；
    // 比對三條路徑前先移除該行，僅驗證 AGENTS.md 內容位元組相同。
    let strip_scratchpad = |prompt: &str| {
        prompt
            .lines()
            .filter(|line| !line.starts_with("Scratchpad: "))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let sys1 = strip_scratchpad(&system_prompts(&req1).remove(0));
    let sys2 = strip_scratchpad(&system_prompts(&req2).remove(0));
    let sys3 = strip_scratchpad(&system_prompts(&req3).remove(0));
    for marker in [
        "XYZZY-USER-444",
        "XYZZY-PROJECT-111",
        "XYZZY-DOTDIR-222",
        "XYZZY-LOCAL-333",
        "XYZZY-DOTLOCAL-555",
    ] {
        assert!(sys1.contains(marker), "--print missing {marker}");
        assert!(sys2.contains(marker), "interactive missing {marker}");
        assert!(sys3.contains(marker), "session path missing {marker}");
    }
    assert_eq!(sys1, sys2, "--print and interactive system prompts differ");
    assert_eq!(sys1, sys3, "--print and session-load system prompts differ");
}
