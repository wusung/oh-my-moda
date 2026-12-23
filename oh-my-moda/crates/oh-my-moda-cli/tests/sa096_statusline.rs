//! SA-096 (REQ-076)：statusLine 執行端黑箱測試。以真實 pty 啟動 `ommd --interactive`，
//! settings 放在隔離 HOME 的 `~/.ommd/settings.json`，依時間表送出輸入，
//! 只用 slash command，不呼叫模型。
#![cfg(unix)]

use std::ffi::CString;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

struct Run {
    /// (收到的時間, 累積輸出)；CR 已移除。
    chunks: Vec<(Duration, String)>,
}

impl Run {
    fn text(&self) -> String {
        self.chunks.iter().map(|(_, s)| s.as_str()).collect()
    }
    /// `needle` 第一次出現在輸出中的時間。
    fn first_seen(&self, needle: &str) -> Option<Duration> {
        let mut acc = String::new();
        for (t, s) in &self.chunks {
            acc.push_str(s);
            if acc.contains(needle) {
                return Some(*t);
            }
        }
        None
    }
}

fn write_settings(home: &Path, status_line: serde_json::Value) {
    let dir = home.join(".ommd");
    std::fs::create_dir_all(&dir).unwrap();
    let body = serde_json::json!({ "statusLine": status_line });
    std::fs::write(dir.join("settings.json"), body.to_string()).unwrap();
}

/// 在 100x30 的 pty 中執行 `ommd --interactive`，依 `steps`（時間, 輸入）送出輸入。
fn run_pty(home: &Path, work: &Path, steps: &[(u64, &[u8])], deadline: Duration) -> Run {
    let envs = [
        format!("HOME={}", home.display()),
        format!("OMMD_SESSIONS_DIR={}", home.join("sessions").display()),
        "OMMD_AUTH_TOKEN=test-fake-token".to_string(),
        "OMMD_BASE_URL=http://127.0.0.1:9".to_string(),
        "NO_COLOR=1".to_string(),
        "OMMD_TRUST_WORKSPACE=1".to_string(),
        "LC_ALL=C.UTF-8".to_string(),
        format!("PATH={}", std::env::var("PATH").unwrap_or_default()),
    ];
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0);
        assert_eq!(libc::grantpt(master), 0);
        assert_eq!(libc::unlockpt(master), 0);
        let slave = libc::open(libc::ptsname(master), libc::O_RDWR | libc::O_NOCTTY);
        assert!(slave >= 0);
        let ws = libc::winsize { ws_row: 30, ws_col: 100, ws_xpixel: 0, ws_ypixel: 0 };
        libc::ioctl(slave, libc::TIOCSWINSZ, &ws);
        let argv_c = [CString::new(BIN).unwrap(), CString::new("--interactive").unwrap()];
        let env_c: Vec<CString> = envs.iter().map(|e| CString::new(e.as_str()).unwrap()).collect();
        let work_c = CString::new(work.to_string_lossy().as_bytes()).unwrap();
        let pid = libc::fork();
        assert!(pid >= 0);
        if pid == 0 {
            libc::setsid();
            libc::dup2(slave, 0);
            libc::dup2(slave, 1);
            libc::dup2(slave, 2);
            libc::ioctl(0, libc::TIOCSCTTY, 0);
            libc::close(slave);
            libc::close(master);
            libc::chdir(work_c.as_ptr());
            let mut argv: Vec<*const libc::c_char> = argv_c.iter().map(|c| c.as_ptr()).collect();
            argv.push(std::ptr::null());
            let mut envp: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
            envp.push(std::ptr::null());
            libc::execve(argv[0], argv.as_ptr(), envp.as_ptr());
            libc::_exit(127);
        }
        libc::close(slave);
        let flags = libc::fcntl(master, libc::F_GETFL);
        libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
        let start = Instant::now();
        let mut next = 0;
        let mut chunks = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            if next < steps.len() && start.elapsed() >= Duration::from_millis(steps[next].0) {
                let data = steps[next].1;
                libc::write(master, data.as_ptr() as *const _, data.len());
                next += 1;
            }
            let n = libc::read(master, buf.as_mut_ptr() as *mut _, buf.len());
            if n > 0 {
                let s = String::from_utf8_lossy(&buf[..n as usize]).replace('\r', "");
                chunks.push((start.elapsed(), s));
                continue;
            }
            let mut status = 0;
            if libc::waitpid(pid, &mut status, libc::WNOHANG) == pid {
                break;
            }
            if start.elapsed() > deadline {
                libc::kill(pid, libc::SIGKILL);
                libc::waitpid(pid, &mut status, 0);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        libc::close(master);
        Run { chunks }
    }
}

