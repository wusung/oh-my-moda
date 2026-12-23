//! D-134：依檔案系統實際指向解析路徑（權限範圍判斷共用；scope、Bash fs 指令、block 圍欄）。
//!
//! 從根目錄逐一元件處理：遇到符號連結就展開（含目標不存在的懸空連結），`..` 在展開之後
//! 才往上一層，與核心開檔時的走法相同。不存在的元件照字面接上。

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// 符號連結展開次數上限（同 Linux 核心 MAXSYMLINKS）。
const MAX_LINKS: usize = 40;

/// 單一檔名的長度上限（位元組）；更長的名稱不可能存在。
const NAME_MAX: usize = 255;

/// 待處理的元件；以堆疊倒序存放。
enum Step {
    Root,
    Up,
    Name(OsString),
}

fn push_steps(pending: &mut Vec<Step>, path: &Path) {
    pending.extend(path.components().rev().filter_map(|c| match c {
        Component::RootDir => Some(Step::Root),
        Component::ParentDir => Some(Step::Up),
        Component::Normal(name) => Some(Step::Name(name.to_os_string())),
        Component::CurDir | Component::Prefix(_) => None,
    }));
}

/// [`walk`] 的結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk {
    /// 不含連結與 `..` 的絕對路徑。
    pub path: PathBuf,
    /// 途中依序經過的連結：自身的實際位置與目標（連結的內容）。
    pub links: Vec<(PathBuf, PathBuf)>,
    /// 途中有預期目標已知的位置。
    pub registered: bool,
}

/// 解析 `path`（相對路徑接在 `cwd` 後）為不含連結與 `..` 的絕對路徑。
/// 連結超過上限（含迴圈）或元件無法讀取時回 `None`；呼叫端必須視為不安全。
pub fn resolve_path(path: &Path, cwd: &Path) -> Option<PathBuf> {
    walk(path, cwd, &BTreeMap::new()).map(|walk| walk.path)
}

/// 同 [`resolve_path`]，另回傳途中的連結。位於 `expected` 的連結用其中的目標，不看現在的內容；
/// 目標為 `None` 的位置不得是連結，是的話回 `None`。
pub fn walk(path: &Path, cwd: &Path, expected: &BTreeMap<PathBuf, Option<PathBuf>>) -> Option<Walk> {
    let mut abs = cwd.join(path);
    if !abs.is_absolute() {
        abs = std::env::current_dir().ok()?.join(abs);
    }
    let mut pending = Vec::new();
    push_steps(&mut pending, &abs);
    let mut out = PathBuf::from("/");
    let mut links = Vec::new();
    let mut registered = false;
    while let Some(step) = pending.pop() {
        let name = match step {
            Step::Root => {
                out = PathBuf::from("/");
                continue;
            }
            Step::Up => {
                out.pop();
                continue;
            }
            Step::Name(name) => name,
        };
        let too_long = name.len() > NAME_MAX;
        out.push(name);
        let known = expected.get(&out);
        registered |= known.is_some();
        let target = match (known, std::fs::symlink_metadata(&out)) {
            (Some(Some(target)), _) => target.clone(),
            (Some(None), Ok(meta)) if meta.file_type().is_symlink() => return None,
            (_, Ok(meta)) if meta.file_type().is_symlink() => std::fs::read_link(&out).ok()?,
            (_, Ok(_)) => continue,
            (_, Err(e)) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) || too_long => continue,
            (_, Err(_)) => return None,
        };
        if links.len() == MAX_LINKS {
            return None;
        }
        links.push((out.clone(), target.clone()));
        out.pop();
        push_steps(&mut pending, &target);
    }
    Some(Walk { path: out, links, registered })
}

#[cfg(all(test, unix))]
mod tests;
