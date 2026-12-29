//! D-317：找出 Bash 命令的子孫行程（Linux /proc，不執行 `ps`）。
//!
//! `parse_stat` 解析 `/proc/<pid>/stat`；`descendants` 從給定的行程群組
//! 出發，遞迴找出跨群組的子孫行程（排除起點群組內的行程、pid 0／1，
//! 與 ommd 自己）。非 Linux 平台回傳空清單，維持僅停止行程群組的行為。

use std::collections::{HashMap, HashSet};
use std::process;

/// 一個 `/proc/<pid>/stat` 解析出的行程快照。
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
pub(crate) fn parse_stat(text: &str) -> Option<Proc> {
    let close = text.rfind(')')?;
    let (head, tail) = text.split_at(close);
    let tail = &tail[1..]; // 去掉 ')'

    let pid: u32 = head.split_whitespace().next()?.parse().ok()?;

    let mut fields = tail.split_whitespace();
    let state: char = fields.next()?.chars().next()?;
    let ppid: u32 = fields.next()?.parse().ok()?;
    let pgid: u32 = fields.next()?.parse().ok()?;
    // 欄位 3..=18（session … itrealvalue）共 16 個，第 22 欄為啟動時間。
    for _ in 0..16 {
        fields.next()?;
    }
    let start_time: u64 = fields.next()?.parse().ok()?;

    Some(Proc { pid, ppid, pgid, state, start_time })
}

/// 從 `pgids` 所代表的行程群組出發，找出所有需要額外停止的子孫行程。
///
/// 起點為群組內的行程（由 `killpg` 已處理），沿 `ppid` 遞迴向下遍歷；
/// 最終結果排除起點群組內的行程、pid 0 與 1、以及 ommd 自己。
#[cfg(target_os = "linux")]
pub(crate) fn descendants(all: &[Proc], pgids: &[u32]) -> Vec<Proc> {
    let my_pid = process::id();
    let pgid_set: HashSet<u32> = pgids.iter().copied().collect();

    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for p in all {
        children.entry(p.ppid).or_default().push(p.pid);
    }
    let by_pid: HashMap<u32, &Proc> = all.iter().map(|p| (p.pid, p)).collect();

    let mut result: Vec<Proc> = Vec::new();
    let mut visited: HashSet<u32> = HashSet::new();
    let mut stack: Vec<u32> = all
        .iter()
        .filter(|p| pgid_set.contains(&p.pgid))
        .map(|p| p.pid)
        .collect();

    while let Some(pid) = stack.pop() {
        if !visited.insert(pid) {
            continue;
        }
        for &child in children.get(&pid).into_iter().flatten() {
            if visited.contains(&child) {
                continue;
            }
            let Some(cp) = by_pid.get(&child) else { continue };
            if cp.pid == 0 || cp.pid == 1 || cp.pid == my_pid {
                continue;
            }
            if pgid_set.contains(&cp.pgid) {
                // 起點群組內的行程：killpg 已處理，不列入結果，但仍用來尋找子孫。
                stack.push(child);
                continue;
            }
            result.push(Proc {
                pid: cp.pid,
                ppid: cp.ppid,
                pgid: cp.pgid,
                state: cp.state,
                start_time: cp.start_time,
            });
            stack.push(child);
        }
    }

    result.sort_by_key(|p| p.pid);
    result
}

/// 非 Linux：沒有 /proc，回傳空清單，維持僅停止行程群組的現行行為。
#[cfg(not(target_os = "linux"))]
pub(crate) fn descendants(_all: &[Proc], _pgids: &[u32]) -> Vec<Proc> {
    Vec::new()
}

#[cfg(test)]
mod tests;
