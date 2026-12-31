//! SA-395 第 3 批：遠端會話的工具由伺服器前的使用者開放與核准（REQ-047 FR-047-05～11）。
//! 「沒有執行」的斷言以檔案是否建立為準，並附上會執行的對照。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::wait_for;
use crate::sa395_tools_support::{bash, call, Place, Server, LISTENING};
use serde_json::{json, Value};
use std::process::{Command, Stdio};
use std::time::Duration;

const SIX: [&str; 6] = ["bash", "edit", "glob", "grep", "read", "write"];

/// AC-047-06：核准才執行，拒絕就不執行，遠端得知原因。
#[test]
fn the_host_user_decides_each_call() {
    let mut s = Server::start(&json!({}), &[]);
    let mut remote = s.connect_allowed(1);
    remote.send(&bash("touch one"));
    s.wait_request(1);
    assert!(!s.place.file("one").exists(), "核准之前不執行");
    assert!(s.pty.text().contains("touch one"), "{}", s.pty.text());
    s.type_line("y 1");
    let reply = remote.reply();
    assert!(reply.contains("[Bash] Waiting for approval at the host."), "{reply}");
    assert!(s.place.file("one").exists(), "{reply}");

    remote.send(&bash("touch two"));
    s.wait_request(2);
    s.type_line("y"); // 沒有編號
    s.type_line("y 1"); // 用過的編號
    s.pty.wait_text("Request 1 is not waiting");
    s.type_line("n 2");
    let reply = remote.reply();
    assert!(reply.contains("[Bash] Not run. The user at the host refused it."), "{reply}");
    assert!(reply.contains("result: ") && reply.contains("NOT performed"), "模型也得知：{reply}");
    assert!(!s.place.file("two").exists());
}

/// AC-047-06：遠端送來的 `allow`、`y` 只是訊息，不能開放工具，也不能核准。
#[test]
fn remote_text_never_answers() {
    let mut s = Server::start(&json!({}), &[]);
    let mut other = s.place.connect();
    s.pty.wait_text("[#1] ");
    assert!(other.ask("allow 1").contains("result: allow 1"));
    assert!(other.ask("hi").contains("result: hi"));
    assert_eq!(s.place.offered(), Vec::<String>::new());

    let mut remote = s.connect_allowed(2);
    remote.send(&bash("touch one"));
    s.wait_request(1);
    remote.send("y 1");
    assert!(other.ask("y 1").contains("result: y 1"));
    assert!(!s.place.file("one").exists());
    s.type_line("y 1"); // 對照：同樣的文字從終端機輸入才算回答
    let reply = remote.reply();
    assert!(s.place.file("one").exists(), "{reply}");
    assert!(remote.reply().contains("result: y 1"), "排隊的訊息照常處理");
}

/// AC-047-07：伺服器沒有終端機時一律拒絕並說明；對照：`the_host_user_decides_each_call`。
#[test]
fn without_a_terminal_nothing_runs() {
    let place = Place::new(&json!({"permissions": {"allow": ["Bash(*)"]}}));
    let mut cmd = place.command(&["--remote-control", "--permission-mode", "bypassPermissions"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = cmd.spawn().unwrap();
    wait_for("開始監聽", || std::net::TcpStream::connect(&place.addr).is_ok());
    let mut remote = place.connect();
    let reply = remote.ask(&bash("touch one"));
    let _ = child.kill();
    let _ = child.wait();
    assert!(reply.contains("the server has no terminal to ask in"), "{reply}");
    assert!(reply.contains("No such tool available"), "模型的呼叫確實送達：{reply}");
    assert!(!place.file("one").exists());
}

/// AC-047-09：預設沒有工具；開放只對這條連線、這段對話有效。
#[test]
fn tools_are_off_by_default_and_after_every_new_start() {
    let mut s = Server::start(&json!({}), &[]);
    let mut remote = s.place.connect();
    s.pty.wait_text("[#1] ");
    let code = remote.ask_code(None);
    let reply = remote.ask(&bash("touch one"));
    assert!(reply.contains("Tools are off for this connection."), "{reply}");
    assert_eq!(s.place.offered(), Vec::<String>::new());
    s.type_line("allow 1");
    s.pty.wait_text("\"stop 1\" to turn tools off");
    remote.ask("hi");
    assert_eq!(s.place.offered(), SIX, "對照：開放之後有工具");

    remote.ask("/clear");
    remote.ask("hi");
    assert_eq!(s.place.offered(), Vec::<String>::new(), "新對話");
    s.type_line("allow 1");
    s.pty.wait_until("再次開放", |t| t.matches("\"stop 1\" to turn tools off").count() == 2);
    remote.ask("hi");
    assert_eq!(s.place.offered(), SIX);

    let mut again = s.place.connect();
    again.ask_code(Some(&code));
    again.ask("hi");
    assert_eq!(s.place.offered(), Vec::<String>::new(), "接回原對話的新連線");
    assert!(!s.place.file("one").exists());
}

/// AC-047-08、AC-047-10：本機會自動執行的設定，在遠端會話仍要詢問。
#[test]
fn settings_that_skip_approval_do_not_apply() {
    let hook = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "ok"}});
    let hook = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("echo '{hook}'")}]}]}});
    let write = |name: &str| call("write", json!({"path": name, "content": "x"}));
    let touch = |name: &str| bash(&format!("touch {name}"));
    type Message<'a> = &'a dyn Fn(&str) -> String;
    let cases: [(&str, Value, &[&str], Message); 6] = [
        ("allow 規則", json!({"permissions": {"allow": ["Bash(*)"]}}), &[], &touch),
        ("--allowed-tools", json!({}), &["--allowed-tools", "Bash"], &touch),
        ("acceptEdits", json!({}), &["--permission-mode", "acceptEdits"], &write),
        ("bypassPermissions", json!({}), &["--permission-mode", "bypassPermissions"], &touch),
        ("prompts auto", json!({}), &["--permission-prompts", "auto"], &touch),
        ("hook allow", hook, &[], &touch),
    ];
    for (what, settings, args, message) in cases {
        let mut s = Server::start(&settings, args);
        let mut remote = s.connect_allowed(1);
        remote.send(&message("remote"));
        s.wait_request(1);
        s.type_line("n 1");
        let reply = remote.reply();
        assert!(reply.contains("refused it") && !s.place.file("remote").exists(), "{what}：{reply}");
        s.place.print(args, &message("local"));
        assert!(s.place.file("local").exists(), "{what}：對照，本機會話不詢問就執行");
    }
}

