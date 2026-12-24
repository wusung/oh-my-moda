//! 行程目前工作目錄改變時通知外層（D-187）。
//!
//! 清理腳本靠 ommd 登記的 cwd 判斷目錄使用中（`crates/oh-my-moda-cli/src/active_registry.rs`），
//! 而 `/proc/<pid>/cwd` 對同使用者也不可讀。EnterWorktree／ExitWorktree 改變目錄後，登記必須跟著更新，
//! 否則登記仍指向舊目錄，新目錄會被判為未使用。登記由 CLI 在啟動時安裝觀察者；本 crate 不依賴 CLI。

use std::io;
use std::path::Path;
use std::sync::OnceLock;

static OBSERVER: OnceLock<fn(&Path)> = OnceLock::new();

/// 安裝觀察者；只生效一次（之後的呼叫忽略）。測試或沒有登記的情境不安裝，通知即為空操作。
pub fn install(observer: fn(&Path)) {
    let _ = OBSERVER.set(observer);
}

/// 切換行程的目前目錄，成功後通知觀察者（傳入切換後的絕對路徑）。
pub fn set_current_dir(path: &Path) -> io::Result<()> {
    std::env::set_current_dir(path)?;
    if let Some(observer) = OBSERVER.get() {
        observer(&std::env::current_dir().unwrap_or_else(|_| path.to_path_buf()));
    }
    Ok(())
}
