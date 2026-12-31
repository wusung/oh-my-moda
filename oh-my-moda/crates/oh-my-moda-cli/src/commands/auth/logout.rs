use super::chatgpt;
use crate::*;
use crate::commands::setup_token;
use oh_my_moda_agent::auth::AuthManager;
use std::process;

/// `ommd auth logout [--provider <id>]`
///
/// 未給 `--provider`：刪除憑證庫中全部憑證（並併同移除長效 setup-token）；
/// 給了只刪該 provider。ChatGPT 帳號（`--provider chatgpt`，SA-366）另外保存，登出時會向伺服器撤銷 token。
/// 冪等：沒有憑證時印「已是登出狀態」，退出碼 0（FR-221-05）。
/// 不改動環境變數與設定檔中的金鑰；之後 `auth status` 會如實顯示仍生效的來源。
/// 其他 provider 不撤銷 token。
pub(crate) async fn run(provider: Option<&str>) {
    if provider == Some("chatgpt") {
        let removed = chatgpt::logout_all().await.unwrap_or_else(|e| failed(&e));
        return report(removed, provider);
    }
    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: 無法開啟憑證庫：{e}");
            process::exit(1);
        }
    };

    let removed = match provider {
        Some(p) => match mgr.remove_provider(p) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error: 登出失敗：{e}");
                process::exit(1);
            }
        },
        None => match mgr.remove_all() {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error: 登出失敗：{e}");
                process::exit(1);
            }
        },
    };

    // FR-079-05：登出全部時併同移除長效認證 token 僅存檔；單一 provider 不動 setup-token。
    let setup_token_removed = if provider.is_none() {
        setup_token::remove_setup_token_file()
    } else {
        0
    };
    let total = removed + setup_token_removed;
    if provider.is_some() {
        return report(total, provider);
    }
    match chatgpt::logout_all().await {
        Ok(accounts) => report(total + accounts, provider),
        Err(e) => {
            // 其他憑證已經清除，照實說明後以錯誤結束。
            report(total, provider);
            failed(&e)
        }
    }
}

fn failed(e: &anyhow::Error) -> ! {
    eprintln!("Error: ChatGPT 登出失敗：{e}");
    process::exit(1);
}

fn report(total: usize, provider: Option<&str>) {
    if total == 0 {
        println!("已是登出狀態");
    } else if let Some(p) = provider {
        println!("已登出提供者 '{p}'");
    } else {
        println!("已登出全部提供者");
    }
}
