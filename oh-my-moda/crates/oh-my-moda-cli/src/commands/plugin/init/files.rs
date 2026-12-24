//! `plugin init` 的檔案：先檢查，兩個檔案都寫成暫存檔後才更名到位，失敗時不改動既有內容。

use oh_my_moda_config::printable::printable;
use std::fs::{self, Metadata};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

const MANIFEST_DIR: &str = ".claude-plugin";
const MANIFEST: &str = ".claude-plugin/plugin.json";
const SKILL: &str = "SKILL.md";

/// 通過檢查的外掛目錄。
pub(super) struct Target {
    pub dir: PathBuf,
    /// 保留使用者既有的 `SKILL.md`。
    pub keeps_skill: bool,
    force: bool,
}

/// 不寫入任何檔案。「存在」一律不跟隨連結，失效的連結也算。
pub(super) fn check(dir: PathBuf, force: bool) -> Result<Target, String> {
    let manifest_dir = dir.join(MANIFEST_DIR);
    if existing(&manifest_dir)?.is_some() {
        if !force {
            return Err(format!("PLG_INIT_EXISTS {} 已存在；要覆寫請加上 --force", shown(&manifest_dir)));
        }
        if !manifest_dir.is_dir() {
            return Err(format!("PLG_INIT_EXISTS {} 不是目錄，無法覆寫", shown(&manifest_dir)));
        }
    }
    let has_skill = existing(&dir.join(SKILL))?.is_some();
    if force {
        for file in [MANIFEST, SKILL].map(|f| dir.join(f)) {
            if existing(&file)?.is_some_and(|m| m.is_dir()) {
                return Err(format!("PLG_INIT_EXISTS {} 是目錄，無法覆寫", shown(&file)));
            }
        }
    }
    Ok(Target { dir, keeps_skill: has_skill && !force, force })
}

fn existing(path: &Path) -> Result<Option<Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(failed(path, &e)),
    }
}

impl Target {
    /// 失敗時移除本次建立的目錄；留下 `.claude-plugin/` 的話，下次就得加 `--force`。
    pub fn write(&self, manifest: &str, skill: &str) -> Result<(), String> {
        let new_dir = !self.dir.exists();
        fs::create_dir_all(&self.dir).map_err(|e| failed(&self.dir, &e))?;
        let result = self.write_manifest_dir(manifest, skill);
        if result.is_err() && new_dir {
            let _ = fs::remove_dir(&self.dir); // 只會移除空目錄
        }
        result
    }

    fn write_manifest_dir(&self, manifest: &str, skill: &str) -> Result<(), String> {
        let path = self.dir.join(MANIFEST_DIR);
        let created = match fs::create_dir(&path) {
            Ok(()) => true,
            Err(e) if e.kind() == ErrorKind::AlreadyExists && self.force => false,
            Err(e) => return Err(failed(&path, &e)),
        };
        let result = self.write_files(manifest, skill);
        if result.is_err() && created {
            let _ = fs::remove_dir_all(&path); // 剛才由本次建立，裡面只有本次的檔案
        }
        result
    }

    fn write_files(&self, manifest: &str, skill: &str) -> Result<(), String> {
        let mut staged = vec![stage(self.dir.join(MANIFEST), manifest)?];
        if !self.keeps_skill {
            staged.push(stage(self.dir.join(SKILL), skill)?);
        }
        for (path, file) in staged {
            // 沒有 `--force` 時，檢查之後才出現的檔案也不覆寫。
            let placed = if self.force { file.persist(&path) } else { file.persist_noclobber(&path) };
            placed.map_err(|e| failed(&path, &e.error))?;
        }
        Ok(())
    }
}

/// 在同一個目錄寫好完整內容的暫存檔；沒有更名就會自動刪除。
fn stage(path: PathBuf, content: &str) -> Result<(PathBuf, NamedTempFile), String> {
    let mut builder = tempfile::Builder::new();
    // 預設是 0600；改用一般檔案的權限（仍受 umask 限制）。
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    let parent = path.parent().unwrap_or(Path::new("."));
    let written = builder.prefix(".ommd-init-").tempfile_in(parent).and_then(|mut file| {
        file.write_all(content.as_bytes())?;
        Ok(file)
    });
    match written {
        Ok(file) => Ok((path, file)),
        Err(e) => Err(failed(&path, &e)),
    }
}

fn failed(path: &Path, e: &std::io::Error) -> String {
    format!("PLG_INIT_WRITE 無法建立 {}：{e}", shown(path))
}

fn shown(path: &Path) -> String {
    printable(&path.display().to_string())
}
