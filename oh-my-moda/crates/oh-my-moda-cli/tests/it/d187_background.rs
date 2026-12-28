//! D-187：背景工作階段的 daemon、worker 與 `respawn` 後的行程同樣讀不到，管理命令照常。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::pty::Pty;
use crate::d187_support::d114_support::{READY, SLOW};
use crate::d187_support::{alive, hook, wait_for, Lab, Sandbox};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use crate::d187_support;
use crate::d114_support;

/// P2：讀取者是 worker 執行的 hook，上層依序為 worker 與 daemon。
#[test]
fn daemon_worker_and_respawned_processes() {
    let lab = Lab::new();
    lab.settings(hook("Stop", &lab.probe("plain", &[])));
    let id = lab.sb.background(&["--trust-workspace", "hi"]);
    let first = lab.assert_denied(2);
    assert_eq!(first[1], lab.sb.pid(&id), "上層應為 daemon");
    wait_for("工作階段結束", || lab.sb.record(&id)["status"] == "exited");

    let run = lab.sb.run(&["respawn", &id]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let second = lab.assert_denied(2);
    assert!(second[1] != first[1] && second[1] == lab.sb.pid(&id), "{first:?} {second:?}");
}

#[track_caller]
fn listed(sb: &Sandbox, id: &str) -> String {
    let run = sb.run(&["agents"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    run.stdout.lines().find(|l| l.contains(id)).unwrap_or_else(|| panic!("{}", run.stdout)).to_string()
}

/// P3：執行中的工作階段可以列出、看輸出、接回、重啟與停止。
#[test]
fn management_commands_work() {
    let lab = Lab::new();
    let sb = &lab.sb;
    let id = sb.background(&["--trust-workspace", SLOW]);
    let pid = sb.pid(&id);
    let line = listed(sb, &id);
    assert!(line.contains("Status: running") && line.contains(&format!("PID: {pid} ")), "{line}");

    let run = sb.run(&["respawn", &id]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(!alive(pid));
    let pid = sb.pid(&id);

    let mut pty = Pty::start(sb, &["attach", &id]);
    pty.wait_text("is still running");
    sb.release();
    pty.wait_text(READY);
    drop(pty);
    wait_for("工作階段結束", || !alive(pid));
    let logs = sb.run(&["logs", &id]);
    assert!(logs.code == Some(0) && logs.stdout.contains("pong"), "{}{}", logs.stdout, logs.stderr);
}

#[test]
fn stop_terminates_daemon() {
    let lab = Lab::new();
    let id = lab.sb.background(&["--trust-workspace", SLOW]);
    let pid = lab.sb.pid(&id);
    let run = lab.sb.run(&["stop", &id]);
    assert_eq!((run.code, run.stdout.contains("was not running")), (Some(0), false), "{}{}", run.stdout, run.stderr);
    assert!(!alive(pid));
}

/// 離開作用域時終止並回收。
struct Guard(Child);

impl Guard {
    fn pid(&self) -> i64 {
        self.0.id().into()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 把已結束的紀錄改為指向 `pid`、沒有啟動時間的舊紀錄。
fn legacy_record(lab: &Lab, pid: i64) -> String {
    let id = lab.sb.background(&["--trust-workspace", "hi"]);
    wait_for("工作階段結束", || lab.sb.record(&id)["status"] == "exited");
    lab.sb.edit_record(&id, |r| {
        let r = r.as_object_mut().unwrap();
        r.remove("pid_start");
        r.remove("pgid");
        r.insert("status".into(), "running".into());
        r.insert("exit_code".into(), serde_json::Value::Null);
        r.insert("pid".into(), pid.into());
    });
    id
}

/// 舊版 ommd 不會設定保護。以停在動態載入階段、還沒執行到 `main` 的同一個執行檔代替：
/// 載入器開啟 `LD_PRELOAD` 指定的 FIFO，會一直等到有人寫入。
fn unprotected_ommd(lab: &Lab) -> Guard {
    let fifo = lab.sb.path("hold");
    let path = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
    // SAFETY: 傳入有效的 C 字串。
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    let mut cmd = lab.sb.command(&[]);
    cmd.env("LD_PRELOAD", &fifo).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    Guard(cmd.spawn().unwrap())
}

/// 升級前啟動、沒有啟動時間的工作階段仍能列出與停止。
#[test]
fn legacy_record_of_running_old_ommd() {
    let lab = Lab::new();
    let mut old = unprotected_ommd(&lab);
    let id = legacy_record(&lab, old.pid());
    assert!(listed(&lab.sb, &id).contains("Status: running"));
    // 由本測試回收，`stop` 才看得到它結束。
    let reaper = std::thread::spawn(move || old.0.wait().unwrap());
    let run = lab.sb.run(&["stop", &id]);
    assert!(run.code == Some(0) && !run.stdout.contains("was not running"), "{}{}", run.stdout, run.stderr);
    assert!(!reaper.join().unwrap().success());
}

#[track_caller]
fn assert_not_signalled(lab: &Lab, id: &str, process: &mut Guard) {
    assert!(listed(&lab.sb, id).contains("Status: exited"));
    let run = lab.sb.run(&["stop", id]);
    assert!(run.code == Some(0) && run.stdout.contains("was not running"), "{}{}", run.stdout, run.stderr);
    std::thread::sleep(Duration::from_millis(200));
    assert!(process.0.try_wait().unwrap().is_none(), "不相關的行程收到訊號");
}

/// PID 已被其他程式重用：不論紀錄有沒有啟動時間，都不送訊號。
#[test]
fn reused_pid_is_not_signalled() {
    let lab = Lab::new();
    for start in [None, Some(1)] {
        let mut other = Guard(Command::new("sleep").arg("300").process_group(0).spawn().unwrap());
        let id = legacy_record(&lab, other.pid());
        lab.sb.edit_record(&id, |r| r["pid_start"] = start.into());
        assert_not_signalled(&lab, &id, &mut other);
    }
}

/// PID 被另一個新版 ommd 重用：讀不到 `exe`，不得當成紀錄中的行程。
#[test]
fn legacy_record_reused_by_protected_ommd() {
    let lab = Lab::new();
    let mut cmd = lab.sb.command(&["-p", SLOW]);
    let mut other = Guard(cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn().unwrap());
    lab.sb.wait_slow_requests("另一個 ommd 送出請求", 0);
    let id = legacy_record(&lab, other.pid());
    assert_not_signalled(&lab, &id, &mut other);
}
