//! 登記檔的寫入端（FR-073-23）：命令執行前登記連結的預期目標，結束後還原並移除登記。
//!
//! 讀取端與格式在 `oh_my_moda_config::link_registry`。登記檔只在持有 `lock` 時改寫；
//! 整個目錄在沙箱內被遮住，命令不能改寫登記，也不能佔住鎖。

use super::owner;
use super::restore::{restore, Restored};
use oh_my_moda_config::env::ensure_dir_700;
use oh_my_moda_config::link_registry::{self, Expected, Link, Record};
use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 等鎖的上限；持有者只做少量檔案操作。
const LOCK_WAIT: Duration = Duration::from_secs(5);
/// 啟動時等已失去 ommd 的沙箱行程結束的上限；它們已收到 SIGKILL。
const EXIT_GRACE: Duration = Duration::from_millis(1_000);
const POLL: Duration = Duration::from_millis(5);

/// 持有鎖的登記檔。
pub(super) struct Registry {
    dir: PathBuf,
    record: Record,
    _lock: File,
}

impl Registry {
    pub fn open(dir: &Path) -> io::Result<Self> {
        ensure_dir_700(dir)?;
        let lock = lock(&dir.join("lock"))?;
        Ok(Self { dir: dir.to_path_buf(), record: link_registry::load(dir)?, _lock: lock })
    }

    pub fn expected(&self) -> Expected {
        Expected::new(&self.record)
    }

    /// 登記命令 `id` 使用的連結。已有登記的連結保留最早的目標。
    pub fn register(&mut self, id: &str, links: &[(PathBuf, Option<PathBuf>)]) -> io::Result<()> {
        let owner = owner::this_process().ok_or_else(|| io::Error::other("無法取得行程的啟動時間"))?;
        self.record.runs.insert(id.to_string(), owner);
        for (path, target) in links {
            let new = || Link { target: target.clone(), runs: Default::default() };
            self.record.links.entry(path.clone()).or_insert_with(new).runs.insert(id.to_string());
        }
        self.save()
    }

    /// 命令 `id` 已結束：還原它的連結，確認後移除登記。無法還原的保留，由之後的 ommd 再試。
    pub fn release(&mut self, id: &str) -> io::Result<Vec<Restored>> {
        let mut done = Vec::new();
        let mut failed = false;
        // 依路徑排序，上層先於下層。
        for (path, link) in self.record.links.iter_mut().filter(|(_, link)| link.runs.contains(id)) {
            match restore(path, link.target.as_deref(), &self.dir.join("replaced")) {
                Ok(restored) => {
                    done.extend(restored);
                    link.runs.remove(id);
                }
                Err(e) => {
                    failed = true;
                    warn(&format!("sandbox：無法還原符號連結 {}：{e}", path.display()));
                }
            }
        }
        self.record.links.retain(|_, link| !link.runs.is_empty());
        if failed {
            self.disown(id);
        } else {
            self.record.runs.remove(id);
        }
        self.save()?;
        Ok(done)
    }

    /// 命令 `id` 的行程還沒結束，但不再等待：登記保留到它們結束。
    pub fn abandon(&mut self, id: &str) -> io::Result<()> {
        self.disown(id);
        self.save()
    }

    /// 僅移除 `id` 的行程記錄，不還原任何連結。適用於啟動時登記的靜態設定檔連結：
    //  行程結束時連結本身已正確，只需要把登記清乾淨。
    pub fn forget_run(&mut self, id: &str) -> io::Result<()> {
        self.record.runs.remove(id);
        for link in self.record.links.values_mut() {
            link.runs.remove(id);
        }
        self.record.links.retain(|_, link| !link.runs.is_empty());
        self.save()
    }

    fn disown(&mut self, id: &str) {
        if let Some(run) = self.record.runs.get_mut(id) {
            run.pid = 0;
        }
    }

    /// 處理擁有者已不在的登記；沙箱內的行程最多等 `grace`，仍未結束的保留。
    pub fn recover(&mut self, grace: Duration) -> io::Result<Vec<Restored>> {
        let mut done = Vec::new();
        let deadline = Instant::now() + grace;
        for id in orphans(&self.record) {
            while owner::has_sandbox(&id) && Instant::now() < deadline {
                std::thread::sleep(POLL);
            }
            if !owner::has_sandbox(&id) {
                done.extend(self.release(&id)?);
            }
        }
        Ok(done)
    }

    /// 以改名取代，讀取端不會看到寫到一半的內容；沒有登記時刪除檔案。
    fn save(&self) -> io::Result<()> {
        let path = self.dir.join(link_registry::FILE_NAME);
        if self.record.runs.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        // `tempfile` 建立的檔案權限為 0600。
        let mut temp = tempfile::NamedTempFile::new_in(&self.dir)?;
        temp.write_all(self.record.to_json().as_bytes())?;
        temp.persist(&path).map_err(|e| e.error)?;
        Ok(())
    }
}

fn orphans(record: &Record) -> Vec<String> {
    record.runs.iter().filter(|(_, run)| !owner::is_running(run)).map(|(id, _)| id.clone()).collect()
}

fn lock(path: &Path) -> io::Result<File> {
    let file = File::options().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)?;
    let deadline = Instant::now() + LOCK_WAIT;
    // SAFETY: fd 在 `file` 存活期間有效。
    while unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let e = io::Error::last_os_error();
        match e.kind() {
            ErrorKind::WouldBlock if Instant::now() < deadline => std::thread::sleep(POLL),
            ErrorKind::Interrupted => {}
            ErrorKind::WouldBlock => return Err(io::Error::new(ErrorKind::TimedOut, format!("等不到 {} 的鎖", path.display()))),
            _ => return Err(e),
        }
    }
    Ok(file)
}

pub(super) fn warn(text: &str) {
    eprintln!("ommd: warning: {text}");
    oh_my_moda_config::terminal_output::note();
}

/// 在 stderr 說明移走的內容在哪裡。
pub(super) fn report(restored: &[Restored]) {
    for item in restored {
        if let Some(moved) = &item.moved {
            warn(&format!("sandbox：已還原符號連結 {}，命令換上的內容移到 {}", item.link.display(), moved.display()));
        }
    }
}

/// 本使用者的登記目錄。
pub(super) fn dir() -> io::Result<PathBuf> {
    let home = link_registry::registry_home().ok_or_else(|| io::Error::other("找不到家目錄"))?;
    link_registry::make_reachable(&home);
    Ok(link_registry::dir(&home))
}

/// ommd 啟動、載入設定之前呼叫：處理先前異常結束的 ommd 留下的登記。
pub(super) fn recover_at_startup() {
    let Ok(dir) = dir() else { return };
    // 損毀的登記由載入設定與執行命令時回報。
    if !link_registry::load(&dir).is_ok_and(|record| !orphans(&record).is_empty()) {
        return;
    }
    match Registry::open(&dir).and_then(|mut registry| registry.recover(EXIT_GRACE)) {
        Ok(restored) => report(&restored),
        // 例如在別的沙箱內執行：登記仍在，載入設定時照樣採用。
        Err(e) if matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => {}
        Err(e) => warn(&format!("sandbox：無法處理符號連結登記 {}：{e}", dir.display())),
    }
}

#[cfg(test)]
mod tests;
