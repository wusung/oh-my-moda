//! 選用順序（FR-320-01～03）。

use super::{probe, project_env, Shell, NOT_FOUND};
use crate::command_path::is_executable;
use crate::permission::path_within;
use crate::permission::resolve::resolve_path;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// 指定 shell 的變數；同一處都有設定時以前者為準。
pub(super) const NAMES: [&str; 2] = ["OMMD_SHELL", "CLAUDE_CODE_SHELL"];

const KNOWN: [&str; 4] = ["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash", "/opt/homebrew/bin/bash"];

/// 尋找 bash 的位置，依序為欄位的順序。
#[derive(Debug, Clone, Default)]
pub struct Search {
    /// 使用者指定的變數名稱與路徑。
    pub configured: Option<(&'static str, PathBuf)>,
    /// `SHELL` 的值。
    pub login: Option<PathBuf>,
    pub known: Vec<PathBuf>,
    /// `PATH` 的值。
    pub path: OsString,
    /// 工作目錄與附加目錄；`PATH` 中位於其內的程式不採用。
    pub working_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub shell: Shell,
    /// 要在 stderr 印出的警告；不含變數的值（NFR-320-03）。
    pub warnings: Vec<String>,
}

impl Search {
    pub fn from_environment() -> Self {
        let from_env = || NAMES.into_iter().find_map(|name| Some((name, std::env::var_os(name).filter(|v| !v.is_empty())?.into())));
        let cwd = std::env::current_dir().unwrap_or_default();
        Self {
            configured: project_env::trusted_shell().or_else(from_env),
            login: std::env::var_os("SHELL").map(PathBuf::from),
            known: KNOWN.map(PathBuf::from).to_vec(),
            path: std::env::var_os("PATH").unwrap_or_default(),
            working_dirs: crate::block::unresolved_working_directories(&cwd),
        }
    }

    pub fn choose(&self) -> Choice {
        let problem = match &self.configured {
            Some((name, path)) => match check(path) {
                Ok(shell) => return Choice { shell, warnings: Vec::new() },
                Err(reason) => Some((name, reason)),
            },
            None => None,
        };
        let found = self.automatic();
        let shell = found.clone().unwrap_or_else(Shell::sh);
        let mut warnings = Vec::new();
        if let Some((name, reason)) = problem {
            warnings.push(format!("ignoring {name}: {reason}; the Bash tool is using {}", shell.path().display()));
        }
        if found.is_none() {
            warnings.push(NOT_FOUND.to_string());
        }
        Choice { shell, warnings }
    }

    fn automatic(&self) -> Option<Shell> {
        let login = self.login.iter().filter(|p| p.file_name().is_some_and(|n| n == "bash")).cloned();
        let on_path = std::env::split_paths(&self.path).filter(|d| d.is_absolute()).map(|d| d.join("bash")).filter(|p| self.is_outside(p));
        let mut tried = Vec::new();
        for path in login.chain(self.known.iter().cloned()).chain(on_path) {
            // `/bin/bash` 與 `/usr/bin/bash` 常是同一個檔案，不重複檢查
            let Ok(file) = path.canonicalize() else { continue };
            if tried.contains(&file) {
                continue;
            }
            tried.push(file);
            if let Ok(shell) = check(&path) {
                return Some(shell);
            }
        }
        None
    }

    /// 所在目錄與實際的檔案是否都不在工作目錄內。
    fn is_outside(&self, program: &Path) -> bool {
        let root = Path::new("/");
        let dirs: Vec<PathBuf> = self.working_dirs.iter().map(|d| d.canonicalize().unwrap_or_else(|_| d.clone())).collect();
        let outside = |p: &Path| resolve_path(p, root).is_some_and(|real| !dirs.iter().any(|d| path_within(&real, d)));
        program.parent().is_some_and(outside) && outside(program)
    }
}

/// `path` 是可用的 bash 時回傳它；否則回傳原因。
fn check(path: &Path) -> Result<Shell, &'static str> {
    if !path.is_absolute() {
        return Err("not an absolute path");
    }
    if !path.is_file() {
        return Err("no such file");
    }
    if !is_executable(path) {
        return Err("not executable");
    }
    probe::version(path).map(|version| Shell::bash(path.to_path_buf(), version))
}
