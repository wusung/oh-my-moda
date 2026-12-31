//! 執行中 hook 的行程群組登記表（D-188）：ommd 因訊號或 `exit` 結束時不會執行 Drop，
//! 由這裡終止還在執行的 hook。

use std::sync::atomic::{AtomicI32, Ordering};

/// 同時登記的上限；用滿時多出的 hook 只靠 `kill_on_drop` 與 `TreeGuard`。
const CAPACITY: usize = 256;

static SLOTS: [AtomicI32; CAPACITY] = [const { AtomicI32::new(0) }; CAPACITY];

/// 一格登記；`release` 或丟棄時清除。
pub(super) struct Slot(Option<usize>);

impl Slot {
    pub(super) fn claim(pid: Option<u32>) -> Self {
        let pgid = pid.and_then(|pid| i32::try_from(pid).ok()).filter(|pgid| *pgid > 0);
        Self(pgid.and_then(|pgid| {
            SLOTS.iter().position(|s| s.compare_exchange(0, pgid, Ordering::SeqCst, Ordering::SeqCst).is_ok())
        }))
    }

    /// 子行程回收後立刻呼叫：pid 之後可能分給別的行程。只清一次，清掉後這一格可能已是別人的。
    pub(super) fn release(&mut self) {
        if let Some(i) = self.0.take() {
            SLOTS[i].store(0, Ordering::SeqCst);
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.release();
    }
}

/// 終止所有執行中的 hook 行程群組。只做 atomic load 與 `killpg`，可在訊號處理函式中呼叫。
pub fn kill_live_trees() {
    for slot in &SLOTS {
        let pgid = slot.load(Ordering::SeqCst);
        if pgid > 0 {
            // SAFETY: killpg 只送訊號；pgid 是本程序 spawn、尚未回收的子行程。
            unsafe { libc::killpg(pgid, libc::SIGKILL) };
        }
    }
}

#[cfg(test)]
mod tests;
