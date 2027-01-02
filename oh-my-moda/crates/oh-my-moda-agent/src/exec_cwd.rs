//! 執行單元的工作目錄（REQ-189 FR-189-03、D-284）。
//!
//! 行程只有一個工作目錄；若子代理內的 `EnterWorktree` 呼叫 `set_current_dir`，主 session 的 Bash、
//! 相對路徑與寫入範圍判定都會跟著改變（SA-213 重驗的 `-p` 探針）。因此目錄依執行單元分開保存：
//!
//! - 主 session 沒有單元，目錄存在 [`MAIN`]；未切換時沿用行程目錄，不呼叫 `set_current_dir`。
//! - 子代理在 [`scope`] 內執行，持有自己的目錄；只改寫自己的目錄，不影響主 session。

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

tokio::task_local! {
    /// 目前子代理的工作目錄；只有在 [`scope`] 之內才有值。
    static UNIT: Mutex<PathBuf>;
}

/// 主 session 的工作目錄；`None` 表示未切換，沿用行程目錄。
static MAIN: RwLock<Option<PathBuf>> = RwLock::new(None);

/// 目前執行單元的工作目錄。
pub fn current() -> io::Result<PathBuf> {
    if let Ok(dir) = UNIT.try_with(|dir| lock(dir).clone()) {
        return Ok(dir);
    }
    match MAIN.read().unwrap_or_else(|e| e.into_inner()).clone() {
        Some(dir) => Ok(dir),
        None => std::env::current_dir(),
    }
}

/// 只把目前執行單元的工作目錄改為 `dir`；主 session 的目錄只由主 session 的切換改變。
pub fn set(dir: &Path) {
    crate::cwd_observer::entered(dir); // 登記為使用中（D-187）
    let dir = dir.to_path_buf();
    if UNIT.try_with(|unit| *lock(unit) = dir.clone()).is_ok() {
        return;
    }
    // 回到行程目錄時不留覆寫，之後的讀取與一般行程目錄一致。
    let process = std::env::current_dir().ok();
    *MAIN.write().unwrap_or_else(|e| e.into_inner()) = (process.as_deref() != Some(dir.as_path())).then_some(dir);
}

/// 在新的子代理單元內執行 `fut`，初始目錄為呼叫當時的目錄。
pub async fn scope<F: Future>(fut: F) -> F::Output {
    let dir = current().unwrap_or_else(|_| PathBuf::from("."));
    UNIT.scope(Mutex::new(dir), fut).await
}

/// 在指定目錄的單元內執行 `fut`（供背景工作在 spawn 前擷取並還原執行範圍）。
/// 不會改變行程目前目錄或主 session 的 `MAIN`，只設定 task-local `UNIT`。
pub async fn scope_in<F: Future>(dir: &Path, fut: F) -> F::Output {
    let dir = dir.to_path_buf();
    UNIT.scope(Mutex::new(dir), fut).await
}

fn lock(dir: &Mutex<PathBuf>) -> std::sync::MutexGuard<'_, PathBuf> {
    dir.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