fn dirs() -> (tempfile::TempDir, tempfile::TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

#[test]
fn ac076_01_02_shows_output_and_passes_session_json() {
    let (home, work) = dirs();
    let dump = work.path().join("stdin.json");
    let cmd = format!("cat > '{}'; echo '[test]'", dump.display());
    write_settings(home.path(), serde_json::json!({ "type": "command", "command": cmd }));
    let run = run_pty(home.path(), work.path(), &[(1500, b"/exit\n")], Duration::from_secs(20));
    let text = run.text();
    assert!(text.contains("[test]"), "status line output missing:\n{text}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&dump).unwrap()).unwrap();
    assert!(v["model"]["display_name"].is_string(), "{v}");
    assert!(v["context_window"]["used_percentage"].is_number(), "{v}");
    assert!(v["workspace"]["current_dir"].is_string(), "{v}");
    assert!(v["session_id"].is_string(), "{v}");
    assert!(v["version"].is_string(), "{v}");
}

#[test]
fn ac076_03_refresh_interval_runs_every_second() {
    let (home, work) = dirs();
    let count = work.path().join("count");
    let cmd = format!("echo x >> '{}'; echo tick", count.display());
    write_settings(home.path(), serde_json::json!({ "type": "command", "command": cmd, "refreshInterval": 1 }));
    run_pty(home.path(), work.path(), &[(3600, b"/exit\n")], Duration::from_secs(20));
    let runs = std::fs::read_to_string(&count).unwrap_or_default().lines().count();
    assert!(runs >= 3, "expected >=3 runs in ~3.6s, got {runs}");
}

#[test]
fn ac076_04_slow_script_is_killed_and_ui_stays_responsive() {
    let (home, work) = dirs();
    let pidfile = work.path().join("pid");
    let cmd = format!("sleep 30 & echo $! > '{}'; wait", pidfile.display());
    write_settings(home.path(), serde_json::json!({ "type": "command", "command": cmd }));
    let run = run_pty(home.path(), work.path(), &[(500, b"/help\n"), (6500, b"/exit\n")], Duration::from_secs(25));
    let help_at = run.first_seen("Available slash commands").expect("help output");
    assert!(help_at < Duration::from_secs(3), "UI blocked: /help answered at {help_at:?}");
    let pid: i32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
    assert_ne!(unsafe { libc::kill(pid, 0) }, 0, "sleep 30 must be terminated after 5s timeout");
}

#[test]
fn ac076_06_statusline_delete_removes_setting() {
    let (home, work) = dirs();
    write_settings(home.path(), serde_json::json!({ "type": "command", "command": "echo hi" }));
    let out = Command::new(BIN)
        .args(["statusline", "delete"])
        .env("HOME", home.path())
        .current_dir(work.path())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let body = std::fs::read_to_string(home.path().join(".ommd/settings.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert!(v.get("statusLine").is_none(), "{body}");
}

#[test]
fn ac076_05_control_sequences_are_filtered() {
    let (home, work) = dirs();
    let cmd = r"printf 'SAFE\033]52;c;ZXZpbA==\007-OK\033[2J\n'";
    write_settings(home.path(), serde_json::json!({ "type": "command", "command": cmd }));
    let run = run_pty(home.path(), work.path(), &[(1500, b"/exit\n")], Duration::from_secs(20));
    let text = run.text();
    assert!(text.contains("SAFE-OK"), "filtered output missing:\n{text}");
    assert!(!text.contains("]52;"), "OSC 52 must not reach the terminal:\n{text}");
    assert!(!text.contains("\x1b[2J"), "clear-screen must not reach the terminal:\n{text}");
}
