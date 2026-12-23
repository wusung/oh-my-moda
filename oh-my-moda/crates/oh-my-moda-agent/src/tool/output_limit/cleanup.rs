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
    use std::sync::atomic::{AtomicPtr, Ordering};
    use std::sync::{Once, OnceLock};

    /// 只增不減的串列；節點不釋放，訊號處理函式才能隨時走訪。後登記的先刪，因此先刪檔案再刪目錄。
    struct Node {
        path: CString,
        next: *mut Node,
    }

    static HEAD: AtomicPtr<Node> = AtomicPtr::new(null_mut());
    const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    static OLD: [OnceLock<libc::sigaction>; 3] = [const { OnceLock::new() }; 3];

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
}

/// 登記行程結束時要刪除的檔案或目錄；目錄須比其中的內容先登記。
pub(super) use imp::register;

/// 攔截 SIGINT、SIGTERM、SIGHUP，刪除後照原處置結束。由 CLI 在啟動時、其他訊號處理安裝之前呼叫；
/// turn 期間的中斷處理會暫時取代它並在結束時還原。
pub use imp::install;
