//! 計畫檔目錄與可寫條件（SA-203，REQ-203 FR-203-06）。閘門與 `ExitPlanMode` 共用。

use oh_my_moda_config::permission::protected::is_protected_path;
use oh_my_moda_config::permission::resolve::resolve_path;
use oh_my_moda_config::plans_dir::is_new_or_sole_file;
use std::path::{Component, Path, PathBuf};

/// `plansDirectory` 的絕對路徑（字面整理過，不解析符號連結）；相對路徑以工具的工作目錄為準。
pub(crate) fn plans_dir(setting: &str) -> anyhow::Result<PathBuf> {
    let dir = oh_my_moda_config::plans_dir::resolve_plans_dir(setting)?;
    Ok(normalize(&crate::exec_cwd::current()?.join(dir)))
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// 字面在工作目錄內的計畫目錄，解析符號連結後也必須在內。目錄還不存在時看最近一層存在的上層。
pub(crate) fn check_contained(dir: &Path) -> anyhow::Result<()> {
    let cwd = crate::exec_cwd::current()?;
    let real_cwd = cwd.canonicalize()?;
    if !dir.starts_with(&cwd) && !dir.starts_with(&real_cwd) {
        return Ok(());
    }
    let real = dir.ancestors().find_map(|a| a.canonicalize().ok());
    anyhow::ensure!(
        real.is_some_and(|r| r.starts_with(&real_cwd)),
        "plansDirectory {} resolves outside the working directory",
        dir.display()
    );
    Ok(())
}

/// 這個計畫目錄裡的計畫檔可否豁免（D-379）：字面在工作目錄內的不得解析到外面；
/// 預設目錄以外的不得在受保護路徑內。閘門與受保護路徑的例外（D-135）共用。
pub(crate) fn dir_allowed(dir: &Path) -> bool {
    let (Ok(cwd), Ok(default)) = (crate::exec_cwd::current(), plans_dir("")) else { return false };
    let Some(real) = resolve_path(dir, &cwd) else { return false };
    let protected = || [dir, real.as_path()].iter().any(|d| is_protected_path(d, &cwd));
    check_contained(dir).is_ok() && (resolve_path(&default, &cwd).as_ref() == Some(&real) || !protected())
}

/// `path` 是計畫目錄裡可以寫的檔案：目標不存在，或是只有一個名稱的一般檔；上層解析後就是計畫目錄。
/// 檔名由呼叫端檢查。
pub(crate) fn writable_in(setting: &str, path: &Path) -> bool {
    let Ok(dir) = plans_dir(setting) else { return false };
    let real_dir = dir.canonicalize().ok();
    let parent = path.parent().and_then(|p| p.canonicalize().ok());
    is_new_or_sole_file(path) && dir_allowed(&dir) && real_dir.is_some() && parent == real_dir
}
