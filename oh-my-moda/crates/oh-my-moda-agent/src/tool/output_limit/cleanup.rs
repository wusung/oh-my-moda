//! 行程結束時刪除私有暫存目錄（FR-294-07）。
//!
//! `process::exit` 與訊號不會執行 `Drop`，所以另外登記路徑，由 `atexit` 與訊號處理函式刪除。
//! 訊號處理函式只用 atomic、`unlink`、`rmdir`、`sigaction` 與 `raise`（皆為 async-signal-safe）。

#[cfg(unix)]
mod imp {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
    use std::sync::{Once, OnceLock};
    use std::time::Duration;

    /// 只增不減的串列；節點不釋放，訊號處理函式才能隨時走訪。後登記的先刪，因此先刪檔案再刪目錄。
    struct Node {
        path: CString,
        next: *mut Node,
    }

    static HEAD: AtomicPtr<Node> = AtomicPtr::new(null_mut());
    const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    static OLD: [OnceLock<libc::sigaction>; 3] = [const { OnceLock::new() }; 3];

    /// 背景行程群組號碼表（0 代表空位），供訊號處理與 atexit 停止所有背景行程。
    const MAX_GROUPS: usize = 128;
    static PIDS: [AtomicU32; MAX_GROUPS] = [const { AtomicU32::new(0) }; MAX_GROUPS];

    fn signal_group(pgid: u32, sig: libc::c_int) -> bool {
        // killpg(1) 等於 kill(-1)：會送給使用者的所有行程；0 是自己的群組。兩者都不送。
        if !crate::tool::bash::proc_group::can_signal_group(pgid) {
            return false;
        }
        // SAFETY: killpg 只送訊號，不涉及記憶體；pgid 來自本程序剛 spawn 的子程序。
        unsafe { libc::killpg(pgid as libc::pid_t, sig) == 0 }
    }

    /// 登記一個行程群組號碼；0 代表空位。重複登記忽略。
    /// 首次登記時以 `Once` 登記 `atexit(stop_all_registered)`，作為離開兜底。
    pub fn register_pgid(pgid: u32) {
        static AT_EXIT: Once = Once::new();
        AT_EXIT.call_once(|| {
            // SAFETY: stop_all_registered 是 extern "C"，沒有參數，也不會 unwind。
            unsafe { libc::atexit(stop_all_registered) };
        });
        if pgid == 0 {
            return;
        }
        for i in 0..MAX_GROUPS {
            let cur = PIDS[i].load(Ordering::Acquire);
            if cur == 0 {
                if PIDS[i]
                    .compare_exchange(0, pgid, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    return;
                }
            } else if cur == pgid {
                return;
            }
        }
    }

    /// 移除一個行程群組號碼（群組清空後呼叫）。
    pub fn unregister_pgid(pgid: u32) {
        if pgid == 0 {
            return;
        }
        for i in 0..MAX_GROUPS {
            if PIDS[i]
                .compare_exchange(pgid, 0, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return;
            }
        }
    }

    /// 對所有已登記群組與它們的子孫送 SIGTERM，最多等 2 秒，還在的送 SIGKILL。
    /// 供 `atexit` 呼叫（可阻塞，runtime 尚未關閉）。
    pub(crate) extern "C" fn stop_all_registered() {
        let mut pids = [0u32; MAX_GROUPS];
        for i in 0..MAX_GROUPS {
            pids[i] = PIDS[i].load(Ordering::Acquire);
        }
        let mut tree = crate::tool::bash::proc_tree::Tree::capture(&pids); // 必須在第一個訊號之前
        for &pid in &pids {
            if pid != 0 {
                let _ = signal_group(pid, libc::SIGTERM);
            }
        }
        tree.signal(libc::SIGTERM);
        let start = std::time::Instant::now();
        loop {
            let all_done = pids.iter().all(|&pid| pid == 0 || !signal_group(pid, 0));
            if all_done && !tree.any_alive() {
                break;
            }
            if start.elapsed() >= Duration::from_secs(2) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
            tree.grow();
        }
        tree.signal(libc::SIGKILL);
        for &pid in &pids {
            if pid != 0 && signal_group(pid, 0) {
                let _ = signal_group(pid, libc::SIGKILL);
            }
        }
    }

