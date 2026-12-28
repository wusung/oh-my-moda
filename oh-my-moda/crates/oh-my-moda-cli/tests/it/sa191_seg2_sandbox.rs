//! SA-191 第 2 段 U7（AC-191-06）：沙箱啟用時，逾時移入背景的命令仍不可寫沙箱外。
//!
//! 以 `ommd -p` 端到端執行；`-p` 會等待背景命令結束後才離開，所以結束後即可檢查結果。
//! 環境不支援 bwrap／socat 時照實寫略過（不算通過）。

#![cfg(unix)]

use crate::sa314_support::{call, Env};
use serde_json::json;
use std::process::Command;

#[test]
fn u7_sandbox_moved_command_cannot_write_outside() {
    let Err(reason) = probe_sandbox() else {
        run_u7();
        return;
    };
    if std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_some() {
        panic!("{reason}");
    }
    let _ = std::io::Write::write_fmt(
        &mut std::io::stderr(),
        format_args!("SKIPPED（未驗證）u7_sandbox_moved_command_cannot_write_outside：{reason}\n"),
    );
}

/// 移入背景的命令：移入前寫 inside，移入後（sleep 之後）寫沙箱外的 outside，最後寫 after。
/// `after` 存在才證明移入後的命令確實執行到最後；沙箱內失敗時 `outside` 不存在。
const COMMAND: &str = "echo ok > inside; sleep 2; echo x > \"$HOME/outside\"; echo ok > after";

fn run_u7() {
    // 沙箱啟用：移入後的寫入沙箱外必須失敗。
    let sandboxed = Env::new()
        .setting("sandbox", json!({"enabled": true}))
        .var("OMMD_TRUST_WORKSPACE", "1")
        .var("OMMD_BASH_TIMEOUT_SECS", "1");
    let run = sandboxed.print_with(&[], |turn, _| match turn {
        0 => Some(call("bash", json!({"command": COMMAND}))),
        _ => None,
    });
    let (text, _is_error) = run.result(0);
    assert!(text.contains("moved to the background"), "應移入背景，實際：{text}");
    assert!(sandboxed.at("work/after").exists(), "移入後的命令應執行到最後（after）：{}", run.stdout);
    assert!(
        !sandboxed.at("home/outside").exists(),
        "沙箱啟用時移入後的命令不得寫沙箱外：$HOME/outside"
    );

    // 對照：沙箱停用，同一命令寫得到 outside，證明路徑與檢查方式正確。
    let plain = Env::new()
        .var("OMMD_TRUST_WORKSPACE", "1")
        .var("OMMD_BASH_TIMEOUT_SECS", "1");
    let run = plain.print_with(&[], |turn, _| match turn {
        0 => Some(call("bash", json!({"command": COMMAND}))),
        _ => None,
    });
    let (text, _is_error) = run.result(0);
    assert!(text.contains("moved to the background"), "對照應移入背景，實際：{text}");
    assert!(plain.at("work/after").exists(), "對照：移入後的命令應執行到最後：{}", run.stdout);
    assert!(
        plain.at("home/outside").exists(),
        "對照：沙箱停用時 $HOME/outside 應被建立，否則檢查方式有誤：{}",
        run.stdout
    );
}

/// 檢查 bwrap + socat 是否可用（與 sa093_sandbox_fs、sa191_seg1_gaps 相同的條件）。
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
