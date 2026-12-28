//! SA-191 第 1 段缺補的 cli 端測試（G2、G4、G5、G6，見 handoff/SA-191-seg2-lead.md）。
//!
//! 以 `sa314_support` 的 127.0.0.1 模型 stub 與 `ommd` 執行檔做端到端驗證。
//! 每個測試自行啟動 stub 與 ommd 子行程，不碰真實家目錄。

#![cfg(unix)]

use crate::sa314_support::{call, Env, wait_for};
use serde_json::json;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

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

// ===== G5: 文字提示的背景命令應先回覆，再等背景命令結束，結束碼 0 =====

#[test]
fn g5_print_answers_before_background_command_ends() {
    let env = Env::new();
    let mut running = env.spawn(
        &["--permission-mode", "bypassPermissions", "-p", "go"],
        |turn, _| {
            match turn {
                0 => Some(call(
                    "bash",
                    json!({"command": "sleep 3; echo ok > ended", "run_in_background": true}),
                )),
                _ => None,
            }
        },
    );
    // 等 stdout 出現 DONE（模型已收到背景命令的 task_id 並回覆純文字）
    wait_for("stdout 出現 DONE", || running.stdout().contains("DONE").then_some(()));
    // DONE 出現時，背景命令的 `ended` 標記檔不應尚未建立（證明回答先出現）
    assert!(
        !env.at("work/ended").exists(),
        "DONE 出現前背景命令不應已結束"
    );
    // ommd 等背景命令結束後才離開，結束碼 0
    let status = running.wait();
    assert!(
        env.at("work/ended").exists(),
        "背景命令應在 ommd 結束後完成"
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
    let env = Env::new();
    let (tx, rx) = mpsc::channel();
    let mut running = env.spawn(&["-p", "go"], move |_, _| {
        let _ = tx.send(());
        loop {
            thread::park();
        }
    });
    // 等 ommd 送出第一個模型 POST 請求（證明 ommd 已啟動並連線）
    rx.recv_timeout(Duration::from_secs(30)).expect("等不到模型 POST 請求");
    let sent = Instant::now();
    running.signal(libc::SIGTERM);
    running.wait();
    assert!(
        sent.elapsed() < Duration::from_secs(1),
        "SIGTERM 後應在 1 秒內離開，實際：{:?}",
        sent.elapsed()
    );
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
    let _ = std::io::Write::write_fmt(
        &mut std::io::stderr(),
        format_args!(
            "SKIPPED（未驗證）g2_sandbox_background_write_outside_blocked：{reason}\n"
        ),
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