    /// 訊號處理函式可呼叫：對每個群組送 SIGTERM，最多 40 次 50 ms nanosleep 等待，
    /// 全部結束就返回；最後對還在的送 SIGKILL。只能用 killpg、nanosleep 與 atomic。
    pub fn signal_stop_all() {
        let mut pids = [0u32; MAX_GROUPS];
        let mut any = false;
        for i in 0..MAX_GROUPS {
            pids[i] = PIDS[i].load(Ordering::Acquire);
            if pids[i] != 0 {
                any = true;
            }
        }
        if !any {
            return;
        }
        for &pid in &pids {
            if pid != 0 {
                let _ = signal_group(pid, libc::SIGTERM);
            }
        }
        let mut remaining = 40;
        while remaining > 0 {
            let all_done = pids.iter().all(|&pid| pid == 0 || !signal_group(pid, 0));
            if all_done {
                return;
            }
            remaining -= 1;
            let req = libc::timespec { tv_sec: 0, tv_nsec: 50_000_000 };
            unsafe {
                libc::nanosleep(&req, null_mut());
            }
        }
        for &pid in &pids {
            if pid != 0 && signal_group(pid, 0) {
                let _ = signal_group(pid, libc::SIGKILL);
            }
        }
    }

    pub fn register(path: &Path) {
        static AT_EXIT: Once = Once::new();
        AT_EXIT.call_once(|| {
            // SAFETY: remove_all 沒有參數，也不會 unwind。
            unsafe { libc::atexit(remove_all) };
        });
        let Ok(path) = CString::new(path.as_os_str().as_bytes()) else { return };
        let node = Box::into_raw(Box::new(Node { path, next: null_mut() }));
        let mut head = HEAD.load(Ordering::Acquire);
        loop {
            // SAFETY: node 尚未發布，只有這裡會寫入。
            unsafe { (*node).next = head };
            match HEAD.compare_exchange_weak(head, node, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return,
                Err(now) => head = now,
            }
        }
    }

    extern "C" fn remove_all() {
        let mut node = HEAD.load(Ordering::Acquire);
        // SAFETY: 已發布的節點不再改變，也不釋放。
        while let Some(n) = unsafe { node.as_ref() } {
            unsafe {
                if libc::unlink(n.path.as_ptr()) != 0 {
                    libc::rmdir(n.path.as_ptr());
                }
            }
            node = n.next;
        }
    }

    /// 刪除後交回原處置，處理函式返回後訊號依原處置送達。
    extern "C" fn on_signal(sig: libc::c_int) {
        // 先停止所有背景行程群組（只能用 killpg、nanosleep 與 atomic）。
        signal_stop_all();
        remove_all();
        let old = SIGNALS.iter().position(|s| *s == sig).and_then(|i| OLD[i].get());
        if let Some(old) = old {
            // SAFETY: old 由 install 時的 sigaction 填入。
            unsafe {
                libc::sigaction(sig, old, null_mut());
                libc::raise(sig);
            }
        }
    }

    pub fn install() {
        static INSTALLED: Once = Once::new();
        INSTALLED.call_once(|| {
            for (sig, slot) in SIGNALS.into_iter().zip(&OLD) {
                // SAFETY: sigaction 以零初始化後填入；先存舊處置再安裝，處理函式一定讀得到。
                unsafe {
                    let mut old: libc::sigaction = std::mem::zeroed();
                    if libc::sigaction(sig, std::ptr::null(), &mut old) != 0 || old.sa_sigaction == libc::SIG_IGN {
                        continue;
                    }
                    let _ = slot.set(old);
                    let mut action: libc::sigaction = std::mem::zeroed();
                    action.sa_sigaction = on_signal as *const () as libc::sighandler_t;
                    libc::sigemptyset(&mut action.sa_mask);
                    libc::sigaction(sig, &action, null_mut());
                }
            }
        });
    }
}

#[cfg(not(unix))]
mod imp {
    pub fn register(_path: &std::path::Path) {}
    pub fn install() {}
    pub fn register_pgid(_pgid: u32) {}
    pub fn unregister_pgid(_pgid: u32) {}
}

/// 登記行程結束時要刪除的檔案或目錄；目錄須比其中的內容先登記。
pub(crate) use imp::register;

/// 登記/移除背景行程群組號碼；供 `bash` 工具 spawn 後填入、群組清空後移除。
pub(crate) use imp::{register_pgid, unregister_pgid};

/// 攔截 SIGINT、SIGTERM、SIGHUP，刪除後照原處置結束。由 CLI 在啟動時、其他訊號處理安裝之前呼叫；
/// turn 期間的中斷處理會暫時取代它並在結束時還原。
pub use imp::install;