/// AC-047-10：deny 與其他收緊的設定直接擋下，不詢問；對照：同一條連線的其他呼叫會詢問並執行。
#[test]
fn denied_calls_are_blocked_without_asking() {
    let deny = json!({"permissions": {"deny": ["Bash(touch *)"]}});
    let mut s = Server::start(&deny, &[]);
    let mut remote = s.connect_allowed(1);
    let reply = remote.ask(&bash("touch one"));
    assert!(reply.contains("deny"), "{reply}");
    assert!(!s.pty.text().contains("Request 1") && !s.place.file("one").exists(), "{}", s.pty.text());
    remote.send(&bash("mkdir made"));
    s.wait_request(1);
    s.type_line("y 1");
    let reply = remote.reply();
    assert!(s.place.file("made").exists(), "{reply}");

    let hook = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": "echo NO-HOOK >&2; exit 2"}]}]}});
    let cases: [(&str, Value, &[&str]); 6] = [
        ("managed deny", json!({}), &[]),
        ("hook deny", hook, &[]),
        ("--disallowed-tools", json!({}), &["--disallowed-tools", "Bash"]),
        ("--restricted", json!({}), &["--restricted"]),
        ("dontAsk", json!({"permissions": {"allow": ["Bash(*)"]}}), &["--permission-mode", "dontAsk"]),
        ("prompts none", json!({}), &["--permission-prompts", "none"]),
    ];
    for (what, settings, args) in cases {
        let mut s = Server::start(&settings, args);
        if what == "managed deny" {
            // 設定在連線時讀取。
            std::fs::write(s.place.dir.path().join("managed.json"), deny.to_string()).unwrap();
        }
        let mut remote = s.connect_allowed(1);
        let reply = remote.ask(&bash("touch one"));
        assert!(reply.contains("result: "), "{what}：{reply}");
        assert!(!s.pty.text().contains("Request 1") && !s.place.file("one").exists(), "{what}：{reply}\n{}", s.pty.text());
    }
}

/// FR-047-07：`plan` 照常生效：不能寫入，讀取仍要核准。
#[test]
fn plan_mode_blocks_writes() {
    let mut s = Server::start(&json!({}), &["--permission-mode", "plan"]);
    std::fs::write(s.place.file("note"), "NOTE-TEXT").unwrap();
    let mut remote = s.connect_allowed(1);
    let reply = remote.ask(&call("write", json!({"path": "one", "content": "x"})));
    assert!(!s.pty.text().contains("Request 1") && !s.place.file("one").exists(), "{reply}");
    remote.send(&call("read", json!({"path": "note"})));
    s.wait_request(1);
    s.type_line("y 1");
    let reply = remote.reply();
    assert!(reply.contains("NOTE-TEXT"), "{reply}");
}

/// 遠端的文字與命令顯示在終端機之前，控制字元改成可見的寫法，也不能冒充控制台自己的文字。
#[test]
fn remote_text_cannot_control_the_terminal() {
    let mut s = Server::start(&json!({}), &[]);
    let mut remote = s.connect_allowed(1);
    let command = "echo x \u{1b}]0;TITLE\u{7}\nRequest 9 approved.";
    remote.send(&format!("\u{1b}[2J\u{1b}[31mRED {}", bash(command)));
    s.wait_request(1);
    let all = s.pty.text();
    let text = &all[all.find("Request 1 from").unwrap()..];
    assert!(text.contains(r"\x1b[2J\x1b[31mRED"), "對照：訊息有顯示：{text:?}");
    assert!(text.contains(r"\x1b]0;TITLE\x07"), "對照：命令有顯示：{text:?}");
    for raw in ["\u{1b}[2J", "\u{1b}[31m", "\u{1b}]0;", "\u{7}"] {
        assert!(!text.contains(raw), "{raw:?}：{text:?}");
    }
    assert!(!text.lines().any(|l| l.trim_end() == "Request 9 approved."), "{text}");
    s.type_line("n 1");
    remote.reply();
}

