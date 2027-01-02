//! D-188 第 2 張（REQ-109 FR-109-13、AC-109-12）：`Interrupt` hook 執行期間可以送出下一句。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::{alive, wait_for};
use crate::d187_support::hook;
use crate::d217_support::stub::{bash, blocks, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR, ESC};
use serde_json::{json, Value};
use std::os::unix::process::ExitStatusExt;
use std::sync::Arc;
use std::time::Duration;

const AUTO: &[&str] = &["--permission-prompts", "auto"];

/// 第一個回合停在長時間的命令；之後的請求回 `END`。
fn start(settings: Value, args: &[&str]) -> (Sandbox, Tui, Arc<Stub>) {
    let sb = Sandbox::new();
    sb.settings(settings);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", "touch started; exec sleep 300")])]);
    let tui = Tui::start(&sb, port, BAR, &[AUTO, args].concat());
    (sb, tui, stub)
}

/// 送出第一句，命令開始後按 Esc。
fn interrupt(sb: &Sandbox, tui: &mut Tui) {
    tui.send("go\r");
    tui.wait("命令開始執行", || sb.ran("started"));
    tui.send(ESC);
    tui.wait_interrupted(1);
}

fn last_text(body: &Value) -> String {
    blocks(body).last().unwrap().1["text"].as_str().unwrap_or_default().to_string()
}

/// hook 把自己的 PID 寫入 `proj/hook_pid`，睡 `secs` 秒後建立 `proj/hook_done`。
fn sleeper(secs: u32) -> Value {
    hook("Interrupt", &format!("echo $$ > hook_pid; sleep {secs}; touch hook_done"))
}

fn hook_pid(sb: &Sandbox) -> i64 {
    let mut pid = None;
    wait_for("hook 開始執行", || {
        let text = std::fs::read_to_string(sb.path("proj/hook_pid")).unwrap_or_default();
        pid = text.strip_suffix('\n').and_then(|t| t.parse().ok());
        pid.is_some()
    });
    pid.unwrap()
}

#[test]
fn d188_next_prompt_is_sent_while_the_hook_runs() {
    for secs in [7, 0] {
        let (sb, mut tui, stub) = start(sleeper(secs), &[]);
        interrupt(&sb, &mut tui);
        std::thread::sleep(Duration::from_secs(1));
        tui.send("next\r");
        assert_eq!(last_text(&stub.request(2)), "next");
        assert_eq!(sb.ran("hook_done"), secs == 0, "secs={secs}：請求送達時 hook 的狀態");
        tui.wait("hook 跑完", || sb.ran("hook_done"));
    }
}

/// hook 執行中收到 SIGTERM、SIGHUP：以該訊號結束，hook 不殘留。提示列與下一回合進行中都一樣。
#[test]
fn d188_signal_while_the_hook_runs_leaves_no_process() {
    for signal in [libc::SIGTERM, libc::SIGHUP] {
        for in_next_turn in [false, true] {
            let sb = Sandbox::new();
            sb.settings(sleeper(30));
            let long = |id: &str, marker: &str| Reply::Json(vec![bash(id, &format!("touch {marker}; exec sleep 300"))]);
            let (_stub, port) = Stub::start(vec![long("t1", "started"), long("t2", "second")]);
            let mut tui = Tui::start(&sb, port, BAR, AUTO);
            interrupt(&sb, &mut tui);
            let pid = hook_pid(&sb);
            if in_next_turn {
                tui.send("next\r");
                tui.wait("下一回合的命令開始", || sb.ran("second"));
            }
            // SAFETY: 只對本測試啟動、尚未回收的行程送訊號。
            assert_eq!(unsafe { libc::kill(tui.child.id() as libc::pid_t, signal) }, 0);
            tui.wait_exit();
            assert_eq!(tui.child.wait().unwrap().signal(), Some(signal), "next_turn={in_next_turn}");
            wait_for("hook 結束", || !alive(pid));
            assert!(!sb.ran("hook_done"));
        }
    }
}

