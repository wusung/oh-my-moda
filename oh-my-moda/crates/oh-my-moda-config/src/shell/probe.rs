//! 執行候選程式，確認它是 bash（FR-320-01：1 秒內沒有成功就不採用）。

use super::Shell;
use std::io::Read;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(5);
/// 以 `sh` 的名稱執行時 bash 是 POSIX 模式，語法不同，不採用。
const CHECK: &str = r#"[ -n "$BASH_VERSION" ] && ! shopt -qo posix && printf 'bash=%s\n' "$BASH_VERSION""#;

/// bash 的版本；不是可用的 bash 時回傳原因。
pub(super) fn version(path: &Path) -> Result<String, &'static str> {
    const NOT_BASH: &str = "not a usable bash";
    let deadline = Instant::now() + LIMIT;
    // 環境與實際執行命令時相同
    let mut cmd = Shell::bash(path.to_path_buf(), String::new()).command(CHECK);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    let mut child = loop {
        match cmd.spawn() {
            Ok(child) => break child,
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && Instant::now() < deadline => std::thread::sleep(POLL),
            Err(_) => return Err(NOT_BASH),
        }
    };
    let output = read_until(&mut child, deadline);
    let status = output.as_ref().and_then(|_| wait_until(&mut child, deadline));
    let Some((output, status)) = output.zip(status) else {
        kill(&mut child);
        return Err("no answer within 1 second");
    };
    let version = output.lines().find_map(|l| l.strip_prefix("bash=")).filter(|v| !v.is_empty() && status.success());
    version.map(str::to_string).ok_or(NOT_BASH)
}

/// 讀到輸出結束；逾時回傳 `None`。讀取的執行緒在程式被終止後結束。
fn read_until(child: &mut Child, deadline: Instant) -> Option<String> {
    let stdout = child.stdout.take()?;
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = stdout.take(4096).read_to_end(&mut text);
        let _ = send.send(String::from_utf8_lossy(&text).into_owned());
    });
    receive.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok()
}

fn wait_until(child: &mut Child, deadline: Instant) -> Option<std::process::ExitStatus> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(POLL),
            _ => return None,
        }
    }
}

/// 終止整個行程群組並回收。
fn kill(child: &mut Child) {
    // 尚未回收，所以 pid 仍屬於這個子行程
    #[cfg(unix)]
    if matches!(child.try_wait(), Ok(None)) {
        // SAFETY: killpg 只送訊號，不涉及記憶體。
        unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
    }
    let _ = child.kill();
    let _ = child.wait();
}
