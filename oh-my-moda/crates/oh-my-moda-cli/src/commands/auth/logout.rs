use crate::*;
use crate::commands::setup_token;
use oh_my_moda_agent::auth::AuthManager;
use oh_my_moda_agent::auth::chatgpt;
use std::process;

/// `ommd auth logout [--provider <id>]`
///
/// 未給 `--provider`：刪除憑證庫中全部憑證（並併同移除長效 setup-token），再登出全部
/// ChatGPT 帳號；給了 `--provider chatgpt` 只登出 ChatGPT；給了其他 provider 只刪該
/// provider。冪等：沒有憑證時印「已是登出狀態」，退出碼 0（FR-221-05）。
/// 有任何 ChatGPT 撤銷未確認時在 stderr 印提示，結束碼仍是 0。
/// 帳號檔壞掉時印錯誤、結束碼 1，但原本的憑證照樣清除。
pub(crate) async fn run(provider: Option<&str>) {
    match provider {
        Some("chatgpt") => {
            if let Err(e) = chatgpt::logout_all().await {
                eprintln!("Error: {e}");
                process::exit(1);
            }
            return;
        }
        Some(p) => {
            let removed = logout_provider(p);
            if removed == 0 {
                println!("已是登出狀態");
            } else {
                println!("已登出提供者 '{p}'");
            }
            return;
        }
        None => {
            let removed = logout_all_credentials();
            let chatgpt = chatgpt::logout_all().await.unwrap_or_default();
            let total = removed + chatgpt.total;
            if total == 0 {
                println!("已是登出狀態");
            } else {
                println!("已登出全部提供者");
            }
        }
    }
}

/// 刪除憑證庫中單一 provider 的憑證，回傳刪除數。
fn logout_provider(provider: &str) -> usize {
    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: 無法開啟憑證庫：{e}");
            process::exit(1);
        }
    };
    match mgr.remove_provider(provider) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("Error: 登出失敗：{e}");
            process::exit(1);
        }
    }
}

/// 刪除憑證庫全部憑證（並移除 setup-token），回傳刪除數。
fn logout_all_credentials() -> usize {
    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: 無法開啟憑證庫：{e}");
            process::exit(1);
        }
    };
    let removed = match mgr.remove_all() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("Error: 登出失敗：{e}");
            process::exit(1);
        }
    };
    let setup_token_removed = setup_token::remove_setup_token_file();
    removed + setup_token_removed
}
