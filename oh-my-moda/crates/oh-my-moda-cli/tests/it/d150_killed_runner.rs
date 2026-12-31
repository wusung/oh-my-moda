//! D-150：跑 PTY 測試的行程結束（被 SIGKILL、正常返回、panic）後，不得留下 `ommd`。
//!
//! 正式測試再啟動本測試執行檔跑 [`d150_helper`]，由它開兩組 PTY、各啟動一個互動模式的 `ommd`。
//! 只終止自己記下的 pid，且 pid 與啟動時間都相符才算同一個行程。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, STEP};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MODE: &str = "OMMD_D150_MODE";
const PIDS: &str = "OMMD_D150_PIDS";
/// 對照組確認 `ommd` 沒有跟著消失的觀察時間。
const STILL_THERE: Duration = Duration::from_secs(3);

/// （pid, `/proc/<pid>/stat` 第 22 欄的啟動時間）。
type Process = (libc::pid_t, u64);

/// 狀態與啟動時間；行程不存在時為 `None`。
fn stat(pid: libc::pid_t) -> Option<(char, u64)> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let mut fields = stat.rsplit_once(") ")?.1.split(' ');
    let state = fields.next()?.chars().next()?;
    Some((state, fields.nth(18)?.parse().ok()?))
}

fn alive((pid, start): Process) -> bool {
    stat(pid).is_some_and(|(state, at)| at == start && state != 'Z')
}

fn wait_until(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < STEP, "等不到{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 啟動一個互動模式的 `ommd` 並等到輸入列出現。`inherit_master` 為對照組：清掉主控端的 `FD_CLOEXEC`。
fn start_two(sb: &Sandbox, port: u16, inherit_master: bool) -> Vec<(pty::PtyChild, std::fs::File, std::fs::File)> {
    let ptys = [pty::open(Some((120, 40))), pty::open(Some((120, 40)))];
    if inherit_master {
        for (master, _) in &ptys {
            // SAFETY: fd 在 `master` 存活期間有效。
            assert_eq!(unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, 0) }, 0);
        }
    }
    let spawned = ptys.map(|(master, slave)| (pty::spawn(sb.command(port, &["--interactive"]), &slave), master, slave));
    for (_, master, _) in &spawned {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), seen.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        wait_until("提示列", || String::from_utf8_lossy(&seen.lock().unwrap()).contains("❯ "));
    }
    spawned.into()
}

/// 只在正式測試設定了環境變數時動作。
#[test]
#[ignore = "由本檔其他測試啟動"]
fn d150_helper() {
    let (Ok(mode), Ok(pids)) = (std::env::var(MODE), std::env::var(PIDS)) else { return };
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(Vec::new());
    let running = start_two(&sb, port, mode == "inherit");
    let lines: String = running
        .iter()
        .map(|(child, ..)| {
            let pid = child.id() as libc::pid_t;
            format!("{pid} {}\n", stat(pid).expect("ommd 在執行").1)
        })
        .collect();
    std::fs::write(format!("{pids}.tmp"), lines).unwrap();
    std::fs::rename(format!("{pids}.tmp"), &pids).unwrap();
    match mode.as_str() {
        "return" => {}
        "panic" => panic!("D-150 輔助行程依指示 panic"),
        // 等正式測試終止；上限之後返回，仍由 `PtyChild` 回收。
        _ => std::thread::sleep(STEP * 4),
    }
}

/// 輔助行程與它啟動的 `ommd`；丟棄時只終止這些記下的行程。
struct Runner {
    helper: Child,
    ommd: Vec<Process>,
    dir: tempfile::TempDir,
}

impl Runner {
    fn start(mode: &str) -> Self {
        // 輔助行程的沙盒建在這個目錄內：它被 SIGKILL 時也清得掉。
        let dir = tempfile::Builder::new().prefix("ommd-d150-").tempdir().unwrap();
        let pids = dir.path().join("pids");
        let log = std::fs::File::create(dir.path().join("helper.log")).unwrap();
        let helper = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "d150_killed_runner::d150_helper", "--nocapture"])
            .env(MODE, mode)
            .env(PIDS, &pids)
            .env("TMPDIR", dir.path())
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        let mut runner = Self { helper, ommd: Vec::new(), dir };
        runner.wait_for(&pids);
        runner
    }

    fn wait_for(&mut self, pids: &Path) {
        let start = Instant::now();
        while !pids.exists() {
            assert!(start.elapsed() < STEP * 2, "輔助行程沒有回報 pid：{}", self.log());
            std::thread::sleep(Duration::from_millis(10));
        }
        let text = std::fs::read_to_string(pids).unwrap();
        self.ommd = text
            .lines()
            .map(|l| {
                let (pid, start) = l.split_once(' ').unwrap();
                (pid.parse().unwrap(), start.parse().unwrap())
            })
            .collect();
        assert_eq!(self.ommd.len(), 2, "{text}");
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("helper.log")).unwrap_or_default()
    }

    fn kill_helper(&mut self) {
        self.helper.kill().unwrap();
        self.helper.wait().unwrap();
    }

    fn assert_ommd_gone(&self) {
        for &process in &self.ommd {
            wait_until(&format!("ommd {} 消失", process.0), || !alive(process));
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.helper.kill();
        let _ = self.helper.wait();
        for &(pid, start) in &self.ommd {
            if alive((pid, start)) {
                // SAFETY: pid 與啟動時間相符，是本測試的輔助行程啟動的 `ommd`。
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    }
}

#[test]
fn d150_killed_runner_leaves_no_ommd() {
    let mut runner = Runner::start("wait");
    assert!(runner.ommd.iter().all(|&p| alive(p)), "{}", runner.log());
    runner.kill_helper();
    runner.assert_ommd_gone();
}

#[test]
fn d150_returning_runner_leaves_no_ommd() {
    let mut runner = Runner::start("return");
    assert!(runner.helper.wait().unwrap().success(), "{}", runner.log());
    runner.assert_ommd_gone();
}

#[test]
fn d150_panicking_runner_leaves_no_ommd() {
    let mut runner = Runner::start("panic");
    assert!(!runner.helper.wait().unwrap().success(), "{}", runner.log());
    assert!(runner.log().contains("依指示 panic"), "{}", runner.log());
    runner.assert_ommd_gone();
}

/// 對照：只差主控端沒有 `FD_CLOEXEC`，`ommd` 收不到掛斷，強制終止後仍在。
#[test]
fn d150_control_inherited_master_keeps_ommd_alive() {
    let mut runner = Runner::start("inherit");
    runner.kill_helper();
    std::thread::sleep(STILL_THERE);
    assert!(runner.ommd.iter().all(|&p| alive(p)), "{:?} {}", runner.ommd, runner.log());
}