/// 一般結束時 hook 不殘留。
#[test]
fn d188_exit_while_the_hook_runs_leaves_no_process() {
    let (sb, mut tui, _stub) = start(sleeper(30), &[]);
    interrupt(&sb, &mut tui);
    let pid = hook_pid(&sb);
    tui.send("/exit\r");
    tui.wait_exit();
    wait_for("hook 結束", || !alive(pid));
    assert!(!sb.ran("hook_done"));
}

/// 打字到一半時 hook 印出訊息，輸入內容不變。
#[test]
fn d188_hook_output_keeps_the_typed_text() {
    let failing = hook("Interrupt", "sleep 3; echo boom >&2; exit 1");
    let (sb, mut tui, stub) = start(failing, &["--debug"]);
    interrupt(&sb, &mut tui);
    tui.send("hel");
    tui.wait("hook 的訊息", || tui.raw().contains("Interrupt hook failed"));
    tui.wait("輸入仍在", || tui.screen().lines().any(|l| l.trim_end() == "❯ hel"));
    tui.send("lo\r");
    assert_eq!(last_text(&stub.request(2)), "hello");
}

fn payloads(sb: &Sandbox, file: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(sb.path("proj").join(file)).unwrap_or_default();
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// hook 執行期間 `/clear`：hook 收到的仍是中斷當下的會話。
#[test]
fn d188_hook_input_is_fixed_at_the_interrupt() {
    let record = hook("Interrupt", "read -r line; echo \"$line\" >> now; sleep 4; echo \"$line\" >> late");
    let (sb, mut tui, _stub) = start(record, &[]);
    interrupt(&sb, &mut tui);
    tui.wait("hook 開始", || !payloads(&sb, "now").is_empty());
    tui.send("/clear\r");
    tui.wait("hook 跑完", || !payloads(&sb, "late").is_empty());
    let (now, late) = (payloads(&sb, "now"), payloads(&sb, "late"));
    assert_eq!(json!([now[0]["session_id"], now[0]["cwd"]]), json!([late[0]["session_id"], late[0]["cwd"]]));
}

fn send_signal(tui: &Tui, signal: i32) {
    // SAFETY: 只對本測試啟動、尚未回收的行程送訊號。
    assert_eq!(unsafe { libc::kill(tui.child.id() as libc::pid_t, signal) }, 0);
}

/// 背景 hook 跑完、下一回合重裝又還原訊號處置之後，SIGTERM 仍在時限內結束 ommd（處置沒有形成循環）。
/// 已結束的 hook 留下的背景程序不受影響。
#[test]
fn d188_signal_after_the_hook_finished_ends_ommd_and_keeps_its_background_process() {
    let spawner = hook("Interrupt", "sleep 60 >/dev/null 2>&1 & echo $! > hook_pid; touch hook_done");
    let (sb, mut tui, stub) = start(spawner, &[]);
    interrupt(&sb, &mut tui);
    tui.wait("hook 跑完", || sb.ran("hook_done"));
    let background = hook_pid(&sb);
    tui.send("next\r");
    stub.request(2);
    tui.wait_count("END", 1);
    send_signal(&tui, libc::SIGTERM);
    tui.wait_exit();
    assert_eq!(tui.child.wait().unwrap().signal(), Some(libc::SIGTERM));
    let survived = alive(background);
    // SAFETY: 清掉本測試的 hook 留下的程序。
    unsafe { libc::kill(background as libc::pid_t, libc::SIGKILL) };
    assert!(survived, "正常結束的 hook 留下的背景程序不得被終止");
}

/// `SessionEnd` hook 在終止背景 hook 之前跑完。
#[test]
fn d188_session_end_hook_finishes_before_the_background_hook_is_killed() {
    let mut settings = sleeper(30);
    settings["hooks"]["SessionEnd"] = hook("SessionEnd", "sleep 1; touch end_done")["hooks"]["SessionEnd"].clone();
    let (sb, mut tui, _stub) = start(settings, &[]);
    interrupt(&sb, &mut tui);
    let pid = hook_pid(&sb);
    tui.send("/exit\r");
    tui.wait_exit();
    assert!(sb.ran("end_done"));
    wait_for("hook 結束", || !alive(pid));
}
