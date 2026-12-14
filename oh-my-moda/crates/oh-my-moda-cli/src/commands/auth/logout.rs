use crate::*;
use oh_my_moda_agent::auth::AuthManager;
use std::process;

/// `ommd auth logout [--provider <id>]`
///
/// Deletes credential-store credentials. Without `--provider` all credentials
/// are removed (Claude Code "logout" semantics). With `--provider` only that
/// provider's credentials are removed. Environment variables and settings
/// keys are intentionally not touched; `auth status` reports them faithfully
/// afterwards (FR-221-05).
pub(crate) fn run(provider: Option<&str>) {
    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: cannot open credential store: {e}");
            process::exit(1);
        }
    };

    let removed = match provider {
        Some(p) => match mgr.remove_provider(p) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error: failed to log out provider '{p}': {e}");
                process::exit(1);
            }
        },
        None => match mgr.remove_all() {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error: failed to log out: {e}");
                process::exit(1);
            }
        },
    };

    if removed == 0 {
        println!("已是登出狀態");
    } else if let Some(p) = provider {
        println!("已登出提供者 '{p}'");
    } else {
        println!("已登出全部提供者");
    }
}
