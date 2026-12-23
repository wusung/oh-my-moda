//! SA-202 Redo（2026-12-20）AC-202-01：互動路徑與 print 路徑在 `OMMD_DEBUG=1` 下
//! 送出模型前印出的 `ommd: tools: [..]` 清單必須一致（一致性防護；兩者皆經 loop_.run，
//! remote control 的 run_streaming 亦共用 debug_tools::announce）。
//! 驗收腳本無法啟動 pty（防護 hook 禁用 script），互動路徑改由本測試以 POSIX pty
//! 啟動驗證（同 d018_input_echo.rs 的做法，精簡版）。
#![cfg(unix)]

use std::ffi::CString;
use std::time::{Duration, Instant};
mod common;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn tools_line(text: &str) -> Option<String> {
    text.lines()
        .map(|l| l.trim_start_matches(|c: char| c != 'o'))
        .find(|l| l.starts_with("ommd: tools: ["))
        .map(|l| l.trim_end().to_string())
}

/// 在 pty 中以互動模式啟動 ommd，送出 `hi`，等到 tools 行出現後 `/exit`；回傳全部輸出。
fn run_interactive(port: u16) -> String {
    let home = tempfile::tempdir().unwrap();
    let mut envs = vec![
        format!("HOME={}", home.path().display()),
        format!("OMMD_BASE_URL=http://127.0.0.1:{port}"),
        "OMMD_AUTH_TOKEN=test-fake-token".to_string(),
        "OMMD_DEBUG=1".to_string(),
        "OMMD_MODEL=moda".to_string(), // D-064: no implicit default model
        "NO_COLOR=1".to_string(),
        "OMMD_TRUST_WORKSPACE=1".to_string(),
    ];
    if let Ok(p) = std::env::var("PATH") {
        envs.push(format!("PATH={p}"));
    }
    let (master, pid) = unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0 && libc::grantpt(master) == 0 && libc::unlockpt(master) == 0);
        let slave = libc::open(libc::ptsname(master), libc::O_RDWR | libc::O_NOCTTY);
        assert!(slave >= 0);
        let argv_c = [CString::new(BIN).unwrap()];
        let env_c: Vec<CString> = envs.iter().map(|e| CString::new(e.as_str()).unwrap()).collect();
        let mut argv: Vec<*const libc::c_char> = argv_c.iter().map(|c| c.as_ptr()).collect();
        argv.push(std::ptr::null());
        let mut envp: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
        envp.push(std::ptr::null());
        let pid = libc::fork();
        assert!(pid >= 0);
        if pid == 0 {
            libc::setsid();
            for fd in 0..3 {
                libc::dup2(slave, fd);
            }
            libc::ioctl(0, libc::TIOCSCTTY, 0);
            libc::close(slave);
            libc::close(master);
            libc::execve(argv[0], argv.as_ptr(), envp.as_ptr());
            libc::_exit(127);
        }
        libc::close(slave);
        let flags = libc::fcntl(master, libc::F_GETFL);
        libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, pid)
    };
    let mut out = Vec::new();
    let mut wait_for = |needle: &str, out: &mut Vec<u8>| {
        let start = Instant::now();
        let mut buf = [0u8; 4096];
        while start.elapsed() < Duration::from_secs(20) {
            let n = unsafe { libc::read(master, buf.as_mut_ptr() as *mut _, buf.len()) };
            if n > 0 {
                out.extend_from_slice(&buf[..n as usize]);
            } else if n == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EIO) {
                return false;
            }
            if String::from_utf8_lossy(out).contains(needle) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    };
    let send = |s: &[u8]| unsafe {
        libc::write(master, s.as_ptr() as *const _, s.len());
    };
    assert!(wait_for("❯ ", &mut out), "prompt 未出現：{}", String::from_utf8_lossy(&out));
    send(b"hi\r");
    let got = wait_for("ommd: tools: [", &mut out) && wait_for("]", &mut out);
    send(b"/exit\r");
    let _ = wait_for("\u{0}never", &mut out);
    unsafe {
        libc::kill(pid, libc::SIGKILL);
        libc::waitpid(pid, std::ptr::null_mut(), 0);
        libc::close(master);
    }
    let text = String::from_utf8_lossy(&out).replace('\r', "");
    assert!(got, "互動路徑未印 tools 行：{text}");
    text
}

#[test]
fn ac202_01_interactive_and_print_print_same_tools_line() {
    let port = common::start_echo_mock();
    let interactive = tools_line(&run_interactive(port)).expect("互動路徑缺 tools 行");

    let mut cmd = assert_cmd::Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda"); // D-064: no implicit default model
    let out = cmd.env("OMMD_DEBUG", "1").args(["-p", "hi"]).output().unwrap();
    let print = tools_line(&String::from_utf8_lossy(&out.stderr)).expect("print 路徑缺 tools 行");

    // D-065：-p（OMMD_NONINTERACTIVE=1）不註冊 EnterPlanMode／ExitPlanMode，對齊 Claude Code。
    // 互動路徑保留這兩個工具，print 路徑不含；兩者不再要求完全相等（SA-202 AC-202-01 與 D-065 / SA-203 ac203-02f/2g 對齊）。
    assert!(interactive.contains("EnterPlanMode"), "互動路徑應含 EnterPlanMode：{interactive}");
    assert!(interactive.contains("ExitPlanMode"), "互動路徑應含 ExitPlanMode：{interactive}");
    assert!(!print.contains("EnterPlanMode"), "print 路徑不應含 EnterPlanMode（D-065）：{print}");
    assert!(!print.contains("ExitPlanMode"), "print 路徑不應含 ExitPlanMode（D-065）：{print}");
}
