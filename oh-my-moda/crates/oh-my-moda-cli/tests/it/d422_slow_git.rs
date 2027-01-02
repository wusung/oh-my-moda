//! D-422：組系統提示時的 git 不可擋住中斷，也要有逾時（REQ-109 FR-109-10、AC-109-09）。
//! `PATH` 前放假 `git`，有 `slow` 檔時 `status` 會停住；只終止測試自己記下的行程。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR, ESC, STEP};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const UNAVAILABLE: &str = "- git: status unavailable";
/// 中斷後行程與子行程結束的上限；沒有修正時要等假 git 結束（60 秒）。
const PROMPT_EXIT: Duration = Duration::from_secs(8);

struct SlowGit {
    sb: Sandbox,
}

impl SlowGit {
    fn new(slow: bool) -> Self {
        let sb = Sandbox::new();
        let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|dir| dir.join("git"))
            .find(|git| git.is_file())
            .expect("找不到 git");
        let git = |args: &[&str]| {
            let status = Command::new(&real)
                .current_dir(sb.path("proj"))
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "{args:?}");
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["commit", "-q", "--allow-empty", "-m", "init"]);
        std::fs::create_dir_all(sb.path("bin")).unwrap();
        let script = format!(
            "#!/bin/sh\ncase \" $* \" in *\" status \"*)\n  if [ -e '{slow}' ]; then sleep 60 & echo \"$$ $!\" >> '{pids}'; wait; fi ;;\nesac\nexec '{real}' \"$@\"\n",
            slow = sb.path("slow").display(),
            pids = sb.path("pids").display(),
            real = real.display(),
        );
        std::fs::write(sb.path("bin/git"), script).unwrap();
        std::fs::set_permissions(sb.path("bin/git"), std::fs::Permissions::from_mode(0o755)).unwrap();
        if slow {
            std::fs::write(sb.path("slow"), "").unwrap();
        }
        Self { sb }
    }

    fn command(&self, port: u16, args: &[&str]) -> Command {
        let mut cmd = self.sb.command(port, args);
        let mut path: Vec<PathBuf> = vec![self.sb.path("bin")];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        cmd.env("PATH", std::env::join_paths(path).unwrap());
        cmd
    }

    /// 假 git 與它的子行程。
    fn pids(&self) -> Vec<i32> {
        let text = std::fs::read_to_string(self.sb.path("pids")).unwrap_or_default();
        text.split_whitespace().filter_map(|p| p.parse().ok()).collect()
    }

    fn wait_hanging(&self) {
        wait("假 git 停在 status", STEP, || self.pids().len() >= 2);
    }

    fn wait_git_gone(&self) {
        wait("假 git 與子行程結束", PROMPT_EXIT, || !self.pids().iter().any(|&pid| alive(pid)));
    }
}

impl Drop for SlowGit {
    fn drop(&mut self) {
        for pid in self.pids().into_iter().filter(|&pid| alive(pid)) {
            // SAFETY: 只送訊號給本測試的假 git 記下的行程。
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

/// 行程存在且不是殭屍。
fn alive(pid: i32) -> bool {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    stat.rsplit_once(") ").is_some_and(|(_, rest)| !rest.starts_with('Z'))
}

fn wait(what: &str, limit: Duration, ok: impl Fn() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < limit, "等不到{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// `-p` 執行到結束，回傳系統提示。
fn print_system(git: &SlowGit) -> String {
    let (stub, port) = Stub::start(vec![]);
    let mut child = git.command(port, &["--print", "go"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > STEP {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd -p 沒有結束");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let system = &stub.request(1)["system"];
    match system.as_str() {
        Some(text) => text.to_string(),
        None => system.as_array().unwrap().iter().filter_map(|b| b["text"].as_str()).collect(),
    }
}

#[test]
fn d422_signals_end_print_mode_and_the_git_processes() {
    for signal in [libc::SIGINT, libc::SIGTERM] {
        let git = SlowGit::new(true);
        let (stub, port) = Stub::start(vec![]);
        let mut child = git.command(port, &["--print", "go"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        git.wait_hanging();
        // SAFETY: 本測試剛啟動、尚未回收的子行程。
        unsafe { libc::kill(child.id() as i32, signal) };
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > PROMPT_EXIT {
                let _ = child.kill();
                let _ = child.wait();
                panic!("訊號 {signal} 後 ommd 沒有結束");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        git.wait_git_gone();
        assert_eq!(stub.received(), 0);
    }
}

#[test]
fn d422_esc_interrupts_the_turn_and_the_next_message_works() {
    let git = SlowGit::new(true);
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::spawn(git.command(port, &["--interactive"]), BAR);
    tui.wait_count("❯ ", 1);
    tui.send("go\r");
    git.wait_hanging();
    tui.send(ESC);
    git.wait_git_gone();
    assert_eq!(stub.received(), 0);
    std::fs::remove_file(git.sb.path("slow")).unwrap();
    tui.send("\x15again\r");
    tui.wait("第二則訊息送出", || stub.received() == 1);
}

#[test]
fn d422_a_git_timeout_still_sends_the_request() {
    let git = SlowGit::new(true);
    let system = print_system(&git);
    assert!(system.contains(UNAVAILABLE) && !system.contains("(clean)"), "{system}");
    git.wait_git_gone();
}

#[test]
fn d422_a_working_git_reports_the_branch_as_before() {
    let system = print_system(&SlowGit::new(false));
    assert!(system.contains("- git: branch main (clean)\n") && !system.contains(UNAVAILABLE), "{system}");
}
