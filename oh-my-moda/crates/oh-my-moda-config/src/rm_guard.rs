//! 執行 `rm` 時攔截家目錄與系統目錄（D-256，REQ-328）。
//!
//! 執行前的判定只看命令文字；這裡在 `rm` 執行的當下檢查實際的路徑。`ommd` 把自己的複本放在
//! `~/.ommd/rm-guard/<id>/rm`，並把該目錄放在命令的 `PATH` 最前面。複本以 `rm` 的名稱執行時只做
//! 檢查，沒有命中就換成真正的 `rm`。這是避免誤刪的保護，不是安全邊界。
//!
//! - `judge`：引數是否命中；`intercept`：以 `rm` 執行時的主程式。
//! - `location`：檔案位置；`install`、`image`：建立與核對。
//!
//! 只有呼叫過 [`enter`] 的行程才會啟用：測試執行檔不是 `ommd`，複本不能當成 `rm`。

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::permission::protected::names;
use crate::permission::resolve::resolve_path;

#[cfg(unix)]
mod image;
#[cfg(unix)]
mod install;
#[cfg(unix)]
mod intercept;
#[cfg(unix)]
pub mod judge;
#[cfg(unix)]
mod location;

#[cfg(unix)]
mod active {
    use super::install::{self, Install};
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;

    static INSTALL: OnceLock<Result<Install, String>> = OnceLock::new();
    static WARNED: AtomicBool = AtomicBool::new(false);

    pub fn enter(version: &str) {
        if location::is_guard() {
            intercept::run();
        }
        let _ = INSTALL.set(open(version));
    }

    fn open(version: &str) -> Result<Install, String> {
        let home = std::env::var_os("HOME").map(PathBuf::from).filter(|home| home.is_absolute());
        let home = home.ok_or("HOME is not set to an absolute path")?;
        // Linux 直接開啟執行中的檔案，即使它剛被更新取代
        let program = if cfg!(target_os = "linux") { Ok(PathBuf::from("/proc/self/exe")) } else { std::env::current_exe() };
        let source = program.and_then(std::fs::File::open).map_err(|e| format!("cannot open the ommd program: {e}"))?;
        Install::new(source, version, &home)
    }

    pub fn status() -> Option<Result<PathBuf, String>> {
        let install = INSTALL.get()?;
        Some(install.as_ref().map_err(String::clone).and_then(|i| i.ensure().map(Path::to_path_buf)))
    }

    pub fn path(base: Option<OsString>) -> Option<OsString> {
        match status()? {
            Ok(dir) => Some(install::prepend(&dir, base.unwrap_or_else(|| DEFAULT_PATH.into()))),
            Err(reason) => {
                if !WARNED.swap(true, Ordering::SeqCst) {
                    let text = "commands run without the check that stops rm from deleting your home directory or a system directory";
                    crate::terminal_output::print(|| eprintln!("ommd: warning: {text}: {reason}"));
                }
                None
            }
        }
    }

    pub fn root() -> Option<&'static Path> {
        INSTALL.get()?.as_ref().ok().map(Install::root)
    }

    pub fn clean_up() {
        if let Some(Ok(install)) = INSTALL.get() {
            install.clean_up();
        }
    }
}

/// 原生 Windows 不在範圍（NFR-328-05）。
#[cfg(not(unix))]
mod active {
    use super::*;

    pub fn enter(_: &str) {}

    pub fn status() -> Option<Result<PathBuf, String>> {
        None
    }

    pub fn path(_: Option<OsString>) -> Option<OsString> {
        None
    }

    pub fn root() -> Option<&'static Path> {
        None
    }

    pub fn clean_up() {}
}

/// 沒有 `PATH` 時 `sh` 使用的預設值（dash）。
#[cfg(unix)]
const DEFAULT_PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// `main` 的第一步。以 `rm` 執行時檢查引數並結束，不會返回；否則記下執行檔與家目錄，之後的命令才會攔截。
pub fn enter(version: &str) {
    active::enter(version);
}

/// 命令使用的 `PATH`：攔截程式的目錄加上 `base`。沒有啟用或無法使用時回 `None`，命令照常執行；
/// 無法使用時每個會話警告一次（FR-328-15）。
pub fn path(base: Option<OsString>) -> Option<OsString> {
    active::path(base)
}

/// 攔截程式的目錄，或無法使用的原因；這個行程或平台沒有這項功能時回 `None`。
pub fn status() -> Option<Result<PathBuf, String>> {
    active::status()
}

/// 放各版本攔截程式的目錄，已解析連結。檔案工具與沙箱命令都不得寫入（FR-328-14）。
pub fn root() -> Option<&'static Path> {
    active::root()
}

/// 檔案工具要寫入 `path`（絕對路徑），而它在攔截程式的目錄內時，回傳拒絕訊息；經過連結也算。
pub fn write_denial(path: &Path) -> Option<String> {
    let root = root()?;
    let real = resolve_path(path, Path::new("/"));
    let inside = |path: &Path| names::within(path, root);
    (inside(path) || real.as_deref().is_some_and(inside)).then(|| {
        format!("permission denied: {} is inside {}, which holds ommd's rm check and cannot be modified", path.display(), root.display())
    })
}

/// 刪除很久沒有使用的舊版本。
pub fn clean_up() {
    active::clean_up();
}
