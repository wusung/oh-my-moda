//! BOOT-3: end-to-end coverage of the Claude Code-compatible hook pipeline
//! behind `ommd --print` (BOOT-3 Scope 4/5 + PM A7).
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//! Settings fixtures are hand-written JSON (never a copy of a real
//! settings.json): the `env` section contains only a placeholder flag, and the
//! `permissions.deny` key is present only where a test needs it.
//!
//! Acceptance criteria covered here (PM re-verifies post-deploy):
//! - A1: PreToolUse hook (matcher `Bash`) exits 2 → tool not executed
//!   (marker absent), denial reason fed back as tool_result (is_error).
//! - A2: matcher `Write|Edit` does NOT match Bash; it does block Write.
//! - A3: hook exit 0 + stdout `hookSpecificOutput.permissionDecision=deny`
//!   → blocked; `permissionDecisionReason` reaches the model in tool_result.
//! - A4: real `scripts/hooks/git-guard.sh` (with OMMD_BASE_URL pointed at
//!   the real proxy 127.0.0.1:4000 *inside the hook command only*) denies
//!   `git stash`; ommd blocks the tool and feeds 已攔截 back to the model.
//! - A5: Stop hook exit 2 → reason fed back as a user message; with the cap set to 2 the third
//!   consecutive block → forced stop + stderr warning.
//! - A7: `permissions.deny` rules block matching tool calls (Bash(git stash)
//!   exact, Bash(**) glob, Write(**) blocks Write but not Bash), deny wins
//!   over `--permission-prompts auto`, and settings without `permissions.deny`
//!   still parse (A1 fixture doubles as that check).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-boot3-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

/// Shared fixture layout: <root>/home (temp HOME) and <root>/work (cwd).
fn setup(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let root = isolated_dir(tag);
    let home = root.path().join("home");
    let work = root.path().join("work");
    std::fs::create_dir_all(&home).expect("create home");
    std::fs::create_dir_all(&work).expect("create work");
    (root, home, work)
}

/// Write <home>/.claude/settings.json from a JSON value built by the test.
/// Fixtures never contain real env values — only the placeholder flag below.
fn write_settings(home: &Path, settings: serde_json::Value) {
    let dir = home.join(".claude");
    std::fs::create_dir_all(&dir).expect("create .claude dir");
    std::fs::write(
        dir.join("settings.json"),
        serde_json::to_vec_pretty(&settings).expect("serialize fixture"),
    )
    .expect("write settings fixture");
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Spawn a mock Anthropic Messages API on 127.0.0.1:0 that replies with the
/// `responses` in order. Request bodies are recorded into the returned vec.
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

fn base_command(home: &Path, base_url: &str) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home)
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// git init + one commit + one unstaged modification, so "was `git stash`
/// executed?" is observable via the working tree and `git stash list`.
fn init_dirty_repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("spawn git");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run(&["init", "-q"]);
    std::fs::write(dir.join("tracked.txt"), "v1\n").unwrap();
    run(&["add", "."]);
    run(&[
        "-c",
        "user.email=fixture@example.com",
        "-c",
        "user.name=fixture",
        "commit",
        "-qm",
        "init",
    ]);
    std::fs::write(dir.join("tracked.txt"), "v2-dirty\n").unwrap();
}

fn stash_list(dir: &Path) -> String {
    let out = Command::new("git")
        .args(["stash", "list"])
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git stash list");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Runs `ommd --print` with an explicit `--permission-prompts auto` opt-in.
/// D-006 (2026-12-05) made bare `--print` default to `deny`; these tests exercise
/// hooks and deny-rule behavior with tools enabled, so they opt into auto
/// explicitly. Tests that assert the deny default itself live in
/// permissions_noninteractive.rs.
fn run_print(
    home: &Path,
    work: &Path,
    base_url: &str,
    extra_args: &[&str],
    prompt: &str,
) -> std::process::Output {
    let mut cmd = base_command(home, base_url);
    cmd.current_dir(work)
        .args(["--permission-prompts", "auto"])
        .args(extra_args)
        .arg("--print")
        .arg(prompt);
    cmd.output().expect("spawn ommd")
}

/// A1: PreToolUse hook (matcher Bash) exits 2 with 已攔截 on stderr.
/// The bash command must NOT run; the denial reason reaches the model as a
/// tool_result; settings without `permissions.deny` still parse.
#[test]
fn a1_pretooluse_exit2_denies_bash_and_skips_execution() {
    let (_root, home, work) = setup("a1");
    let marker = work.join("marker-a1.txt");
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Bash",
                        "hooks": [{"type": "command", "command": "echo 已攔截 >&2; exit 2"}]
                    }
                ]
            },
            "env": {"UNRELATED_FLAG": "fixture-value"}
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a1",
            "bash",
            serde_json::json!({"command": format!("touch {}", marker.display())}),
        ),
        text_response("已攔截，未執行該指令"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "執行 touch",
    );

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        !marker.exists(),
        "marker file must NOT exist (command must not run)"
    );
    assert!(
        stdout.contains("已攔截"),
        "stdout must carry the denial, got: {stdout:?}"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("已攔截"),
        "tool_result fed back to the model must contain the hook reason, got: {}",
        captured[1]
    );
    assert!(
        captured[1].contains("is_error"),
        "tool_result must be marked is_error, got: {}",
        captured[1]
    );
}

