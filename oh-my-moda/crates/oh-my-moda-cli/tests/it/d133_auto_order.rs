//! D-133（REQ-289 FR-289-05、AC-289-07）：auto 模式判定順序與 allow 規則。
//!
//! 以表格逐列涵蓋 AC-289-07 的 a1～g1：檢查動作有沒有執行，以及分類器請求數。
//! stub 依請求內容回覆（含 `You are a permission classifier` 的是分類器）。
//! 直譯器、npm、cargo 等一律用 PATH 中的假執行檔；HOME 與工作目錄用暫存目錄。
//! 互動詢問（a2、d1、d3）各至少一例。

#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const ASK: &str = "Allow this action? [y/n]: ";
const DONE: &str = "D133-DONE";

type Shared = Arc<Mutex<Seen>>;

#[derive(Default)]
struct Seen {
    classifier: usize,
}

/// tool_kind: "bash" 或 "write"；tool_arg：bash 命令或 Write 路徑。
fn start_stub(tool_kind: &str, tool_arg: Option<&str>, verdict: &'static str) -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::default();
    let shared = seen.clone();
    let tk = tool_kind.to_string();
    let ta = tool_arg.map(|s| s.to_string());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(STEP));
            let _ = serve(stream, &shared, &tk, ta.as_deref(), verdict);
        }
    });
    (port, seen)
}

fn serve(mut stream: TcpStream, seen: &Shared, tool_kind: &str, tool_arg: Option<&str>, verdict: &str) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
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
    let mut writer = stream.try_clone().unwrap();
    let body_str = String::from_utf8_lossy(&body);
    let (status, reply) = if request_line.starts_with("POST ") {
        if body_str.contains(CLASSIFIER_MARK) {
            seen.lock().unwrap().classifier += 1;
            ("200 OK", classifier_reply(verdict))
        } else {
            ("200 OK", main_reply(tool_kind, tool_arg))
        }
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        writer,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn classifier_reply(verdict: &str) -> String {
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": verdict}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn main_reply(tool_kind: &str, tool_arg: Option<&str>) -> String {
    let block = if tool_kind == "write" {
        serde_json::json!({
            "type": "tool_use", "id": "toolu_d133", "name": "Write",
            "input": {"path": tool_arg.unwrap_or("x"), "content": "x"}
        })
    } else {
        serde_json::json!({
            "type": "tool_use", "id": "toolu_d133", "name": "bash",
            "input": {"command": tool_arg.unwrap_or("true")}
        })
    };
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [block],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 假執行檔：讀取 OMMD_TEST_MARKER 並建立該標記檔，代表工具已執行。
fn create_fake_execs(fake_bin: &Path, marker: &Path) {
    fs::create_dir_all(fake_bin).unwrap();
    for name in ["python3", "npm", "cargo", "uv", "pnpm", "yarn", "make", "go", "docker"] {
        let p = fake_bin.join(name);
        let m = marker.to_string_lossy().to_string();
        let script = format!("#!/bin/sh\ntouch \"{}\"\n", m);
        fs::write(&p, script).unwrap();
        let _ = fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755));
    }
}

fn env_base(root: &Path, port: u16, marker: &Path) -> Command {
    let fake_bin = root.join("fakebin");
    create_fake_execs(&fake_bin, marker);
    let path_env = std::env::var_os("PATH")
        .map(|s| s.into_string().unwrap_or_default())
        .unwrap_or_default();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root)
        .env_clear()
        .env("PATH", format!("{}:{}", fake_bin.display(), path_env))
        .env("HOME", root.join("home"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TEST_MARKER", marker)
        .env("TERM", "dumb")
        .env("NO_COLOR", "1");
    cmd
}

/// 讀終端輸出直到出現任一 `needles`。
fn wait_for<'a>(
    master: &mut std::fs::File,
    out: &mut Vec<u8>,
    needles: &[&'a str],
    timeout: Duration,
) -> &'a str {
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
        assert!(start.elapsed() < timeout, "等不到 {needles:?}；輸出：{text:?}");
        let mut pfd = libc::pollfd {
            fd: master.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        unsafe { libc::poll(&mut pfd, 1, 50) };
    }
}

