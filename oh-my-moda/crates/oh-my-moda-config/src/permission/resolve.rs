//! D-134：依檔案系統實際指向解析路徑（權限範圍判斷共用；scope、Bash fs 指令、block 圍欄）。
//!
//! 從根目錄逐一元件處理：遇到符號連結就展開（含目標不存在的懸空連結），`..` 在展開之後
//! 才往上一層，與核心開檔時的走法相同。不存在的元件照字面接上。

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

/// 解析 `path`（相對路徑接在 `cwd` 後）為不含連結與 `..` 的絕對路徑。
/// 連結超過上限（含迴圈）或元件無法讀取時回 `None`；呼叫端必須視為不安全。
pub fn resolve_path(path: &Path, cwd: &Path) -> Option<PathBuf> {
    follow_links(path, cwd).map(|(path, _)| path)
}

/// 同 [`resolve_path`]，另依序回傳途中經過的每個符號連結（連結自身的實際位置）。
pub fn follow_links(path: &Path, cwd: &Path) -> Option<(PathBuf, Vec<PathBuf>)> {
    let mut abs = cwd.join(path);
    if !abs.is_absolute() {
        abs = std::env::current_dir().ok()?.join(abs);
    }
    let mut pending = Vec::new();
    push_steps(&mut pending, &abs);
    let mut out = PathBuf::from("/");
    let mut links = Vec::new();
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
        match std::fs::symlink_metadata(&out) {
            Ok(meta) if meta.file_type().is_symlink() => {
                if links.len() == MAX_LINKS {
                    return None;
                }
                let target = std::fs::read_link(&out).ok()?;
                links.push(out.clone());
                out.pop();
                push_steps(&mut pending, &target);
            }
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) || too_long => {}
            Err(_) => return None,
        }
    }
    Some((out, links))
}

#[cfg(all(test, unix))]
mod tests;
