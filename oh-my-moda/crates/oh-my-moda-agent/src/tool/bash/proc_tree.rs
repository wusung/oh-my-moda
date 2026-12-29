//! D-317：找出 Bash 命令的子孫行程（Linux /proc，不執行 `ps`）。
//!
//! [`Tree`] 在送出第一個訊號之前取得子孫清單，之後只用這份清單停止它們：shell 一結束，
//! 子行程的父行程就變成 1，再也無法從行程群組找到。
//!
//! `parse_stat` 解析 `/proc/<pid>/stat`；`descendants` 從給定的行程群組
//! 出發，遞迴找出跨群組的子孫行程（排除起點群組內的行程、pid 0／1，
//! 與 ommd 自己）。非 Linux 平台回傳空清單，維持僅停止行程群組的行為。

use std::collections::{HashMap, HashSet};
use std::process;

/// 一個 `/proc/<pid>/stat` 解析出的行程快照。
#[derive(Clone, Debug)]
pub(crate) struct Proc {
    pub pid: u32,
    pub ppid: u32,
    pub pgid: u32,
    pub state: char,
    pub start_time: u64,
}

/// 解析 `/proc/<pid>/stat` 的內容。
///
/// 第 2 欄（程式名稱）可能含空白與括號，因此從最後一個 `)` 之後開始
/// 切欄位。欄位不足或解析失敗回傳 `None`，不會 panic。
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn parse_stat(text: &str) -> Option<Proc> {
    let close = text.rfind(')')?;
    let (head, tail) = text.split_at(close);
    let tail = &tail[1..]; // 去掉 ')'

    let pid: u32 = head.split_whitespace().next()?.parse().ok()?;

    let mut fields = tail.split_whitespace();
    let state: char = fields.next()?.chars().next()?;
    let ppid: u32 = fields.next()?.parse().ok()?;
    let pgid: u32 = fields.next()?.parse().ok()?;
    // 第 6～21 欄（session … itrealvalue）共 16 個，第 22 欄為啟動時間。
    for _ in 0..16 {
        fields.next()?;
    }
    let start_time: u64 = fields.next()?.parse().ok()?;

    Some(Proc { pid, ppid, pgid, state, start_time })
}

/// 從 `pgids` 所代表的行程群組出發，找出所有需要額外停止的子孫行程。
///
/// 群組內的行程由 `killpg` 處理，不列入；也排除 pid 0 與 1、以及 ommd 自己。
pub(crate) fn descendants(all: &[Proc], pgids: &[u32]) -> Vec<Proc> {
    below(all, pgids, &HashSet::new())
}

/// 同上，起點另外加上 `roots` 這些行程（本身不列入，除非也是其他起點的子孫）。
fn below(all: &[Proc], pgids: &[u32], roots: &HashSet<u32>) -> Vec<Proc> {
    let mut children: HashMap<u32, Vec<&Proc>> = HashMap::new();
    for p in all {
        children.entry(p.ppid).or_default().push(p);
    }
    let mut stack: Vec<u32> = all.iter().filter(|p| pgids.contains(&p.pgid) || roots.contains(&p.pid)).map(|p| p.pid).collect();
    let mut visited: HashSet<u32> = HashSet::new();
    let mut found: HashMap<u32, Proc> = HashMap::new();
    while let Some(pid) = stack.pop() {
        if !visited.insert(pid) {
            continue;
        }
        for child in children.get(&pid).into_iter().flatten() {
            if child.pid <= 1 || child.pid == process::id() {
                continue;
            }
            if !pgids.contains(&child.pgid) {
                found.insert(child.pid, (*child).clone());
            }
            stack.push(child.pid);
        }
    }
    let mut found: Vec<Proc> = found.into_values().collect();
    found.sort_by_key(|p| p.pid);
    found
}

/// 停止行程群組時，要一併停止的子孫行程。
pub(crate) struct Tree {
    pgids: Vec<u32>,
    procs: Vec<Proc>,
}

impl Tree {
    /// 必須在對 `pgids` 送出第一個訊號之前呼叫。編號 0、1 忽略。
    pub(crate) fn capture(pgids: &[u32]) -> Self {
        let pgids: Vec<u32> = pgids.iter().copied().filter(|&pgid| super::proc_group::can_signal_group(pgid)).collect();
        let procs = if pgids.is_empty() { Vec::new() } else { descendants(&snapshot_procs(), &pgids) };
        Self { pgids, procs }
    }

    /// 等待期間呼叫：加入仍存活的子孫新產生的子行程。
    pub(crate) fn grow(&mut self) {
        self.add(&snapshot_procs());
    }

    fn add(&mut self, all: &[Proc]) {
        let known = |p: &Proc| self.procs.iter().any(|k| k.pid == p.pid && k.start_time == p.start_time);
        let roots = all.iter().filter(|p| known(p)).map(|p| p.pid).collect();
        let new: Vec<Proc> = below(all, &self.pgids, &roots).into_iter().filter(|p| !known(p)).collect();
        self.procs.extend(new);
    }

    pub(crate) fn any_alive(&self) -> bool {
        self.procs.iter().any(alive)
    }

    /// 只送給身分相符而且還在執行的行程（見 [`alive`]）。
    pub(crate) fn signal(&self, sig: libc::c_int) {
        for proc in self.procs.iter().filter(|p| p.pid > 1 && alive(p)) {
            // SAFETY: kill 只送訊號，不涉及記憶體；剛核對過 pid 仍是同一個行程。
            unsafe { libc::kill(proc.pid as libc::pid_t, sig) };
        }
    }
}

/// 讀取 `/proc/<pid>/stat` 的位元組，以 `from_utf8_lossy` 轉成文字，
/// 避免非 UTF-8 的程式名稱導致整行被略過。讀不到回傳 `None`。
#[cfg(target_os = "linux")]
fn read_stat(pid: u32) -> Option<String> {
    let Ok(bytes) = std::fs::read(format!("/proc/{pid}/stat")) else { return None };
    Some(String::from_utf8_lossy(&bytes).to_string())
}

/// 快取目前 /proc 下所有可解析的行程（行程樹停止用；不執行 `ps`）。
/// 讀不到或解析失敗的行程略過，不會 panic。
#[cfg(target_os = "linux")]
pub(crate) fn snapshot_procs() -> Vec<Proc> {
    let mut out: Vec<Proc> = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return out };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let Some(text) = read_stat(pid) else { continue };
        if let Some(p) = parse_stat(&text) {
            out.push(p);
        }
    }
    out
}

/// 該快照的行程是否仍存活：重讀 `/proc/<pid>/stat`，`start_time` 與
/// 快照相同（避免 pid 被重複使用時誤殺其他行程）且狀態非 `Z`（殭屍）
/// 才算存活。
#[cfg(target_os = "linux")]
pub(crate) fn alive(proc: &Proc) -> bool {
    if proc.pid == 0 {
        return false;
    }
    let Some(text) = read_stat(proc.pid) else { return false };
    match parse_stat(&text) {
        Some(p) => p.pid == proc.pid && p.start_time == proc.start_time && p.state != 'Z',
        None => false,
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn snapshot_procs() -> Vec<Proc> {
    Vec::new()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn alive(_proc: &Proc) -> bool {
    false
}

#[cfg(test)]
mod tests;
