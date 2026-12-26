//! 登記的擁有者是否還在（FR-073-23）。
//!
//! ommd 被 `kill -9` 時，沙箱內的行程隨後才由核心終止，期間仍能換掉連結。
//! 所以每個命令有一個 id，放在 `bwrap` 的參數中；ommd 與帶有該 id 的行程都不在了，才算結束。

use oh_my_moda_config::link_registry::Run;

/// 放 id 的環境變數；設定後立刻取消，命令看不到它。
const MARK: &str = "OMMD_SANDBOX_RUN";

/// 讓 `bwrap` 的命令列帶有 `id`。
pub(super) fn mark_args(id: &str) -> [&str; 5] {
    ["--setenv", MARK, id, "--unsetenv", MARK]
}

/// 本行程。
pub(super) fn this_process() -> Option<Run> {
    let pid = std::process::id();
    Some(Run { pid, start: start_time(pid)?, boot: boot_id()? })
}

fn boot_id() -> Option<String> {
    Some(std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?.trim().to_string())
}

/// 行程的啟動時間；不存在或已結束（殭屍）時為 `None`。
fn start_time(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // 第 2 欄是以括號包住的名稱，可能含空白與括號。
    let mut fields = stat.rsplit_once(')')?.1.split_ascii_whitespace();
    if matches!(fields.next()?, "Z" | "X") {
        return None;
    }
    fields.nth(18)?.parse().ok()
}

/// 執行命令的 ommd 還在。
pub(super) fn is_running(run: &Run) -> bool {
    run.pid != 0 && boot_id().as_ref() == Some(&run.boot) && start_time(run.pid) == Some(run.start)
}

/// 命令 `id` 的沙箱還有行程。
pub(super) fn has_sandbox(id: &str) -> bool {
    let contains = |cmdline: Vec<u8>| cmdline.split(|b| *b == 0).any(|arg| arg == id.as_bytes());
    let numeric = |name: &std::ffi::OsStr| name.as_encoded_bytes().iter().all(u8::is_ascii_digit);
    let Ok(entries) = std::fs::read_dir("/proc") else { return true }; // 無從得知時不得當成已結束
    let processes = entries.flatten().filter(|e| numeric(&e.file_name()));
    processes.filter_map(|e| std::fs::read(e.path().join("cmdline")).ok()).any(contains)
}

#[cfg(test)]
mod tests;
