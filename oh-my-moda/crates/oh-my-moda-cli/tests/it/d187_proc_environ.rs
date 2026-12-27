//! D-187：ommd 啟動的子程序不得由 `/proc` 讀到 ommd 行程的金鑰。
//!
//! 背景工作階段在 `d187_background.rs`。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::pty::Pty;
use crate::d187_support::d114_support::{READY, RUN_MKDIR, SLOW};
use crate::d187_support::{allow_mkdir, hook, Lab, KEYS, MARKER};
use serde_json::json;
use std::io::{Error, ErrorKind, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use crate::d187_support;
use crate::d114_support;

const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

#[track_caller]
fn print_mode(lab: &Lab, args: &[&str]) {
    let run = lab.sb.run(&[args, &["-p", RUN_MKDIR]].concat());
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

/// 互動模式；送出會觸發 Bash 工具的提示。
fn interactive(lab: &Lab) -> Pty {
    let mut pty = Pty::start(&lab.sb, &["--interactive"]);
    pty.wait_text(READY);
    pty.send(format!("{RUN_MKDIR}\r").as_bytes());
    pty
}

// ---- P1：由各種子程序讀取 ----

#[test]
fn bash_in_print_mode() {
    let mut lab = Lab::new();
    lab.bash_runs(&lab.probe("plain", &[]));
    print_mode(&lab, &[]);
    lab.assert_denied(1);
}

#[test]
fn bash_in_interactive_mode() {
    let mut lab = Lab::new();
    lab.bash_runs(&lab.probe("plain", &[]));
    let _pty = interactive(&lab);
    lab.assert_denied(1);
}

/// 命令結束後仍留在背景的行程。
#[test]
fn bash_background_command() {
    let mut lab = Lab::new();
    lab.bash_runs(&format!("{} >/dev/null 2>&1", lab.probe("detach", &[])));
    let _pty = interactive(&lab);
    lab.assert_denied(1);
}

#[test]
fn pre_tool_use_hook() {
    let mut lab = Lab::new();
    lab.bash_runs("true");
    let mut settings = hook("PreToolUse", &lab.probe("plain", &[]));
    settings["permissions"] = allow_mkdir()["permissions"].clone();
    lab.settings(settings);
    print_mode(&lab, &[]);
    lab.assert_denied(1);
}

#[test]
fn status_line() {
    let lab = Lab::new();
    lab.settings(json!({"statusLine": {"type": "command", "command": lab.probe("plain", &[])}}));
    let _pty = Pty::start(&lab.sb, &["--interactive"]);
    lab.assert_denied(1);
}

#[test]
fn stdio_mcp_server() {
    let lab = Lab::new();
    let start = format!("{}; exec python3 -I '{FAKE_MCP}'", lab.probe("plain", &[]));
    lab.sb.write("mcp.json", &json!({"mcpServers": {"t": {"command": "sh", "args": ["-c", start]}}}).to_string());
    print_mode(&lab, &["--mcp-config", lab.sb.path("mcp.json").to_str().unwrap()]);
    lab.assert_denied(1);
}

// ---- 由上層行程讀取：不受 Yama 限制，因此也驗得出 `mem`、`ptrace` 與 `process_vm_readv` ----

/// 離開作用域時終止並回收。
struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn denied<T>(result: std::io::Result<T>) -> bool {
    result.is_err_and(|e| e.kind() == ErrorKind::PermissionDenied)
}

/// 剛 `exec` 時還沒設定，所以等到讀不到為止。
#[track_caller]
fn wait_denied(pid: u32, what: &str) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !denied(std::fs::read(format!("/proc/{pid}/environ"))) {
        assert!(Instant::now() < deadline, "{what}：仍讀得到 environ");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn parent_cannot_read_or_trace() {
    let mut lab = Lab::new();
    lab.sb.env("MCP_SERVE_PORT", "0");
    lab.sb.env("OMMD_REMOTE_BIND", "127.0.0.1:0");
    lab.sb.env("OMMD_REMOTE_KEYS", "d187-fake-remote");
    for args in [&["-p", SLOW][..], &["mcp", "serve"], &["--remote-control", "d187"]] {
        let mut cmd = lab.sb.command(args);
        let child = Guard(cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
        let pid = child.0.id();
        wait_denied(pid, &format!("{args:?}"));
        for task in std::fs::read_dir(format!("/proc/{pid}/task")).unwrap() {
            let result = std::fs::read(task.unwrap().path().join("environ"));
            assert!(result.is_err(), "{args:?}：讀得到 task/*/environ");
        }
        assert!(denied(std::fs::File::open(format!("/proc/{pid}/mem"))), "{args:?}：mem");
        let (mut byte, pid) = (0u8, pid as libc::pid_t);
        let iov = |base: *mut libc::c_void| libc::iovec { iov_base: base, iov_len: 1 };
        // SAFETY: 只寫入本機的一個位元組；遠端位址無效時回 EFAULT，沒有權限時回 EPERM。
        let read = unsafe { libc::process_vm_readv(pid, &iov((&raw mut byte).cast()), 1, &iov(8 as *mut _), 1, 0) };
        assert_eq!((read, Error::last_os_error().raw_os_error()), (-1, Some(libc::EPERM)), "{args:?}：process_vm_readv");
        // SAFETY: 只嘗試附加到本測試啟動的行程；它隨後就被終止。
        let traced = unsafe { libc::ptrace(libc::PTRACE_SEIZE, pid, 0, 0) };
        assert_eq!((traced, Error::last_os_error().raw_os_error()), (-1, Some(libc::EPERM)), "{args:?}：ptrace");
    }
}

/// `prctl` 失敗（以 seccomp 模擬）時印一行警告後照常執行，不含任何變數的值。
#[test]
fn failure_warns_and_continues() {
    let lab = Lab::new();
    let mut cmd = lab.sb.command(&["-p", "hi"]);
    // SAFETY: 閉包只呼叫 prctl（async-signal-safe）。
    unsafe { cmd.pre_exec(reject_set_dumpable) };
    let out = cmd.stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("pong"));
    assert_eq!(stderr.lines().filter(|l| l.contains("/proc")).count(), 1, "{stderr}");
    assert!(!stderr.contains(MARKER), "{stderr}");
}

fn reject_set_dumpable() -> std::io::Result<()> {
    let op = |code: u32, jt, jf, k| libc::sock_filter { code: code as u16, jt, jf, k };
    let (load, equal, ret) = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K, libc::BPF_RET | libc::BPF_K);
    // seccomp_data：系統呼叫編號在位移 0，第一個參數在位移 16（低 32 位元，little-endian）。
    let mut filter = [
        op(load, 0, 0, 0),
        op(equal, 0, 3, libc::SYS_prctl as u32),
        op(load, 0, 0, 16),
        op(equal, 0, 1, libc::PR_SET_DUMPABLE as u32),
        op(ret, 0, 0, libc::SECCOMP_RET_ERRNO | libc::EPERM as u32),
        op(ret, 0, 0, libc::SECCOMP_RET_ALLOW),
    ];
    let program = libc::sock_fprog { len: filter.len() as u16, filter: filter.as_mut_ptr() };
    // SAFETY: program 在呼叫期間有效；核心會複製內容。
    let ok = unsafe {
        libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0
            && libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &program) == 0
    };
    if ok { Ok(()) } else { Err(Error::last_os_error()) }
}

// ---- P5：訊號與 `ps` ----

#[test]
fn ps_and_kill_still_see_ommd() {
    let mut lab = Lab::new();
    let out = lab.sb.path("proj/seen");
    // 命令的上層是 Bash 工具的 `sh`，或（`sh` 直接改執行命令時）ommd。
    lab.bash_runs(&format!(
        "p=$PPID; [ \"$(ps -o comm= -p $p)\" = ommd ] || p=$(ps -o ppid= -p $p | tr -d ' ')\n\
         {{ ps -o comm= -p $p; kill -0 $p && echo signal-ok; ps -o comm= --ppid $p | grep -c .; }} > '{0}.tmp'; mv '{0}.tmp' '{0}'",
        out.display()
    ));
    print_mode(&lab, &[]);
    let seen = std::fs::read_to_string(out).unwrap();
    let lines: Vec<&str> = seen.lines().collect();
    assert_eq!(lines[..2], ["ommd", "signal-ok"], "{seen}");
    assert_ne!(lines[2], "0", "{seen}");
}

/// Ctrl+C 中斷執行中的命令，ommd 繼續執行。
#[test]
fn ctrl_c_interrupts_the_command() {
    let mut lab = Lab::new();
    let pid_file = lab.sb.path("proj/sleep.pid");
    lab.bash_runs(&format!("echo $$ > '{0}.tmp'; mv '{0}.tmp' '{0}'; exec sleep 300", pid_file.display()));
    let mut pty = interactive(&lab);
    d187_support::wait_for("命令開始", || pid_file.exists());
    let pid: i64 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    pty.send(b"\x03");
    d187_support::wait_for("命令結束", || !d187_support::alive(pid));
    assert!(pty.running(), "{}", pty.text());
}

/// Ctrl+Z 後 `fg`：回到 shell，再回到 ommd。
#[test]
fn ctrl_z_and_fg() {
    let lab = Lab::new();
    let ommd = lab.sb.command(&[]);
    let mut shell = Command::new("bash");
    shell.args(["--norc", "--noprofile", "-i"]).env_clear().current_dir(lab.sb.path("proj")).env("PS1", "SHELL> ");
    shell.envs(ommd.get_envs().filter_map(|(k, v)| Some((k, v?))));
    let mut pty = Pty::spawn(shell, 40, 200, b"");
    pty.wait_text("SHELL> ");
    pty.send(format!("'{}' --interactive\r", env!("CARGO_BIN_EXE_ommd")).as_bytes());
    pty.wait_text(READY);
    pty.send(b"\x1a");
    pty.wait_text("Stopped");
    pty.send(b"stty -a | grep -o ' echo ' | tr -d ' ' | sed s/^/TTY-/\r");
    pty.wait_text("TTY-echo");
    pty.send(b"fg\r");
    std::thread::sleep(Duration::from_millis(500));
    pty.send(b"hello\r");
    pty.wait_text("pong");
}

// ---- P6：已知限制 ----

/// 以清空的環境啟動、自己帶有假金鑰的 shell，再由它執行 ommd。回傳探測到的 shell 讀取結果。
fn from_shell(lab: &Lab) -> std::process::Output {
    let ommd = lab.sb.command(&["-p", RUN_MKDIR]);
    let mut shell = Command::new("sh");
    shell.env_clear().envs(ommd.get_envs().filter_map(|(k, v)| Some((k, v?)))).current_dir(lab.sb.path("proj"));
    let script = format!("echo $$ > shell.pid; '{}' -p {RUN_MKDIR}; exit $?", env!("CARGO_BIN_EXE_ommd"));
    shell.args(["-c", &script]).stdin(Stdio::null()).output().unwrap()
}

/// 啟動 ommd 的 shell 若匯出了金鑰，子程序仍讀得到那個 shell。修正這一點時要一併改 docs/usage.md。
#[test]
fn known_limit_launching_shell_is_readable() {
    let mut lab = Lab::new();
    lab.bash_runs(&lab.probe("shell", &[]));
    let out = from_shell(&lab);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let readings = lab.readings();
    assert!(readings.iter().any(|r| r.0 == "shell" && r.2 == "environ" && r.3 == "leak"), "{readings:?}");
    assert!(readings.iter().filter(|r| r.0 == "ommd").all(|r| r.3 == "denied"), "{readings:?}");
}

/// 沙箱有自己的 PID namespace：看不到 ommd，也看不到啟動它的 shell。
#[test]
fn sandboxed_command_sees_neither() {
    let probe = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--unshare-pid", "true"];
    let runs = |name: &str, args: &[&str]| Command::new(name).args(args).output().is_ok_and(|o| o.status.success());
    if !runs("bwrap", &probe) || !runs("socat", &["-V"]) {
        assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "沒有可用的 bwrap 或 socat");
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）sandboxed_command_sees_neither：沒有可用的 bwrap 或 socat");
        return;
    }
    let mut lab = Lab::new();
    // 沙箱外的 PID 由 shell 寫入檔案，再交給探測腳本。
    lab.bash_runs(&format!("{} $(cat shell.pid)", lab.probe("shell", &[])));
    let mut settings = allow_mkdir();
    settings["sandbox"] = json!({"enabled": true});
    lab.settings(settings);
    let out = from_shell(&lab);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let readings = lab.readings();
    let given: Vec<_> = readings.iter().filter(|r| r.0 == "given").collect();
    assert!(!given.is_empty() && given.len() == readings.len(), "{readings:?}");
    assert!(given.iter().all(|r| r.3 == "absent"), "{readings:?}");
}

/// 四個假金鑰都確實傳給了 ommd，否則上面的「讀不到」沒有意義。
#[test]
fn keys_reach_ommd() {
    let lab = Lab::new();
    let cmd = lab.sb.command(&[]);
    for key in KEYS {
        assert!(cmd.get_envs().any(|(k, v)| k == key && v.is_some_and(|v| v.to_string_lossy().starts_with(MARKER))), "{key}");
    }
}
