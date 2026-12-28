//! SA-191 第 1 段缺補的 cli 端測試（G2、G4、G5、G6，見 handoff/SA-191-seg2-lead.md）。
//!
//! 以 `sa314_support` 的 127.0.0.1 模型 stub 與 `ommd` 執行檔做端到端驗證。
//! 每個測試自行啟動 stub 與 ommd 子行程，不碰真實家目錄。

#![cfg(unix)]

use crate::sa314_support::{call, Env};
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 啟動一個不回覆的模型 stub（接受連線但捨棄所有資料），供 G6 用。
fn start_delaying_stub_and_ommd() -> (u16, std::process::Child, TempDir) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let home = TempDir::new().unwrap();
    thread::spawn(move || {
        for mut stream in listener.incoming().take(4) {
            let Ok(mut stream) = stream else { break };
            let _ = std::io::copy(&mut stream, &mut std::io::sink());
        }
    });
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("go");
    let child = cmd.spawn().expect("spawn ommd");
    (port, child, home)
}

/// 檢查 bwrap + socat 是否可用（與 sa093_sandbox_fs 相同的條件）。
fn probe_sandbox() -> Result<(), String> {
    const PROBE: [&str; 11] = [
        "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc",
        "--unshare-user", "--disable-userns", "--unshare-pid", "true",
    ];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => return Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => return Err(format!("bwrap 無法使用：{e}")),
    }
    match Command::new("socat").output() {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("找不到 socat：{e}")),
    }
}

// ---------------------------------------------------------------- G4

#[test]
fn g4_tools_read_excludes_bash() {
    let env = Env::new();
    let run = env.print_with(&["--tools", "Read"], |_, _| None);
    let tools: Vec<String> = run.requests[0]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert!(
        !tools.iter().any(|n| n == "bash"),
        "--tools Read 時不得提供 Bash，實際：{tools:?}"
    );
}

#[test]
fn g4_tools_default_includes_bash() {
    let env = Env::new();
    let run = env.print_with(&[], |_, _| None);
    let tools: Vec<String> = run.requests[0]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert!(
        tools.iter().any(|n| n == "bash"),
        "不加 --tools 時應提供 Bash，實際：{tools:?}"
    );
}

// ---------------------------------------------------------------- G5

#[test]
fn g5_text_prompt_background_returns_immediately() {
    let env = Env::new();
    let start = Instant::now();
    let run = env.print_with(&[], |turn, _| {
        match turn {
            0 => Some(call("bash", json!({"command": "sleep 3", "run_in_background": true}))),
            _ => None,
        }
    });
    let elapsed = start.elapsed();
    assert!(
        !run.stdout.is_empty(),
        "stdout 應有輸出：{}",
        run.stdout
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "背景命令應立即回傳，實際耗時：{elapsed:?}"
    );
}

// ---------------------------------------------------------------- G6

#[test]
fn g6_sigterm_exits_within_one_second() {
    let (_port, mut child, _home) = start_delaying_stub_and_ommd();
    let pid = child.id();
    let start = Instant::now();
    unsafe {
        libc::kill(pid as i32, libc::SIGTERM);
    }
    let status = child.wait().expect("wait ommd after SIGTERM");
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(1),
        "SIGTERM 後 ommd 應在 1 秒內離開，實際：{elapsed:?}"
    );
    assert!(
        status.success(),
        "ommd 離開碼應為 0，實際：{:?}",
        status.code()
    );
}

// ---------------------------------------------------------------- G2

#[test]
fn g2_sandbox_background_write_outside_blocked() {
    let Err(reason) = probe_sandbox() else {
        run_g2_sandbox_test();
        return;
    };
    if std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_some() {
        panic!("{reason}");
    }
    let _ = writeln!(
        std::io::stderr(),
        "SKIPPED（未驗證）g2_sandbox_background_write_outside_blocked：{reason}"
    );
}

fn run_g2_sandbox_test() {
    let env = Env::new()
        .setting("sandbox", json!({"enabled": true}))
        .var("OMMD_TRUST_WORKSPACE", "1");
    let run = env.print_with(&[], |turn, _| {
        match turn {
            0 => Some(call("bash", json!({"command": "echo x > $HOME/outside", "run_in_background": true}))),
            _ => None,
        }
    });
    let (text, is_error) = run.result(0);
    assert!(is_error, "背景寫沙箱外應失敗：{text}");
    assert!(!env.at("home/outside").exists(), "沙箱外不得建立檔案");
}

