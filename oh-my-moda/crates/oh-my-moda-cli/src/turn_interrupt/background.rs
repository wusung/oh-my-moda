//! 在背景執行 `Interrupt` hook（D-188；FR-109-13）。
//!
//! 不持有 [`super::signals::SignalTrap`]：它依序還原處置，跨回合持有會弄亂順序。改裝一次、
//! 不拆除的處理函式：終止執行中的 hook，還原原處置後重送。安裝前的處置（固定底部區還原終端、
//! MCP 清理）照常執行；之後各回合的 `SignalTrap` 存下並還原的就是它。

use oh_my_moda_hooks::{kill_live_trees, Hooks, InterruptSource};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Once, OnceLock};

const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
static OLD: [OnceLock<libc::sigaction>; 3] = [const { OnceLock::new() }; 3];
static ENTERED: [AtomicBool; 3] = [const { AtomicBool::new(false) }; 3];

extern "C" fn on_signal(sig: libc::c_int) {
    kill_live_trees();
    let Some(i) = SIGNALS.iter().position(|s| *s == sig) else { return };
    // 第二次進入表示原處置又交回本函式：改用預設處置，避免互相重送沒有結束。
    let old = if ENTERED[i].swap(true, Ordering::SeqCst) { None } else { OLD[i].get() };
    // SAFETY: sigaction、signal、raise 皆為 async-signal-safe；`old` 是安裝時取得的處置。
    unsafe {
        match old {
            Some(old) => {
                libc::sigaction(sig, old, std::ptr::null_mut());
            }
            None => {
                libc::signal(sig, libc::SIG_DFL);
            }
        }
        libc::raise(sig);
    }
}

extern "C" fn on_exit() {
    kill_live_trees();
}

/// 忽略中的訊號不接管（`nohup`）。SIGINT 只在預設處置（會結束行程）時接管：
/// 其他處理函式可能讓 ommd 繼續執行，此時不該終止 hook。
fn install() {
    for (i, sig) in SIGNALS.into_iter().enumerate() {
        // SAFETY: sigaction 以零初始化後填入；舊處置在可能收到訊號前存入 `OLD`。
        unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut old) != 0
                || old.sa_sigaction == libc::SIG_IGN
                || (sig == libc::SIGINT && old.sa_sigaction != libc::SIG_DFL)
            {
                continue;
            }
            let _ = OLD[i].set(old);
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_signal as *const () as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            libc::sigaction(sig, &action, std::ptr::null_mut());
        }
    }
    // SAFETY: 登記無參數的 extern "C" 函式。`std::process::exit` 不執行 Drop。
    unsafe { libc::atexit(on_exit) };
}

/// 以中斷當下的值執行 hook。須在 `SignalTrap` 丟棄後呼叫。
pub(super) fn spawn(hooks: &Hooks, cfg: &super::TurnInterruptConfig, source: &InterruptSource) {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(install);
    let (hooks, cfg, source) = (hooks.clone(), cfg.clone(), source.clone());
    tokio::spawn(async move {
        hooks.run_interrupt(&cfg.session_id, &cfg.cwd, source, cfg.scratchpad_dir.as_deref()).await;
    });
}
