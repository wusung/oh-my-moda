//! D-317：停止命令時，以 `timeout` 啟動的行程（自成行程群組）一併結束。
//!
//! 行程以自己寫出的 pid 判定，不搜尋整台機器的行程。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{bash, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR, ESC};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// 由命令寫出 pid 的行程；測試結束時（含失敗）若還在就清掉。
struct Orphan(i32);

/// `timeout` 會建立自己的行程群組；pid 是它的子行程，寫好後才改名，不會讀到一半。
fn command(name: &str) -> String {
    format!("timeout 300 sh -c 'echo $$ > {name}.tmp; mv {name}.tmp {name}; exec sleep 300'")
}

impl Orphan {
    /// 等 `command(name)` 開始執行。
    fn wait(sb: &Sandbox, tui: &Tui, name: &str) -> Self {
        let file = sb.path("proj").join(name);
        tui.wait(&format!("{name} 的 pid"), || file.exists());
        Self(std::fs::read_to_string(file).unwrap().trim().parse().unwrap())
    }

    /// 行程不存在或已是殭屍。
    fn gone(&self) -> bool {
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{}/stat", self.0)) else { return true };
        stat.rsplit(')').next().is_some_and(|rest| rest.trim_start().starts_with('Z'))
    }

    fn assert_stops(&self) {
        let start = Instant::now();
        while !self.gone() {
            assert!(start.elapsed() < Duration::from_secs(5), "pid {} 仍在執行", self.0);
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Orphan {
    fn drop(&mut self) {
        if !self.gone() {
            // SAFETY: 只對測試自己啟動、仍在執行的行程送訊號。
            unsafe { libc::kill(self.0, libc::SIGKILL) };
        }
    }
}

fn start(replies: Vec<Value>) -> (Sandbox, Tui) {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"allow": ["Bash"]}}));
    let (_stub, port) = Stub::start(replies.into_iter().map(|call| Reply::Json(vec![call])).collect());
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");
    (sb, tui)
}

#[test]
fn esc_stops_a_command_started_with_timeout() {
    let (sb, mut tui) = start(vec![bash("t1", &command("front"))]);
    let front = Orphan::wait(&sb, &tui, "front");
    assert!(!front.gone());
    tui.send(ESC);
    tui.wait_interrupted(1);
    front.assert_stops();
}

/// Esc 只停止前景命令；背景命令繼續執行，離開 ommd 時才停止。
#[test]
fn esc_keeps_the_background_command_until_the_session_ends() {
    let mut background = bash("t1", &command("back"));
    background["input"]["run_in_background"] = json!(true);
    let (sb, mut tui) = start(vec![background, bash("t2", &command("front"))]);
    let back = Orphan::wait(&sb, &tui, "back");
    let front = Orphan::wait(&sb, &tui, "front");
    tui.send(ESC);
    tui.wait_interrupted(1);
    front.assert_stops(); // 前景已停完，此時背景仍在才有意義
    assert!(!back.gone(), "背景命令不受 Esc 影響");
    tui.send("/exit\r");
    tui.wait_exit();
    back.assert_stops();
}