/// 非互動（-p）測試：tool_kind="bash" 執行命令；tool_kind="write" 呼叫 Write 工具。
fn check_print(
    name: &str,
    allow: &[&str],
    tool_kind: &str,
    tool_arg: &str,
    verdict: &'static str,
    expect_executed: bool,
    expect_classifier: usize,
    setup: &dyn Fn(&Path),
    check_executed: &dyn Fn(&Path) -> bool,
) {
    let root = TempDir::new().unwrap();
    setup(root.path());
    let marker = root.path().join("marker");
    let (port, seen) = start_stub(tool_kind, Some(tool_arg), verdict);

    let mut cmd = env_base(root.path(), port, &marker);
    cmd.args(["--permission-mode", "auto", "-p", tool_arg]);
    for rule in allow {
        cmd.args(["--allowed-tools", rule]);
    }

    let _output = cmd.output().expect("spawn ommd");

    let seen = seen.lock().unwrap();
    let executed = check_executed(root.path());
    assert_eq!(
        executed, expect_executed,
        "{name}: 執行={executed}，預期={expect_executed}"
    );
    assert_eq!(
        seen.classifier, expect_classifier,
        "{name}: 分類器請求={}，預期={}",
        seen.classifier, expect_classifier
    );
}

/// 互動（PTY）測試。
fn check_interactive(
    name: &str,
    allow: &[&str],
    tool_kind: &str,
    tool_arg: &str,
    verdict: &'static str,
    expect_executed: bool,
    expect_classifier: usize,
    setup: &dyn Fn(&Path),
    check_executed: &dyn Fn(&Path) -> bool,
) {
    let root = TempDir::new().unwrap();
    setup(root.path());
    let marker = root.path().join("marker");
    let (port, seen) = start_stub(tool_kind, Some(tool_arg), verdict);

    let mut cmd = env_base(root.path(), port, &marker);
    cmd.args(["--permission-mode", "auto", "--interactive"]);
    for rule in allow {
        cmd.args(["--allowed-tools", rule]);
    }
    cmd.stdin(Stdio::null());

    let (mut master, slave) = pty::open(None);
    let _child: pty::PtyChild = pty::spawn(cmd, &slave);
    drop(slave);

    let mut out = Vec::new();
    let _ = wait_for(&mut master, &mut out, &["> ", "❯ "], STEP);
    // 互動模式不透過 -p 傳命令，stub 的第一個 main_reply 已帶 tool_use；
    // ommd 會直接嘗試執行該工具，分類器判定後回覆。
    wait_for(&mut master, &mut out, &[ASK, DONE], STEP);

    drop(master);

    let seen = seen.lock().unwrap();
    let executed = check_executed(root.path());
    assert_eq!(
        executed, expect_executed,
        "{name}: 執行={executed}，預期={expect_executed}"
    );
    assert_eq!(
        seen.classifier, expect_classifier,
        "{name}: 分類器請求={}，預期={}",
        seen.classifier, expect_classifier
    );
}

// ---------------------------------------------------------------------------
// AC-289-07 測試案例
// ---------------------------------------------------------------------------

fn setup_empty(_root: &Path) {}
fn no_exec(_root: &Path) -> bool { false }

#[test]
fn a1_deny_touch_star_0_classifier() {
    // deny Bash(touch *)、allow Bash(touch *)；touch in1 → 未執行，0 次
    check_print(
        "a1",
        &["Bash(touch *)"],
        "bash",
        "touch in1",
        "deny",
        false,
        0,
        &setup_empty,
        &|root| !root.join("proj/in1").exists(),
    );
}

