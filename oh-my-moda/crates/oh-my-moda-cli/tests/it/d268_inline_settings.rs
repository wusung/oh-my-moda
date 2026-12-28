//! D-268（安全）：`--settings` 的行內 JSON 存成會話專用的檔案，不共用固定的路徑。
#![cfg(unix)]

use crate::d114_support::{alive, wait_for, SLOW};
use crate::d235_support::*;
use crate::d248_support::*;
use serde_json::Value;
use crate::d248_support;
use crate::d114_support;
use crate::d235_support;

const DENY_BASH: &str = r#"{"permissions":{"deny":["Bash"]}}"#;
const DENY_WRITE: &str = r#"{"permissions":{"deny":["Write"]}}"#;
const DIR: &str = "home/.local/state/ommd/settings";

/// `TMPDIR` 在沙盒內：未修正的程式把行內 JSON 寫到這裡，不碰真實的 /tmp。
fn repos() -> Repos {
    let mut r = Repos::new();
    let tmp = r.str("tmp");
    r.0.env("TMPDIR", &tmp);
    r
}

fn stored(r: &Repos) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(r.path(DIR)) else { return Vec::new() };
    entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

#[test]
fn l4_simultaneous_sessions_use_their_own_settings() {
    let r = repos();
    std::thread::scope(|scope| {
        for i in 0..8 {
            let r = &r;
            scope.spawn(move || {
                let (ran, written) = (format!("ran{i}"), format!("proj/w{i}"));
                let calls = || vec![bash(&format!("touch '{}'", r.str(&ran))), r.write_call(&written)];
                let settings = if i % 2 == 0 { DENY_BASH } else { DENY_WRITE };
                let out = r.session("proj", &["--settings", settings], calls());
                assert_eq!((out.results[0].0, out.results[1].0), (i % 2 == 0, i % 2 == 1), "{i}：{:?}", out.results);
                assert_eq!((r.exists(&ran), r.exists(&written)), (i % 2 == 1, i % 2 == 0), "{i}");
            });
        }
    });
    assert!(stored(&r).is_empty());
}

#[test]
fn l4_file_is_private_and_removed_at_exit() {
    let r = repos();
    let look = bash(r#"f=$OMMD_SETTINGS_FILE; stat -c '%a %F' "$f" "$(dirname "$f")"; echo "$f"; cat "$f""#);
    let out = r.session("proj", &["--settings", DENY_WRITE], vec![look]);
    let result: Value = serde_json::from_str(out.ok(0)).unwrap();
    let lines: Vec<&str> = result["stdout"].as_str().unwrap().lines().collect();
    assert_eq!((lines[0], lines[1], lines[3]), ("600 regular file", "700 directory", DENY_WRITE));
    assert!(lines[2].starts_with(&r.str(DIR)), "{}", lines[2]);
    assert!(!std::path::Path::new(lines[2]).exists() && stored(&r).is_empty());
    // 以錯誤結束也一樣。
    let run = r.run(&["--settings", DENY_WRITE, "--mcp-config", "gone", "-p", "hi"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert!(stored(&r).is_empty());
}

#[test]
fn l4_link_at_the_old_shared_path_is_not_followed() {
    let r = repos();
    r.write("victim", "keep");
    r.link(&r.str("victim"), "tmp/ommd-settings-override.json");
    let out = r.session("proj", &["--settings", DENY_BASH], vec![bash("true")]);
    out.err(0);
    assert_eq!(std::fs::read_to_string(r.path("victim")).unwrap(), "keep");
}

/// 無法建立檔案時結束，不會略過設定照常執行；目錄是連結時不跟隨。
#[test]
fn l4_failed_write_stops_the_session() {
    for link in [false, true] {
        let r = repos();
        if link {
            r.write("elsewhere/keep", "");
            std::fs::create_dir_all(r.path("home/.local/state/ommd")).unwrap();
            r.link(&r.str("elsewhere"), DIR);
        } else {
            r.write("home/.local/state/ommd", "not a directory");
        }
        let run = r.run(&["--settings", DENY_BASH, "--worktree", "foo", "-p", "hi"]);
        assert_eq!(run.code, Some(1), "{}", run.stderr);
        assert!(run.stderr.contains("--settings") && !run.stderr.contains("Bash"), "{}", run.stderr);
        assert_eq!((r.requests().iter().filter(|q| q.starts_with("POST")).count(), r.has_branch("foo")), (0, false));
        assert!(!link || std::fs::read_dir(r.path("elsewhere")).unwrap().count() == 1);
    }
}

#[test]
fn l4_background_worker_keeps_its_settings() {
    let mut bg = Bg::new();
    let tmp = bg.str("tmp");
    bg.repos.0.env("TMPDIR", &tmp);
    let ran = bg.str("ran");
    let call = || vec![bash(&format!("sleep 1; touch '{ran}'"))];
    let done = bg.background_in("proj", &["--worktree", "foo", "--settings", DENY_BASH, "--trust-workspace", "hi"], call());
    done.out.err(0);
    bg.respawn(&done.id, call()).out.err(0);
    assert!(!bg.exists("ran") && stored(&bg).is_empty());
}

/// 使用中的檔案不會被別的會話清掉；行程被強制結束後，由下一次啟動清掉。
#[test]
fn l4_only_abandoned_files_are_swept() {
    let r = repos();
    let id = r.background(&["--settings", DENY_BASH, "--trust-workspace", SLOW]);
    r.wait_slow_requests("背景工作送出請求", 0);
    let used = stored(&r);
    assert_eq!(used.len(), 1, "前景的檔案已移除，只剩 worker 的：{used:?}");
    r.write(&format!("{DIR}/notes.txt"), "not ours");
    r.session("proj", &["--settings", DENY_WRITE], vec![]);
    assert!(stored(&r).contains(&used[0]));

    let (pid, pgid) = (r.pid(&id), r.record(&id)["pgid"].as_i64().unwrap());
    // SAFETY: 只對本測試建立的背景行程群組送訊號。
    unsafe { libc::killpg(pgid as i32, libc::SIGKILL) };
    wait_for("背景行程結束", || !alive(pid));
    wait_for("檔案被清掉", || {
        r.session("proj", &["--settings", DENY_WRITE], vec![]);
        stored(&r) == ["notes.txt"]
    });
}
