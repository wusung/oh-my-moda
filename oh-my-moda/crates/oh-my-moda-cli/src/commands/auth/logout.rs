use crate::*;
use oh_my_moda_agent::auth::AuthManager;
use std::process;

/// `ommd auth logout`
///
/// 清除所有已儲存的憑證。重複執行為冪等：已登出時回報「已是登出狀態」，
/// 不報錯且退出碼 0（FR-064-04，AC-064-03）。
pub(crate) fn run() {
    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: cannot open credential store: {e}");
            process::exit(1);
        }
    };

    let removed = match mgr.remove_all() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("Error: failed to log out: {e}");
            process::exit(1);
        }
    };

    if removed == 0 {
        println!("已是登出狀態");
    } else {
        println!("已登出全部提供者");
    }
}