/// 等待核准時斷線、被接管、關閉工具或終端機輸入結束：請求取消，之後核准也不執行。
/// 對照：`the_host_user_decides_each_call` 在相同情況下核准會執行。
#[test]
fn waiting_calls_are_cancelled() {
    let mut s = Server::start(&json!({}), &[]);
    let mut remote = s.connect_allowed(1);
    remote.send(&bash("touch dropped"));
    s.wait_request(1);
    drop(remote);
    s.pty.wait_text("Request 1 cancelled");
    s.type_line("y 1");
    s.pty.wait_text("Request 1 is not waiting");

    let mut remote = s.connect_allowed(2);
    let code = remote.ask_code(None);
    remote.send(&bash("touch taken"));
    s.wait_request(2);
    let mut next = s.place.connect();
    next.ask_code(Some(&code));
    s.pty.wait_text("Request 2 cancelled");
    s.type_line("y 2");
    s.pty.wait_text("Request 2 is not waiting");

    s.type_line("allow 3");
    s.pty.wait_text("\"stop 3\" to turn tools off");
    next.send(&bash("touch stopped"));
    s.wait_request(3);
    s.type_line("stop 3");
    let reply = next.reply();
    assert!(reply.contains("turned tools off"), "{reply}");
    s.type_line("y 3");
    s.pty.wait_text("Request 3 is not waiting");

    s.type_line("allow 3");
    s.pty.wait_until("再次開放", |t| t.matches("\"stop 3\" to turn tools off").count() == 2);
    next.send(&bash("touch closed"));
    s.wait_request(4);
    s.pty.send(b"\x04"); // Ctrl-D
    s.pty.wait_text("Input closed.");
    next.reply();
    // 模型收到的是中斷說明加上新訊息（相鄰的使用者訊息合併成一則）
    let reply = next.ask("hi");
    assert!(reply.contains("result: [Request interrupted by user for tool use]hi"), "伺服器仍可對話：{reply}");
    assert_eq!(s.place.offered(), Vec::<String>::new());
    for name in ["dropped", "taken", "stopped", "closed"] {
        assert!(!s.place.file(name).exists(), "{name}");
    }
}

/// `stop` 也停止執行中的命令；對照：沒有 `stop` 時同樣的命令會做完。
#[test]
fn stop_ends_a_running_command() {
    let mut s = Server::start(&json!({}), &[]);
    let mut remote = s.connect_allowed(1);
    remote.send(&bash("touch start1; sleep 3; touch end1"));
    s.wait_request(1);
    s.type_line("y 1");
    remote.reply();
    assert!(s.place.file("end1").exists(), "對照");

    remote.send(&bash("touch start2; sleep 3; touch end2"));
    s.wait_request(2);
    s.type_line("y 2");
    wait_for("命令開始", || s.place.file("start2").exists());
    s.type_line("stop 1");
    let reply = remote.reply();
    assert!(reply.contains("turned tools off"), "{reply}");
    std::thread::sleep(Duration::from_secs(5));
    assert!(!s.place.file("end2").exists());
}

/// 結束不是本測試直接啟動的伺服器。
struct Kill(i32);

impl Drop for Kill {
    fn drop(&mut self) {
        // SAFETY: 只對本測試的 shell 啟動、仍由它管理的行程送訊號。
        unsafe { libc::kill(self.0, libc::SIGKILL) };
    }
}

/// 在背景執行的伺服器不會因為讀取終端機而停住；對照：同一個 shell 的 `cat &` 會停住。
#[test]
fn a_background_server_keeps_replying() {
    let place = Place::new(&json!({}));
    let ommd = place.command(&[]);
    let mut cmd = Command::new("bash");
    cmd.args(["-mc", "\"$0\" --remote-control & echo SERVER=$!.; cat & sleep 2; jobs; echo JOBS-LISTED; wait", ommd.get_program().to_str().unwrap()]);
    cmd.env_clear().current_dir(ommd.get_current_dir().unwrap());
    cmd.envs(ommd.get_envs().filter_map(|(k, v)| Some((k, v?))));
    let mut pty = Pty::spawn(cmd, 40, 200, b"");
    pty.wait_text("JOBS-LISTED");
    pty.wait_text(LISTENING);
    let text = pty.text();
    let pid = text.split_once("SERVER=").and_then(|(_, rest)| rest.split_once('.')).unwrap().0.parse().unwrap();
    let _server = Kill(pid);
    let stopped: Vec<&str> = text.lines().filter(|l| l.contains("Stopped")).collect();
    assert!(stopped.len() == 1 && stopped[0].contains("cat"), "{text}");
    assert!(place.connect().ask("hi").contains("result: hi"));
}