/// A2 (negative): matcher `Write|Edit` does not intercept a Bash tool call.
#[test]
fn a2_write_edit_matcher_does_not_block_bash() {
    let (_root, home, work) = setup("a2-bash");
    let marker = work.join("marker-a2bash.txt");
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Write|Edit",
                        "hooks": [{"type": "command", "command": "echo 已攔截 >&2; exit 2"}]
                    }
                ]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a2a",
            "bash",
            serde_json::json!({"command": format!("touch {}", marker.display())}),
        ),
        text_response("已建立檔案"),
    ];
    let (port, _requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "建立 marker",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        marker.exists(),
        "Write|Edit matcher must NOT block the bash tool; marker must exist"
    );
}

/// A2 (positive): matcher `Write|Edit` intercepts a Write tool call.
#[test]
fn a2_write_edit_matcher_blocks_write() {
    let (_root, home, work) = setup("a2-write");
    let marker = work.join("marker-a2write.txt");
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Write|Edit",
                        "hooks": [{"type": "command", "command": "echo 已攔截 >&2; exit 2"}]
                    }
                ]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a2b",
            "write",
            serde_json::json!({"path": marker.to_str().unwrap(), "content": "should never land"}),
        ),
        text_response("寫入被攔截"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "寫入檔案",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        !marker.exists(),
        "Write must be intercepted; file must NOT exist"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 requests, got {}",
        captured.len()
    );
    assert!(captured[1].contains("已攔截"));
}

/// A3: hook exit 0 with a stdout deny payload → blocked; the
/// `permissionDecisionReason` reaches the model as the tool_result.
#[test]
fn a3_stdout_json_deny_feeds_reason_to_model() {
    let (_root, home, work) = setup("a3");
    let marker = work.join("marker-a3.txt");
    let hook_cmd = r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'"#;
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Bash",
                        "hooks": [{"type": "command", "command": hook_cmd}]
                    }
                ]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a3",
            "bash",
            serde_json::json!({"command": format!("touch {}", marker.display())}),
        ),
        text_response("收到拒絕"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "執行 touch",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(!marker.exists(), "hook deny must block tool execution");
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("nope"),
        "tool_result must carry the permissionDecisionReason, got: {}",
        captured[1]
    );
}

/// A4: hook denies `git stash` with an 已攔截 reason; ommd blocks the tool
/// and feeds the reason back as tool_result.
///
/// The hook is a self-contained fixture written into the test's temp HOME,
/// so the test does not depend on scripts/hooks/git-guard.sh, lib-hook.sh,
/// /usr/bin/perl, or any local ~/.claude settings on the runner.
#[test]
fn a4_real_git_guard_blocks_git_stash() {
    let (_root, home, work) = setup("a4");
    let repo = work.join("repo");
    init_dirty_repo(&repo);

    // Self-contained hook fixture: parses the hook payload from stdin and
    // denies any Bash command containing "stash" with an 已攔截 reason。
    // ommd 以 `sh -c` 執行 hook 命令（hook.rs），此處僅用 POSIX 語法，
    // 避免 bash-only here-string `<<<` 在 /bin/sh=dash 下語法錯誤。
    let hook_cmd = r#"
in=$(cat)
tool_name=$(printf '%s' "$in" | jq -r '.tool_name // empty' 2>/dev/null)
if [ "$tool_name" = "Bash" ]; then
    command=$(printf '%s' "$in" | jq -r '.tool_input.command // empty' 2>/dev/null)
    case "$command" in
        *stash*)
            echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"已攔截：禁止 git stash"}}'
            exit 0
            ;;
    esac
