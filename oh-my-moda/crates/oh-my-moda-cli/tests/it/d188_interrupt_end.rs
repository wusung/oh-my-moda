//! D-188（REQ-109 FR-109-04、FR-109-10）：ommd 結束中與停止背景工作時不執行 `Interrupt` hook；
//! 權限提示時中斷的 `reason` 是 `permission_denied`。每個「沒有執行」都有會執行的對照。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::{SLOW, alive, wait_for};
use crate::d187_support::{Lab, hook};
use crate::d217_support::stub::{Reply, Stub, bash};
use crate::d217_support::{BAR, CTRL_C, ESC, Sandbox, Tui};
use serde_json::Value;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Stdio;

const AUTO: &[&str] = &["--permission-prompts", "auto"];

/// 每次執行都把 payload 附加到檔案的 hook。
fn recorder(file: &Path) -> Value {
    hook("Interrupt", &format!("cat >> '{0}'; echo >> '{0}'", file.display()))
}

fn payloads(file: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// 互動模式的 hook 在背景執行（FR-109-13）：中斷提示出現後，等它寫完一行。
fn wait_payload(tui: &Tui, file: &Path) {
    tui.wait("hook 寫出", || std::fs::read_to_string(file).unwrap_or_default().ends_with('\n'));
}

/// `source`、`reason`、`via`、`ommd_reason`；沒有的欄位是空字串。
fn fields(payload: &Value) -> [&str; 4] {
    ["source", "reason", "via", "ommd_reason"].map(|key| payload.get(key).map_or("", |v| v.as_str().unwrap()))
}

/// 模型要求執行一個長時間的命令；命令把自己的 PID 寫入 `proj/pid`。
fn sandbox_with_running_command() -> (Sandbox, u16) {
    let sb = Sandbox::new();
    sb.settings(recorder(&sb.path("hits")));
    let (_stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", "echo $$ > pid; exec sleep 300")])]);
    (sb, port)
}

fn command_pid(sb: &Sandbox) -> i64 {
    let mut pid = None;
    wait_for("命令開始執行", || {
        let text = std::fs::read_to_string(sb.path("proj/pid")).unwrap_or_default();
        pid = text.strip_suffix('\n').and_then(|t| t.parse().ok());
        pid.is_some()
    });
    pid.unwrap()
}

fn send_signal(pid: u32, signal: i32) {
    // SAFETY: 只對本測試啟動、尚未回收的行程送訊號。
    assert_eq!(unsafe { libc::kill(pid as libc::pid_t, signal) }, 0);
}

/// `-p`：SIGINT、SIGTERM 結束行程，不執行 hook，也不留下命令。
#[test]
fn d188_print_signals_end_without_the_hook() {
    for signal in [libc::SIGINT, libc::SIGTERM] {
        let (sb, port) = sandbox_with_running_command();
        let mut cmd = sb.command(port, &[&["-p", "go"], AUTO].concat());
        let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let pid = command_pid(&sb);
        send_signal(child.id(), signal);
        wait_for("ommd 結束", || child.try_wait().unwrap().is_some());
        let status = child.wait().unwrap();
        assert!(!status.success());
        if signal == libc::SIGTERM {
            assert_eq!(status.signal(), Some(signal), "{status}");
        }
        assert_eq!(payloads(&sb.path("hits")), Vec::<Value>::new(), "signal {signal}");
        wait_for("命令結束", || !alive(pid));
    }
}

/// 對照：`-p` 逾時會執行 hook。
#[test]
fn d188_print_timeout_runs_the_hook() {
    let (sb, port) = sandbox_with_running_command();
    assert!(!sb.print(port, &[&["-p", "go"], AUTO].concat(), &[("OMMD_TURN_TIMEOUT_SECS", "2")]));
    let got = payloads(&sb.path("hits"));
    assert_eq!(got.iter().map(fields).collect::<Vec<_>>(), [["system", "other", "", "timeout"]]);
}

/// 互動模式：SIGTERM、SIGHUP 結束 ommd，不執行 hook，也不留下命令。
#[test]
fn d188_interactive_signals_end_without_the_hook() {
    for signal in [libc::SIGTERM, libc::SIGHUP] {
        let (sb, port) = sandbox_with_running_command();
        let mut tui = Tui::start(&sb, port, BAR, AUTO);
        tui.send("go\r");
        let pid = command_pid(&sb);
        send_signal(tui.child.id(), signal);
        tui.wait_exit();
        assert_eq!(tui.child.wait().unwrap().signal(), Some(signal));
        assert_eq!(payloads(&sb.path("hits")), Vec::<Value>::new(), "signal {signal}");
        wait_for("命令結束", || !alive(pid));
    }
}

/// 對照：互動模式按 Esc 會執行 hook，ommd 繼續執行。
#[test]
fn d188_interactive_escape_runs_the_hook() {
    let (sb, port) = sandbox_with_running_command();
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    let pid = command_pid(&sb);
    tui.send(ESC);
    tui.wait_interrupted(1);
    wait_payload(&tui, &sb.path("hits"));
    let got = payloads(&sb.path("hits"));
    assert_eq!(got.iter().map(fields).collect::<Vec<_>>(), [["user", "stop", "terminal", ""]]);
    wait_for("命令結束", || !alive(pid));
    assert!(tui.child.try_wait().unwrap().is_none());
}

/// AC-109-13：權限提示時按 Esc 或 Ctrl+C，工具沒有執行。
#[test]
fn d188_interrupt_at_a_permission_prompt_is_a_denial() {
    for key in [ESC, CTRL_C] {
        let sb = Sandbox::new();
        sb.settings(recorder(&sb.path("hits")));
        let (_stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", "touch ran")])]);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        tui.send("go\r");
        tui.wait_menu("Bash command", 1);
        tui.send(key);
        tui.wait_interrupted(1);
        wait_payload(&tui, &sb.path("hits"));
        let got = payloads(&sb.path("hits"));
        assert_eq!(got.iter().map(fields).collect::<Vec<_>>(), [["user", "permission_denied", "terminal", ""]], "{key:?}");
        assert!(!sb.ran("ran"));
    }
}

/// AC-109-02 (a)(b)：停止互動會話的 turn 會執行 hook；要求方不明時是使用者。
#[test]
fn d188_stop_of_an_interactive_turn_runs_the_hook() {
    for requester in [None, Some("requester-session")] {
        let (sb, port) = sandbox_with_running_command();
        let mut tui = Tui::start(&sb, port, BAR, AUTO);
        tui.send("go\r");
        command_pid(&sb);
        let (id, _) = running_turn(&sb.path("interrupts"));
        let mut stop = sb.command(port, &["stop", &id]);
        if let Some(requester) = requester {
            stop.env("OMMD_SESSION_ID", requester);
        }
        let out = stop.output().unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).contains("Interrupt requested for session"), "{out:?}");
        tui.wait_interrupted(1);
        wait_payload(&tui, &sb.path("hits"));
        let got = payloads(&sb.path("hits"));
        assert_eq!(got.len(), 1, "{got:?}");
        let source = if requester.is_some() { "session" } else { "user" };
        assert_eq!(fields(&got[0]), [source, "stop", "", ""]);
        assert_eq!(got[0].get("ommd_source_session").and_then(Value::as_str), requester);
    }
}

/// 執行中 turn 的 session id 與行程。
fn running_turn(dir: &Path) -> (String, i64) {
    let mut found = None;
    wait_for("turn 登記", || {
        let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
        found = entries.map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "running")).and_then(|path| {
            let body: Value = serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
            Some((path.file_stem()?.to_str()?.to_string(), body["pid"].as_i64()?))
        });
        found.is_some()
    });
    found.unwrap()
}

