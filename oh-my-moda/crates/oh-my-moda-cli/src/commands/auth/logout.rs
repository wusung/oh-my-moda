use crate::*;
use crate::commands::setup_token;
use oh_my_moda_agent::auth::AuthManager;
use std::process;

/// `ommd auth logout`
///
/// 清除所有已儲存的憑證，並併同移除長效 setup-token（`auth` 與
/// setup-token 使用分離的儲存檔，FR-079-02）。重複執行為冪等：
/// 已登出時回報「已是登出狀態」，不報錯且退出碼 0（FR-064-04，
/// AC-064-03；FR-079-05 撤銷長效 token 的途徑）。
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

    // FR-079-05：撤銷長效認證 token（併同 auth login 憑證一起清除）。
    let setup_token_removed = setup_token::remove_setup_token_file();
    let total = removed + setup_token_removed;

    if total == 0 {
        println!("已是登出狀態");
    } else {
        println!("已登出全部提供者");
    }
}