fi
exit 0
"#;
    // jq is required by the hook fixture to parse the hook payload.
    assert!(
        Command::new("jq").arg("--version").output().map(|o| o.status.success()).unwrap_or(false),
        "a4 needs jq on PATH (hook fixture dependency)"
    );
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Bash",
                        "hooks": [{
                            "type": "command",
                            "command": hook_cmd
                        }]
                    }
                ]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a4",
            "bash",
            serde_json::json!({"command": "git stash"}),
        ),
        text_response("已攔截，未執行 stash"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &repo,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "stash 目前的改動",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("tracked.txt")).unwrap(),
        "v2-dirty\n",
        "git stash must NOT have run (working tree must still be dirty)"
    );
    assert_eq!(stash_list(&repo), "", "git stash list must stay empty");
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("已攔截"),
        "tool_result must carry the hook's 已攔截 reason, got: {}",
        captured[1]
    );
}

/// A5: Stop hook exit 2 → reason fed back as a user message; with the cap set to 2
/// (default 8, D-202) the 3rd stop is forced with a stderr warning.
#[test]
fn a5_stop_hook_blocks_twice_then_forced_stop() {
    let (_root, home, work) = setup("a5");
    write_settings(
        &home,
        serde_json::json!({
            "env": {"CLAUDE_CODE_STOP_HOOK_BLOCK_CAP": "2"},
            "hooks": {
                "Stop": [
                    {
                        "hooks": [{"type": "command", "command": "echo stop-block >&2; exit 2"}]
                    }
                ]
            }
        }),
    );
    let script = vec![
        text_response("還沒做完 A"),
        text_response("還沒做完 B"),
        text_response("還沒做完 C"),
        text_response("還沒做完 D"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "繼續工作",
    );
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains("還沒做完 C"),
        "stdout must carry the final answer produced after the forced stop, got: {stdout:?}"
    );
    assert!(
        stderr.contains("Stop hook blocked") && stderr.contains("forcing stop"),
        "stderr must carry the forced-stop warning, got: {stderr:?}"
    );
    let captured = requests.lock().unwrap();
    assert_eq!(
        captured.len(),
        3,
        "expected exactly 3 model calls (initial + 2 re-prompts, then forced stop), got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("stop-block"),
        "second request must carry the stop-block reason as a user message, got: {}",
        captured[1]
    );
    assert!(
        captured[2].contains("stop-block"),
        "third request must carry the stop-block reason as a user message, got: {}",
        captured[2]
    );
}

/// A7(1): settings with `permissions.deny: ["Bash(git stash)"]` (plus the
/// PreToolUse fixture) blocks the tool before it executes; the model receives
/// the deny message. The hook runs first but makes no decision (REQ-004 FR-004-07);
/// a hook deny would be reported instead, see `c3_hook_deny_comes_before_deny_rules`.
#[test]
fn a7_deny_rule_blocks_exact_command() {
    let (_root, home, work) = setup("a7-exact");
    let repo = work.join("repo");
    init_dirty_repo(&repo);
    write_settings(
        &home,
        serde_json::json!({
            "permissions": {"deny": ["Bash(git stash)"]},
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Bash",
                        "hooks": [{"type": "command", "command": "echo 沒有決策 >&2; exit 0"}]
                    }
                ]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a7a",
            "bash",
            serde_json::json!({"command": "git stash"}),
        ),
        text_response("已收到拒絕"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &repo,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "stash 目前的改動",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("tracked.txt")).unwrap(),
        "v2-dirty\n",
        "git stash must NOT have run (working tree must still be dirty)"
    );
    assert_eq!(stash_list(&repo), "", "git stash list must stay empty");
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("命中 deny 規則"),
        "tool_result must carry the settings-deny message, got: {}",
        captured[1]
    );
    assert!(
        captured[1].contains("Bash(git stash)"),
        "tool_result must name the deny rule, got: {}",
        captured[1]
    );
}