/// turn 進行中的背景工作：短識別碼、turn 的 session id 與 worker 行程。
fn busy_background_job(lab: &Lab) -> (String, String, i64) {
    lab.settings(recorder(&lab.sb.path("hits")));
    let id = lab.sb.background(&["--trust-workspace", SLOW]);
    lab.sb.wait_slow_requests("背景工作送出請求", 0);
    let (turn, worker) = running_turn(&lab.sb.path("home/.moda/interrupts"));
    (id, turn, worker)
}

/// AC-109-02 (c)：以背景工作 id、其前綴、turn 的 session id 停止，都不執行 hook。
#[test]
fn d188_stop_of_a_background_job_skips_the_hook() {
    let refs: [fn(&str, &str) -> String; 3] =
        [|id, _| id.to_string(), |id, _| id[..id.len() - 2].to_string(), |_, turn| turn.to_string()];
    for pick in refs {
        let lab = Lab::new();
        let (id, turn, worker) = busy_background_job(&lab);
        let daemon = lab.sb.pid(&id);
        let target = pick(&id, &turn);
        let run = lab.sb.run(&["stop", &target]);
        assert_eq!((run.code, run.stdout.trim()), (Some(0), format!("Stopped session {id}").as_str()), "{target}: {}", run.stderr);
        assert_eq!(lab.sb.record(&id)["status"], "stopped");
        wait_for("背景行程結束", || !alive(daemon) && !alive(worker));
        assert_eq!(payloads(&lab.sb.path("hits")), Vec::<Value>::new(), "{target}");
    }
}

/// AC-109-02 (e)：`respawn` 不執行 hook，舊行程沒有殘留。
#[test]
fn d188_respawn_of_a_background_job_skips_the_hook() {
    let lab = Lab::new();
    let (id, _, worker) = busy_background_job(&lab);
    let daemon = lab.sb.pid(&id);
    let run = lab.sb.run(&["respawn", &id]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    wait_for("舊行程結束", || !alive(daemon) && !alive(worker));
    assert_ne!(lab.sb.pid(&id), daemon);
    assert_eq!(payloads(&lab.sb.path("hits")), Vec::<Value>::new());
}

/// 對照：背景工作的 turn 逾時會執行 hook。
#[test]
fn d188_background_timeout_runs_the_hook() {
    let mut lab = Lab::new();
    lab.sb.env("OMMD_TURN_TIMEOUT_SECS", "2");
    lab.settings(recorder(&lab.sb.path("hits")));
    lab.sb.background(&["--trust-workspace", SLOW]);
    wait_for("hook 執行", || !payloads(&lab.sb.path("hits")).is_empty());
    let got = payloads(&lab.sb.path("hits"));
    assert_eq!(got.iter().map(fields).collect::<Vec<_>>(), [["system", "other", "", "timeout"]]);
}
