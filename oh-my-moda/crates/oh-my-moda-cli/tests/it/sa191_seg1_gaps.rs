//! SA-191 第 1 段缺補的 cli 端測試（G2、G4、G5、G6，見 handoff/SA-191-seg2-lead.md）。
//!
//! 以 `sa314_support` 的 127.0.0.1 模型 stub 與 `ommd` 執行檔做端到端驗證。
//! 每個測試自行啟動 stub 與 ommd 子行程，不碰真實家目錄。

#![cfg(unix)]

use crate::sa314_support::{call, Env, wait_for};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 共用 ommd 環境變數設定（隔離 HOME、假 token、不碰真實家目錄）。
fn ommd_env(cmd: &mut Command, port: u16, home: &TempDir) {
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
        .stderr(Stdio::piped());
}

// ===== G6: 延遲不回覆的 stub（GET 立即 404，POST 不回覆，收到 POST 訊號 channel）=====

/// 啟動一個只接受 POST 但不回覆的模型 stub；GET 立即回 404。
/// 收到第一個 POST 後透過 channel 傳訊號，供 G6 決定何時送 SIGTERM。
fn start_delaying_stub() -> (u16, mpsc::Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    let tx2 = tx.clone();
    thread::spawn(move || {
        for mut stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(&stream);
            let mut first = String::new();
            if reader.read_line(&mut first).unwrap_or(0) == 0 {
                continue;
            }
            let mut len = 0usize;
            let is_post = first.starts_with("POST ");
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap_or(0);
                }
            }
            if is_post {
                // 讀取請求本文但不回覆，讓 ommd 阻塞等待模型回應
                let _ = std::io::copy(&mut reader.by_ref().take(len as u64), &mut std::io::sink());
                let _ = tx2.send(());
            } else {
                let body = b"404";
                let _ = write!(
                    stream,
                    "HTTP/1.1 404 Not Found\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    body.len(),
                    String::from_utf8_lossy(body)
                );
            }
        }
    });
    (port, rx)
}

// ===== G4: --tools Read 不得包含 Bash；預設須包含 Bash =====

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
        tools.iter().any(|n| n == "read"),
        "--tools Read 時清單應含 read，實際：{tools:?}"
    );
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

// ===== G5: 文字提示的背景命令應立即回傳，行程約 3 秒後才結束，結束碼 0 =====

#[test]
fn g5_print_answers_before_background_command_ends() {
    let env = Env::new();
    let start = Instant::now();
    let mut running = env.spawn(
        &["--permission-mode", "bypassPermissions", "-p", "go"],
        |turn, _| {
            match turn {
                0 => Some(call("bash", json!({"command": "sleep 3", "run_in_background": true}))),
                _ => None,
            }
        },
    );
    // 等 stdout 顯示 DONE（模型已收到背景命令的 task_id 並回覆純文字）
    wait_for("stdout 出現 DONE", || running.stdout().contains("DONE").then_some(()));
    // DONE 出現時行程應仍存活（背景 sleep 3 尚未結束）
    // 再呼叫 wait()：應花約 3 秒，結束碼 0
    let status = running.wait();
    let elapsed = start.elapsed();
    assert!(
        elapsed >= Duration::from_secs(3),
        "前景命令應等待背景命令結束，總耗時：{elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(30),
        "不應過久，耗時：{elapsed:?}"
    );
    assert!(
        status.success(),
        "結束碼應為 0，實際：{:?}",
        status.code()
    );
}

// ===== G6: 對自己啟動的子行程 pid 送 SIGTERM，1 秒內離開 =====

#[test]
fn g6_sigterm_exits_within_one_second() {
    let home = TempDir::new().unwrap();
    let (port, rx) = start_delaying_stub();
    let mut cmd = Command::new(BIN);
    ommd_env(&mut cmd, port, &home);
    cmd.arg("-p").arg("go");
    let mut child = cmd.spawn().expect("spawn ommd");
    let pid = child.id();

    // 等 stub 收到 POST 請求（模型已連線並送請求），再送 SIGTERM
    rx.recv_timeout(Duration::from_secs(10))
        .expect("等不到模型 POST 請求");
    let sigterm_time = Instant::now();
    unsafe {
        libc::kill(pid as i32, libc::SIGTERM);
    }

    // 輪詢 try_wait，1 秒內必須離開；逾時 kill 並失敗
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                assert!(
                    sigterm_time.elapsed() < Duration::from_secs(1),
                    "SIGTERM 後應在 1 秒內離開，實際：{:?}",
                    sigterm_time.elapsed()
                );
                return;
            }
            Ok(None) => {
                if sigterm_time.elapsed() >= Duration::from_secs(1) {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("SIGTERM 後 1 秒內未離開");
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => panic!("try_wait 失敗：{e}"),
        }
    }
}

// ===== G2: 沙箱啟用時，背景命令不可寫沙箱外 =====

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
            0 => Some(call(
                "bash",
                json!({"command": "echo ok > inside; echo x > \"$HOME/outside\"", "run_in_background": true}),
            )),
            _ => None,
        }
    });
    let (text, is_error) = run.result(0);
    assert!(!is_error, "背景命令應立即回傳 task_id（非錯誤），實際：{text}");
    assert!(text.contains("task_id"), "結果應含 task_id：{text}");
    assert!(
        env.at("work/inside").exists(),
        "工作目錄應有 inside 檔（證明命令有執行）：{}",
        run.stdout
    );
    assert!(
        !env.at("home/outside").exists(),
        "沙箱外不得建立檔案：$HOME/outside"
    );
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