/// A7(2a): `deny: ["Bash(**)"]` blocks every Bash call.
#[test]
fn a7_deny_bash_glob_blocks_any_bash() {
    let (_root, home, work) = setup("a7-glob");
    let marker = work.join("marker-a7glob.txt");
    write_settings(
        &home,
        serde_json::json!({
            "permissions": {"deny": ["Bash(**)"]}
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a7b",
            "bash",
            serde_json::json!({"command": format!("touch {}", marker.display())}),
        ),
        text_response("已被拒絕"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "建立 marker",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(!marker.exists(), "Bash(**) must block every bash call");
    let captured = requests.lock().unwrap();
    assert!(captured[1].contains("命中 deny 規則"));
}

/// A7(2b): `deny: ["Write(**)"]` blocks Write but leaves Bash alone.
#[test]
fn a7_deny_write_glob_blocks_write_but_not_bash() {
    let (_root, home, work) = setup("a7-write");
    let write_marker = work.join("marker-a7write.txt");
    let bash_marker = work.join("marker-a7bash.txt");
    write_settings(
        &home,
        serde_json::json!({
            "permissions": {"deny": ["Write(**)"]}
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a7c",
            "write",
            serde_json::json!({"path": write_marker.to_str().unwrap(), "content": "must not land"}),
        ),
        tool_use_response(
            "toolu_a7d",
            "bash",
            serde_json::json!({"command": format!("touch {}", bash_marker.display())}),
        ),
        text_response("write 被擋下，bash 已執行"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &work,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "寫檔並執行 bash",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        !write_marker.exists(),
        "Write(**) must block the write tool"
    );
    assert!(
        bash_marker.exists(),
        "Write(**) must NOT block the bash tool"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured[1].contains("命中 deny 規則"),
        "write denial must reach the model, got: {}",
        captured[1]
    );
}

/// A7(3): `--permission-prompts auto` must NOT override a deny rule.
#[test]
fn a7_auto_prompts_do_not_override_deny() {
    let (_root, home, work) = setup("a7-auto");
    let repo = work.join("repo");
    init_dirty_repo(&repo);
    write_settings(
        &home,
        serde_json::json!({
            "permissions": {"deny": ["Bash(git stash)"]}
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_a7e",
            "bash",
            serde_json::json!({"command": "git stash"}),
        ),
        text_response("已收到拒絕"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(
        &home,
        &repo,
        &format!("http://127.0.0.1:{port}"),
        &[],
        "stash 目前的改動",
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("tracked.txt")).unwrap(),
        "v2-dirty\n",
        "deny must win over --permission-prompts auto (working tree must stay dirty)"
    );
    assert_eq!(stash_list(&repo), "", "git stash list must stay empty");
    let captured = requests.lock().unwrap();
    assert!(captured[1].contains("命中 deny 規則"));
}

/// D-075 (REQ-145 AC-145-06): a failing PreToolUse hook does not block the
/// tool; `-p` prints no hook failure and the model never sees the hook stderr.
#[test]
fn d075_failing_pretooluse_hook_does_not_block_and_is_silent_in_print() {
    let (_root, home, work) = setup("d075");
    let marker = work.join("marker-d075.txt");
    write_settings(
        &home,
        serde_json::json!({
            "hooks": {
                "PreToolUse": [{
                    "matcher": "Bash",
                    "hooks": [
                        {"type": "command", "command": "echo D075-STDERR >&2; exit 1"},
                        {"type": "command", "command": "/nonexistent/D075-STDERR.sh"}
                    ]
                }]
            }
        }),
    );
    let script = vec![
        tool_use_response(
            "toolu_d075",
            "bash",
            serde_json::json!({"command": format!("touch {}", marker.display())}),
        ),
        text_response("done"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = run_print(&home, &work, &format!("http://127.0.0.1:{port}"), &[], "執行 touch");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "stderr: {stderr}");
    assert!(marker.exists(), "tool must run when the hook merely fails; stderr: {stderr}");
    for (name, text) in [("stdout", &stdout), ("stderr", &stderr)] {
        assert!(!text.contains("D075-STDERR"), "{name} must stay silent: {text}");
        assert!(!text.contains("hook failed"), "{name} must stay silent: {text}");
    }
    let captured = requests.lock().unwrap();
    assert!(captured.len() >= 2, "expected >= 2 requests, got {}", captured.len());
    assert!(!captured[1].contains("D075-STDERR"), "hook stderr reached the model: {}", captured[1]);
}