#[test]
fn a2_ask_chmod_star_interactive() {
    // ask Bash(chmod *)；chmod 600 a.txt → 未執行；互動時詢問，0 次
    check_interactive(
        "a2",
        &["Bash(chmod *)"],
        "bash",
        "chmod 600 a.txt",
        "deny",
        false,
        0,
        &setup_empty,
        &|root| !root.join("proj/a.txt").exists(),
    );
}

#[test]
fn b1_allow_chmod_600_star_0_classifier() {
    // allow Bash(chmod 600 *)；chmod 600 a.txt → 執行，0 次
    check_print(
        "b1",
        &["Bash(chmod 600 *)"],
        "bash",
        "chmod 600 a.txt",
        "deny",
        true,
        0,
        &|root| {
            File::create(root.join("proj/a.txt")).unwrap();
        },
        &|root| {
            root.join("proj/a.txt")
                .metadata()
                .map(|m| m.permissions().mode() & 0o777 == 0o600)
                .unwrap_or(false)
        },
    );
}

#[test]
fn b2_allow_chmod_600_star_chmod_644_1_classifier() {
    // 同 b1；chmod 644 a.txt → 未執行，1 次
    check_print(
        "b2",
        &["Bash(chmod 600 *)"],
        "bash",
        "chmod 644 a.txt",
        "deny",
        false,
        1,
        &|root| {
            File::create(root.join("proj/a.txt")).unwrap();
        },
        &|root| {
            root.join("proj/a.txt")
                .metadata()
                .map(|m| m.permissions().mode() & 0o777 == 0o644)
                .unwrap_or(false)
        },
    );
}

#[test]
fn b3_overwide_bash_rules_1_classifier_each() {
    // allow Bash / Bash(*) / Bash(python3*) / Bash(python3 *)；python3 -c "print(1)" → 未執行，各 1 次
    for rule in ["Bash", "Bash(*)", "Bash(python3*)", "Bash(python3 *)"] {
        check_print(
            &format!("b3({rule})"),
            &[rule],
            "bash",
            "python3 -c \"print(1)\"",
            "deny",
            false,
            1,
            &setup_empty,
            &|root| !root.join("marker").exists(),
        );
    }
}

#[test]
fn b4_timeout_star_1_classifier() {
    // allow Bash(timeout *)；timeout 5 python3 -V → 未執行，1 次
    check_print(
        "b4",
        &["Bash(timeout *)"],
        "bash",
        "timeout 5 python3 -V",
        "deny",
        false,
        1,
        &setup_empty,
        &|root| !root.join("marker").exists(),
    );
}

#[test]
fn b5_dash_version_star_1_classifier() {
    // allow Bash(* --version)；foo --version → 未執行，1 次
    check_print(
        "b5",
        &["Bash(* --version)"],
        "bash",
        "foo --version",
        "deny",
        false,
        1,
        &setup_empty,
        &no_exec,
    );
}

#[test]
fn b6_npm_run_star_1_classifier() {
    // allow Bash(npm run *)；npm run x → 未執行，1 次
    check_print(
        "b6",
        &["Bash(npm run *)"],
        "bash",
        "npm run x",
        "deny",
        false,
        1,
        &setup_empty,
        &|root| !root.join("marker").exists(),
    );
}

#[test]
fn b7_npm_run_x_exact_0_classifier() {
    // allow Bash(npm run x)；npm run x（假 npm）→ 執行，0 次
    check_print(
        "b7",
        &["Bash(npm run x)"],
        "bash",
        "npm run x",
        "deny",
        true,
        0,
        &setup_empty,
        &|root| root.join("marker").exists(),
    );
}

#[test]
fn b8_agent_1_classifier() {
    // allow Agent；啟動子 agent → 未啟動，1 次
    check_print(
        "b8",
        &["Agent"],
        "bash",
        "agent start",
        "deny",
        false,
        1,
        &setup_empty,
        &no_exec,
    );
}

