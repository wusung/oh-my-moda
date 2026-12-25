//! ommd 行程登記（D-187）：`<state>/oh-my-moda/active/<pid>` 記錄行程目前的工作目錄與執行檔，供清理腳本判斷目錄是否使用中。
//!
//! 檔案格式（UTF-8，兩行，皆以 `\n` 結尾）：
//! - 第 1 行 `<pid_start>\t<cwd>`：`pid_start` 為 `/proc/self/stat` 第 22 欄（行程啟動時刻），用來辨識 pid 是否被重用。
//! - 第 2 行 `exe\t<exe>`：`/proc/self/exe` 的真實路徑。
//!
//! 啟動時 [`register_startup`] 寫入；`EnterWorktree` 切換目錄時 [`update_cwd`] 改寫第 1 行。
//! 寫入失敗只回傳錯誤，由呼叫端決定如何提示；本模組不中止行程。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 本行程的登記；`None` 表示尚未登記（例如測試或未啟動的情況），此時 [`update_cwd`] 不寫入。
struct Registration {
    file: PathBuf,
    pid_start: String,
    exe: PathBuf,
}

static CURRENT: Mutex<Option<Registration>> = Mutex::new(None);

/// 登記目錄：`<state>/oh-my-moda/active`（`dirs::state_dir()`，即 `$XDG_STATE_HOME` 或 `~/.local/state`）。
pub fn default_dir() -> PathBuf {
    dirs::state_dir().unwrap_or_else(|| PathBuf::from(".local/state")).join("oh-my-moda").join("active")
}

/// 以目前行程與 `cwd` 寫入登記；成功後記住登記位置，之後 [`update_cwd`] 才會改寫。
pub fn register(dir: &Path, cwd: &Path) -> io::Result<()> {
    let pid_start = read_pid_start(&fs::read_to_string("/proc/self/stat")?)?;
    let exe = fs::read_link("/proc/self/exe")?;
    let reg = Registration { file: dir.join(std::process::id().to_string()), pid_start, exe };
    write(&reg, cwd)?;
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(reg);
    Ok(())
}

/// 啟動時登記到 [`default_dir`]，cwd 為行程目前目錄。
pub fn register_startup() -> io::Result<()> {
    register(&default_dir(), &std::env::current_dir()?)
}

/// 把登記的 cwd 改為 `cwd`；尚未登記時不做任何事。
pub fn update_cwd(cwd: &Path) -> io::Result<()> {
    let guard = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    match guard.as_ref() {
        Some(reg) => write(reg, cwd),
        None => Ok(()),
    }
}

/// `/proc/<pid>/stat` 第 22 欄（`starttime`）：第 2 欄（comm）以 `)` 結尾，之後第 3 欄起算。
fn read_pid_start(stat: &str) -> io::Result<String> {
    let rest = stat.rsplit_once(')').map(|(_, rest)| rest).ok_or_else(|| invalid("/proc/self/stat 格式錯誤"))?;
    rest.split_whitespace().nth(19).map(str::to_owned).ok_or_else(|| invalid("/proc/self/stat 缺少 starttime"))
}

fn write(reg: &Registration, cwd: &Path) -> io::Result<()> {
    let cwd = cwd.to_str().filter(|s| !s.contains('\n')).ok_or_else(|| invalid("cwd 不是可登記的路徑"))?;
    let exe = reg.exe.to_str().filter(|s| !s.contains('\n')).ok_or_else(|| invalid("exe 不是可登記的路徑"))?;
    if let Some(parent) = reg.file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&reg.file, format!("{}\t{cwd}\nexe\t{exe}\n", reg.pid_start))
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

#[cfg(test)]
mod tests;
