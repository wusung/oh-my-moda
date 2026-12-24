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

/// [`walk`] 無法得出實際路徑的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unresolved {
    /// 連結超過上限（含迴圈）。
    TooManyLinks,
    /// 這個位置讀不到，不知道是不是連結。
    Unreadable(PathBuf, ErrorKind),
    /// 這個位置登記為不得是連結，現在卻是。
    Forbidden(PathBuf),
}

impl std::fmt::Display for Unresolved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooManyLinks => write!(f, "符號連結迴圈，或連結層數過多"),
            Self::Unreadable(path, kind) => write!(f, "無法讀取 {}：{kind}", path.display()),
            Self::Forbidden(path) => write!(f, "{} 是沙箱命令換上的符號連結，該命令仍在執行或連結尚未還原", path.display()),
        }
    }
}

/// `error` 代表該位置確定沒有東西；其他錯誤（例如沒有權限）不能當成不存在。
pub fn is_absent(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// 解析 `path`（相對路徑接在 `cwd` 後）為不含連結與 `..` 的絕對路徑。
/// 連結超過上限（含迴圈）或元件無法讀取時回 `None`；呼叫端必須視為不安全。
pub fn resolve_path(path: &Path, cwd: &Path) -> Option<PathBuf> {
    walk(path, cwd, &BTreeMap::new()).ok().map(|walk| walk.path)
}

/// 同 [`resolve_path`]，另回傳途中的連結。位於 `expected` 的連結用其中的目標，不看現在的內容；
/// 目標為 `None` 的位置不得是連結，是的話回 [`Unresolved::Forbidden`]。
pub fn walk(path: &Path, cwd: &Path, expected: &BTreeMap<PathBuf, Option<PathBuf>>) -> Result<Walk, Unresolved> {
    let mut abs = cwd.join(path);
    if !abs.is_absolute() {
        abs = std::env::current_dir().map_err(|e| Unresolved::Unreadable(PathBuf::from("."), e.kind()))?.join(abs);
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
        let unreadable = |e: std::io::Error| Unresolved::Unreadable(out.clone(), e.kind());
        let target = match (known, std::fs::symlink_metadata(&out)) {
            (Some(Some(target)), _) => target.clone(),
            (Some(None), Ok(meta)) if meta.file_type().is_symlink() => return Err(Unresolved::Forbidden(out)),
            (_, Ok(meta)) if meta.file_type().is_symlink() => std::fs::read_link(&out).map_err(unreadable)?,
            (_, Ok(_)) => continue,
            (_, Err(e)) if is_absent(&e) || too_long => continue,
            (_, Err(e)) => return Err(unreadable(e)),
        };
        if links.len() == MAX_LINKS {
            return Err(Unresolved::TooManyLinks);
        }
        links.push((out.clone(), target.clone()));
        out.pop();
        push_steps(&mut pending, &target);
    }
    Ok(Walk { path: out, links, registered })
}

#[cfg(all(test, unix))]
mod tests;
