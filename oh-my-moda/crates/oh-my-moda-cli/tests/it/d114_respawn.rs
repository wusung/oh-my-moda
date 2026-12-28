//! D-114（FR-293-17）與 D-127（FR-062-06）：`respawn` 的信任判定與 `--all`。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, ENTER};
use crate::d114_support::*;
use crate::d114_support;

/// 紀錄為未信任、不含 `-p`、仍在執行。
fn untrusted_running(sb: &Sandbox) -> String {
    let id = sb.background(&["--trust-workspace", SLOW]);
    sb.edit_record(&id, |r| r["trust"]["level"] = "untrusted".into());
    id
}

#[test]
fn ac24_untrusted_respawn_keeps_the_old_process() {
    let sb = Sandbox::new();
    let id = untrusted_running(&sb);
    let pid = sb.pid(&id);
    let r = sb.run(&["respawn", &id]);
    assert_eq!((r.code, r.stderr), (Some(1), no_terminal_text(&sb.path("proj"))));
    assert!(alive(pid) && sb.pid(&id) == pid);

    let mut pty = Pty::start(&sb, &["respawn", &id]);
    pty.wait_dialog(DIALOG);
    pty.send(ENTER);
    assert_eq!(pty.exit_code(), Some(1), "{}", pty.text());
    assert!(alive(pid) && sb.pid(&id) == pid);

    let mut pty = Pty::start(&sb, &["respawn", &id]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    assert_eq!(pty.exit_code(), Some(0), "{}", pty.text());
    assert_ne!(sb.pid(&id), pid);
    assert_eq!(sb.record(&id)["trust"]["level"], "exact");
}

#[test]
fn ac24_trusted_respawn_does_not_ask() {
    let sb = Sandbox::new();
    let id = sb.background(&["--trust-workspace", SLOW]);
    let pid = sb.pid(&id);
    // 基準在重啟前記下：重啟後才讀的話，新行程的請求可能已經算在裡面。
    let before = sb.wait_slow_requests("舊行程送出請求", 0);
    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(!alive(pid) && sb.pid(&id) != pid);
    sb.wait_slow_requests("重啟後的行程送出請求", before);
}

#[test]
fn ac25_all_skips_untrusted_in_any_order() {
    for untrusted_first in [true, false] {
        let sb = Sandbox::new();
        let first = sb.background(&["--trust-workspace", SLOW]);
        std::thread::sleep(std::time::Duration::from_millis(1100)); // created_unix 以秒為單位
        let second = sb.background(&["--trust-workspace", SLOW]);
        let (bad, good) = if untrusted_first { (first, second) } else { (second, first) };
        sb.edit_record(&bad, |r| r["trust"]["level"] = "untrusted".into());
        let (bad_pid, good_pid) = (sb.pid(&bad), sb.pid(&good));
        let r = sb.run(&["respawn", "--all"]);
        assert_eq!(r.code, Some(1), "{}", r.stderr);
        assert!(r.stderr.contains(&bad) && r.stderr.contains("is not trusted"), "{}", r.stderr);
        assert!(alive(bad_pid) && sb.pid(&bad) == bad_pid);
        assert!(!alive(good_pid) && sb.pid(&good) != good_pid);
    }
}

#[test]
fn ac25_parent_only_respawn_warns_on_stderr() {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.write("proj/sub/.claude/settings.json", ALLOW_MKDIR);
    sb.cwd("proj/sub");
    let id = sb.background(&[SLOW]);
    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let line = ignored_text("1 permissions.allow entry", ".claude/settings.json");
    assert!(r.stderr.lines().any(|l| l == line), "{}", r.stderr);
}

/// FR-036-08：舊紀錄 argv 含 -p/--print → respawn 報錯、結束碼 1、不停舊行程、不改紀錄。
#[test]
fn respawn_with_print_in_argv_errors() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", ALLOW_MKDIR);
    let id = sb.background(&["--trust-workspace", SLOW]);
    let pid = sb.pid(&id);
    // 模擬舊紀錄：argv 裡帶了 -p
    sb.edit_record(&id, |r| {
        let argv = r["argv"].as_array_mut().unwrap();
        argv.push("-p".into());
    });
    let record_before = sb.record(&id);

    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(1), "{}", r.stderr);
    assert!(
        r.stderr.contains("was started with --print, which can't be combined with --bg"),
        "{}",
        r.stderr
    );
    assert!(alive(pid) && sb.pid(&id) == pid, "舊行程不得被停止");
    assert_eq!(sb.record(&id), record_before, "紀錄不得改變");

    // respawn --all：含 -p 的舊紀錄被略過，另一個正常的工作階段照常重啟
    let good = sb.background(&["--trust-workspace", SLOW]);
    let good_pid = sb.pid(&good);
    let r = sb.run(&["respawn", "--all"]);
    assert_eq!(r.code, Some(1), "{}", r.stderr);
    assert!(alive(pid) && sb.pid(&id) == pid, "舊紀錄的 pid 不得變");
    assert!(!alive(good_pid) && sb.pid(&good) != good_pid, "正常工作階段應被重啟");

    // `--trust-workspace -- "-p"`：prompt 本身含 `-p` 不是旗標，respawn 應成功
    let id2 = sb.background(&["--trust-workspace", "--", "-p", SLOW]);
    let r = sb.run(&["respawn", &id2]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
}

/// D-127／AC-062-05。
#[test]
fn all_restarts_running_sessions_only() {
    let sb = Sandbox::new();
    let stopped = sb.background(&["--trust-workspace", SLOW]);
    assert_eq!(sb.run(&["stop", &stopped]).code, Some(0));
    wait_for("停止", || !alive(sb.pid(&stopped)));
    let running = [sb.background(&["--trust-workspace", SLOW]), sb.background(&["--trust-workspace", SLOW])];
    let (record, pids) = (sb.record(&stopped), [sb.pid(&running[0]), sb.pid(&running[1])]);

    let r = sb.run(&["respawn", "--all", &running[0]]);
    assert_eq!(r.code, Some(2), "{}", r.stderr);
    assert_eq!([sb.pid(&running[0]), sb.pid(&running[1])], pids);

    let r = sb.run(&["respawn", "--all"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    for (id, pid) in running.iter().zip(pids) {
        assert!(sb.pid(id) != pid && r.stdout.contains(id.as_str()), "{}", r.stdout);
        assert_eq!(sb.run(&["stop", id]).code, Some(0));
    }
    assert_eq!(sb.record(&stopped), record);

    let r = sb.run(&["respawn", "--all"]);
    assert_eq!((r.code, r.stdout.trim()), (Some(0), "No running background sessions to respawn"), "{}", r.stderr);
    assert_eq!(sb.record(&stopped), record);
}
