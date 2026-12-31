//! 沒有目錄 fd 的系統：寫入前以路徑重新檢查。

use super::{Outcome, Skip};
use std::fs;
use std::io;
use std::path::Path;

pub(super) fn apply(path: &Path, parent: &Path, content: Option<(&[u8], u32)>, checked: &mut dyn FnMut(&Path)) -> Outcome {
    let Some(name) = path.file_name() else { return Outcome::Failed("invalid path".into()) };
    if parent.ancestors().any(|dir| fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink())) {
        return Outcome::Skip(Skip::Symlink);
    }
    let target = parent.join(name);
    match fs::symlink_metadata(&target) {
        Ok(meta) if !meta.is_file() => return Outcome::Skip(Skip::Symlink),
        Ok(meta) if meta.permissions().readonly() => return Outcome::Failed("read-only".into()),
        _ => {}
    }
    checked(path);
    let run = || -> io::Result<()> {
        match content {
            Some((bytes, _)) => {
                fs::create_dir_all(parent)?;
                fs::write(&target, bytes)
            }
            None if target.exists() => fs::remove_file(&target),
            None => Ok(()),
        }
    };
    run().map_or_else(|e| Outcome::Failed(e.to_string()), |()| Outcome::Done)
}