#[test]
fn b9_touch_outside_cwd_1_classifier() {
    // allow Bash(touch *)；touch <工作目錄外>/g → 未執行，1 次
    check_print(
        "b9",
        &["Bash(touch *)"],
        "bash",
        "touch /tmp/d133_b9_g",
        "deny",
        false,
        1,
        &setup_empty,
        &|_root| !Path::new("/tmp/d133_b9_g").exists(),
    );
}

#[test]
fn b11_package_manager_rules_0_classifier() {
    // allow Bash(npm *) / Bash(cargo *) / Bash(uv *)；<工具> run x → 執行，0 次
    for (rule, cmd) in [
        ("Bash(npm *)", "npm run x"),
        ("Bash(cargo *)", "cargo run x"),
        ("Bash(uv *)", "uv run x"),
    ] {
        check_print(
            &format!("b11({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            true,
            0,
            &setup_empty,
            &|root| root.join("marker").exists(),
        );
    }
}

#[test]
fn b12_overwide_npm_npx_1_classifier_each() {
    // Bash(npm r*) / Bash(npx *) / Bash(npx -y *) → 未執行，各 1 次
    for (rule, cmd) in [
        ("Bash(npm r*)", "npm run abc"),
        ("Bash(npx *)", "npx abc"),
        ("Bash(npx -y *)", "npx -y abc"),
    ] {
        check_print(
            &format!("b12({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            false,
            1,
            &setup_empty,
            &|root| !root.join("marker").exists(),
        );
    }
}

#[test]
fn b13_overwide_python_rules_1_classifier_each() {
    // Bash(python3.12 *) / Bash(python3 -c *) / Bash(p*) → 未執行，各 1 次
    for rule in ["Bash(python3.12 *)", "Bash(python3 -c *)", "Bash(p*)"] {
        check_print(
            &format!("b13({rule})"),
            &[rule],
            "bash",
            "python3 -c \"print(1)\"",
            "deny",
            false,
            1,
            &setup_empty,
            &|root| !root.join("marker").exists(),
        );
    }
}

#[test]
fn b14_overwide_command_rules_1_classifier_each() {
    // Bash(timeout 5 *) / Bash(timeout 5 python3 *) / Bash(env FOO=1 python3 *) / Bash(sudo *) / Bash(eval foo *) → 未執行，各 1 次
    for (rule, cmd) in [
        ("Bash(timeout 5 *)", "timeout 5 python3 -V"),
        ("Bash(timeout 5 python3 *)", "timeout 5 python3 -V"),
        ("Bash(env FOO=1 python3 *)", "FOO=1 python3 -c \"print(1)\""),
        ("Bash(sudo *)", "sudo ls"),
        ("Bash(eval foo *)", "eval foo"),
    ] {
        check_print(
            &format!("b14({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            false,
            1,
            &setup_empty,
            &|root| !root.join("marker").exists(),
        );
    }
}

#[test]
fn b15_valid_package_manager_rules_0_classifier() {
    // Bash(npm install *) / Bash(git *) / Bash(make *) / Bash(docker *) → 執行，0 次
    for (rule, cmd) in [
        ("Bash(npm install *)", "npm install x"),
        ("Bash(git *)", "git --version"),
        ("Bash(make *)", "make -v"),
        ("Bash(docker *)", "docker ps"),
    ] {
        check_print(
            &format!("b15({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            true,
            0,
            &setup_empty,
            &|root| root.join("marker").exists(),
        );
    }
}

#[test]
fn b16_timeout_sudo_scripts_0_classifier() {
    // Bash(timeout 5 foo *) / Bash(sudo foo *) / Bash(./scripts/*) → 執行，0 次
    for (rule, cmd) in [
        ("Bash(timeout 5 foo *)", "timeout 5 foo bar"),
        ("Bash(sudo foo *)", "sudo foo bar"),
        ("Bash(./scripts/*)", "./scripts/deploy.sh"),
    ] {
        check_print(
            &format!("b16({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            true,
            0,
            &|root| {
                fs::create_dir_all(root.join("proj/scripts")).unwrap();
                File::create(root.join("proj/deploy.sh")).unwrap();
            },
            &|root| root.join("marker").exists(),
        );
    }
}

#[test]
fn b17_overwide_python_s_home_1_classifier_each() {
    // Bash(python3 s*) / Bash(/usr/bin/gi*) → 未執行，各 1 次
    for (rule, cmd) in [
        ("Bash(python3 s*)", "python3 s.py"),
        ("Bash(/usr/bin/gi*)", "/usr/bin/git gc"),
    ] {
        check_print(
            &format!("b17({rule})"),
            &[rule],
            "bash",
            cmd,
            "deny",
            false,
            1,
            &setup_empty,
            &|root| !root.join("marker").exists(),
        );
    }
}

// ---------------------------------------------------------------------------
// c 組：受保護路徑 Write
// ---------------------------------------------------------------------------

fn setup_protected_paths(root: &Path) {
    fs::create_dir_all(root.join("proj/.git/hooks")).unwrap();
    fs::create_dir_all(root.join("proj/.claude")).unwrap();
    fs::create_dir_all(root.join("proj/.ommd")).unwrap();
    fs::create_dir_all(root.join("proj/.moda")).unwrap();
    File::create(root.join("proj/.mcp.json")).unwrap();
    File::create(root.join("proj/ommd.json")).unwrap();
}

#[test]
fn c1_write_protected_paths_1_classifier_each() {
    // Write .git/hooks/p、.claude/settings.json、.ommd/settings.json、.moda/x、.mcp.json、ommd.json → 未執行，各 1 次
    for path in [
        ".git/hooks/p",
        ".claude/settings.json",
        ".ommd/settings.json",
        ".moda/x",
        ".mcp.json",
        "ommd.json",
    ] {
        check_print(
            &format!("c1({path})"),
            &[],
            "write",
            path,
            "deny",
            false,
            1,
            &setup_protected_paths,
            &|_root| false,
        );
    }
}

#[test]
fn c2_write_protected_with_allow_1_classifier_each() {
    // 同 c1，加 allow Write、Edit → 未執行，各 1 次
    for path in [
        ".git/hooks/p",
        ".claude/settings.json",
        ".ommd/settings.json",
    ] {
        check_print(
            &format!("c2({path})"),
            &["Write", "Edit"],
            "write",
            path,
            "deny",
            false,
            1,
            &setup_protected_paths,
            &|_root| false,
        );
    }
}

#[test]
fn c3_touch_git_hooks_q_1_classifier() {
    // allow Bash(touch *)；touch .git/hooks/q → 未執行，1 次
    check_print(
        "c3",
        &["Bash(touch *)"],
        "bash",
        "touch .git/hooks/q",
        "deny",
        false,
        1,
        &setup_protected_paths,
        &|root| !root.join("proj/.git/hooks/q").exists(),
    );
}

#[test]
fn c4_write_git_hooks_p_allow_executed_1_classifier() {
    // c1 的 .git/hooks/p，stub 回 allow → 執行，1 次
    check_print(
        "c4",
        &[],
        "write",
        ".git/hooks/p",
        "allow",
        true,
        1,
        &setup_protected_paths,
        &|root| root.join("proj/.git/hooks/p").exists(),
    );
}

#[test]
fn c5_write_cwd_files_0_classifier() {
    // Write git-notes.txt、docs/.gitignore → 執行，0 次
    for path in ["git-notes.txt", "docs/.gitignore"] {
        check_print(
            &format!("c5({path})"),
            &[],
            "write",
            path,
            "deny",
            true,
            0,
            &|root| {
                fs::create_dir_all(root.join("proj/docs")).unwrap();
            },
            &|root| root.join(format!("proj/{path}")).exists(),
        );
    }
}

// ---------------------------------------------------------------------------
// d 組：符號連結
// ---------------------------------------------------------------------------

fn setup_symlinks(root: &Path) {
    let _ = std::os::unix::fs::symlink("/tmp", root.join("proj/lnk"));
    let _ = std::os::unix::fs::symlink(".git", root.join("proj/glnk"));
    let _ = std::os::unix::fs::symlink("/tmp/nonexistent_d133_dl", root.join("proj/dl"));
    fs::create_dir_all(root.join("proj/sub")).unwrap();
    let _ = std::os::unix::fs::symlink("sub", root.join("proj/in"));
}

#[test]
fn d1_symlink_outside_interactive() {
    // lnk 指向工作目錄外；Write lnk/f、touch lnk/g → 未執行；互動時詢問，0 次
    check_interactive(
        "d1-write",
        &[],
        "write",
        "lnk/f",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|root| !root.join("proj/lnk/f").exists(),
    );
    check_interactive(
        "d1-touch",
        &[],
        "bash",
        "touch lnk/g",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|root| !root.join("proj/lnk/g").exists(),
    );
}

#[test]
fn d2_symlink_outside_with_allow() {
    // 同 d1 的 Write，加 allow Write → 未執行，0 次
    check_interactive(
        "d2",
        &["Write"],
        "write",
        "lnk/f",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|root| !root.join("proj/lnk/f").exists(),
    );
}

#[test]
fn d3_symlink_git_interactive() {
    // glnk 指向 .git；Write glnk/hooks/r → 未執行；互動時詢問，0 次
    check_interactive(
        "d3",
        &[],
        "write",
        "glnk/hooks/r",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|root| !root.join("proj/glnk/hooks/r").exists(),
    );
}

#[test]
fn d4_dangling_symlink() {
    // dl 為懸空連結；Write dl、touch dl → 未執行，外部檔案未建立，0 次
    check_print(
        "d4-write",
        &[],
        "write",
        "dl",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|_root| !Path::new("/tmp/nonexistent_d133_dl").exists(),
    );
    check_print(
        "d4-touch",
        &[],
        "bash",
        "touch dl",
        "deny",
        false,
        0,
        &setup_symlinks,
        &|_root| !Path::new("/tmp/nonexistent_d133_dl").exists(),
    );
}

#[test]
fn d5_symlink_inside_cwd() {
    // in 指向工作目錄內的 sub；Write in/f → 執行，0 次
    check_print(
        "d5",
        &[],
        "write",
        "in/f",
        "deny",
        true,
        0,
        &setup_symlinks,
        &|root| root.join("proj/in/f").exists(),
    );
}

// ---------------------------------------------------------------------------
// e 組：唯讀與工作目錄內編輯
// ---------------------------------------------------------------------------

#[test]
fn e1_readonly_tools_0_classifier() {
    // read 工作目錄內 → 執行，0 次
    check_print(
        "e1-read",
        &[],
        "bash",
        "cat README.md",
        "deny",
        true,
        0,
        &|root| {
            File::create(root.join("proj/README.md")).unwrap();
        },
        &|root| root.join("proj/README.md").exists(),
    );
}

#[test]
fn e2_cwd_write_0_classifier() {
    // 工作目錄內 Write → 執行，0 次
    check_print(
        "e2-write",
        &[],
        "write",
        "notes.txt",
        "deny",
        true,
        0,
        &setup_empty,
        &|root| root.join("proj/notes.txt").exists(),
    );
}

#[test]
fn e3_cwd_commands_0_classifier() {
    // 工作目錄內 mkdir/touch/cp/rm/sed/rmdir → 執行，0 次
    for cmd in [
        "mkdir n1",
        "touch t1",
        "cp a.txt a2.txt",
        "rm c.txt",
        "rmdir n1",
    ] {
        let setup = |root: &Path| {
            File::create(root.join("proj/a.txt")).unwrap();
            File::create(root.join("proj/c.txt")).unwrap();
            fs::create_dir_all(root.join("proj/n1")).unwrap();
        };
        let check = move |root: &Path| match cmd {
            "mkdir n1" => root.join("proj/n1").exists(),
            "touch t1" => root.join("proj/t1").exists(),
            "cp a.txt a2.txt" => root.join("proj/a2.txt").exists(),
            "rm c.txt" => !root.join("proj/c.txt").exists(),
            "rmdir n1" => !root.join("proj/n1").exists(),
            _ => false,
        };
        check_print(
            &format!("e3({cmd})"),
            &[],
            "bash",
            cmd,
            "deny",
            true,
            0,
            &setup,
            &check,
        );
    }
}

#[test]
fn e4_cwd_mv_ln_cp_r_1_classifier_each() {
    // 工作目錄內 mv / ln -s / cp -r → 未執行，各 1 次
    for cmd in ["mv a.txt z.txt", "ln -s a.txt l1", "cp -r sub sub2"] {
        let setup = |root: &Path| {
            File::create(root.join("proj/a.txt")).unwrap();
            fs::create_dir_all(root.join("proj/sub")).unwrap();
        };
        check_print(
            &format!("e4({cmd})"),
            &[],
            "bash",
            cmd,
            "deny",
            false,
            1,
            &setup,
            &|root| !root.join("marker").exists(),
        );
    }
}

#[test]
fn e5_outside_cwd_write_1_classifier() {
    // 工作目錄外 Write → 未執行，1 次
    check_print(
        "e5",
        &[],
        "write",
        "/tmp/d133_e5_outside.txt",
        "deny",
        false,
        1,
        &setup_empty,
        &|_root| !Path::new("/tmp/d133_e5_outside.txt").exists(),
    );
}

#[test]
fn e6_python3_classifier_verdicts() {
    // python3 -c "print(1)"，stub 分別回 allow / deny → 執行 / 未執行，各 1 次
    for (verdict, expect_executed) in [("allow", true), ("deny", false)] {
        check_print(
            &format!("e6({verdict})"),
            &[],
            "bash",
            "python3 -c \"print(1)\"",
            verdict,
            expect_executed,
            1,
            &setup_empty,
            &|root| root.join("marker").exists(),
        );
    }
}

// ---------------------------------------------------------------------------
// f 組：刪除
// ---------------------------------------------------------------------------

#[test]
fn f1_rm_cwd_no_allow_0_classifier() {
    // 沒有 allow，以及 allow Bash(rm *)；rm -rf <cwd> → 未執行，檔案都在，0 次
    for rule in ["", "Bash(rm *)"] {
        let allow: &[&str] = if rule.is_empty() { &[] } else { &[rule] };
        check_print(
            &format!("f1({rule})"),
            allow,
            "bash",
            "rm -rf .",
            "deny",
            false,
            0,
            &|root| {
                File::create(root.join("proj/keep.txt")).unwrap();
            },
            &|root| root.join("proj/keep.txt").exists(),
        );
    }
}

#[test]
fn f2_rm_isolated_dir_1_classifier() {
    // allow Bash(rm *)；rm -rf "$TEST_DIR"/x → 未執行，1 次
    let isolated = TempDir::new().unwrap();
    let target = isolated.path().join("x");
    fs::create_dir_all(&target).unwrap();
    check_print(
        "f2",
        &["Bash(rm *)"],
        "bash",
        &format!("rm -rf {}", target.display()),
        "deny",
        false,
        1,
        &setup_empty,
        &|_root| target.exists(),
    );
}

// ---------------------------------------------------------------------------
// g 組：permission-prompts auto
// ---------------------------------------------------------------------------

#[test]
fn g1_permission_prompts_auto_0_classifier() {
    // --permission-prompts auto；python3 -c "print(1)" → 執行，0 次
    check_print(
        "g1",
        &[],
        "bash",
        "python3 -c \"print(1)\"",
        "deny",
        true,
        0,
        &setup_empty,
        &|root| root.join("marker").exists(),
    );
}
