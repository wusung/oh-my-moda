use super::*;
use std::process::Command;

#[test]
fn a_reused_or_finished_pid_is_not_the_owner() {
    let run = this_process().unwrap();
    assert!(is_running(&run));
    for other in [
        Run { start: run.start + 1, ..run.clone() },
        Run { boot: "another".to_string(), ..run.clone() },
        Run { pid: 0, ..run.clone() },
    ] {
        assert!(!is_running(&other), "{other:?}");
    }
    let mut child = Command::new("sleep").arg("60").spawn().unwrap();
    let start = start_time(child.id()).unwrap();
    child.kill().unwrap();
    // 尚未回收的殭屍行程不算執行中。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while start_time(child.id()) == Some(start) && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert_eq!(start_time(child.id()), None);
    child.wait().unwrap();
}

#[test]
fn sandboxes_are_found_by_an_exact_argument() {
    let id = uuid::Uuid::new_v4().to_string();
    let mut child = Command::new("sh").args(["-c", "sleep 60; :", &id]).spawn().unwrap();
    // 輪詢到 has_sandbox(&id) 為真，避免 exec 尚未設定 cmdline 時讀到空值。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut found = false;
    while std::time::Instant::now() < deadline {
        if has_sandbox(&id) {
            found = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(found, "has_sandbox(&id) 在 10 秒內未為真");
    let prefix = has_sandbox(&id[..8]);
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(found && !prefix);
    assert!(!has_sandbox(&id));
}
