//! ommd 開始使用一個目錄時通知外層（D-187）。
//!
//! 清理腳本靠 ommd 登記的目錄判斷使用中（`crates/oh-my-moda-cli/src/active_registry.rs`），因為 `/proc/<pid>/cwd` 已不可讀。
//! 主 session 與子代理的切換都經過 [`crate::exec_cwd::set`]，由它呼叫 [`entered`]；登記由 CLI 在啟動時安裝，本 crate 不依賴 CLI。

use std::path::Path;
use std::sync::OnceLock;

static OBSERVER: OnceLock<fn(&Path)> = OnceLock::new();

/// 安裝觀察者；只生效一次。沒有安裝時（測試、沒有登記）[`entered`] 不做任何事。
pub fn install(observer: fn(&Path)) {
    let _ = OBSERVER.set(observer);
}

/// 通知 `dir` 開始使用。
pub fn entered(dir: &Path) {
    if let Some(observer) = OBSERVER.get() {
        observer(dir);
    }
}
