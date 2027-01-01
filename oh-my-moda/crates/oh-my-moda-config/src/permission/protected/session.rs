//! 本次 session 的受保護路徑例外，以及啟動旗標指定、需要額外保護的路徑（FR-289-05 c）。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::names;
use crate::bash_script::ShellKind;
use crate::permission::resolve::resolve_path;

/// 由 agent 端提供；[`Default`] 沒有任何例外。例外只適用 Write、Edit。
#[derive(Debug, Clone, Default)]
pub struct Session {
    /// 計畫檔目錄與 session ID；計畫檔為 `<目錄>/<ID>-<序號>.md`。
    pub plan: Option<(PathBuf, String)>,
    pub scratchpad: Option<PathBuf>,
    /// 記憶目錄；只有其中的 Markdown 檔是例外。
    pub memory: Option<PathBuf>,
    /// 執行 Bash 命令的 shell。
    pub shell: ShellKind,
    /// 額外保護的路徑：檔案本身，或整個目錄。
    pub extra: Vec<PathBuf>,
}

/// 目錄的實際位置。模型能改動 scratchpad 所在的樹，所以最後兩層被換成符號連結時不採用。
fn real_dir(dir: &Path) -> Option<PathBuf> {
    let real = resolve_path(dir, Path::new("/"))?;
    let tail = |p: &Path| p.components().rev().take(2).map(|c| c.as_os_str().to_os_string()).collect::<Vec<_>>();
    (dir.is_absolute() && tail(&real) == tail(dir)).then_some(real)
}

impl Session {
    /// `real`（已解析符號連結與 `..`）是否為例外。
    pub(super) fn exempts(&self, real: &Path) -> bool {
        let inside = |dir: &Option<PathBuf>| {
            let dir = dir.as_deref().and_then(real_dir);
            dir.is_some_and(|d| real != d && real.starts_with(&d))
        };
        let markdown = real.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
        inside(&self.scratchpad) || (markdown && inside(&self.memory)) || self.is_plan(real)
    }

    fn is_plan(&self, real: &Path) -> bool {
        let Some((dir, id)) = &self.plan else { return false };
        let name = real.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let seq = name.strip_prefix(id.as_str()).and_then(|n| n.strip_prefix('-')).and_then(|n| n.strip_suffix(".md"));
        let numbered = seq.is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
        numbered && !id.is_empty() && crate::plans_dir::is_new_or_sole_file(real) && real.parent().is_some_and(|p| resolve_path(dir, Path::new("/")).as_deref() == Some(p))
    }

    pub(super) fn guards(&self, path: &Path) -> bool {
        self.extra.iter().any(|e| names::within(path, e))
    }
}

static STARTUP: OnceLock<Vec<PathBuf>> = OnceLock::new();

/// 解析旗標指定的路徑；不存在的略過（可能是直接寫在旗標上的 JSON）。保留字面與實際兩個位置。
pub fn startup_paths(raw: &[&Path], cwd: &Path) -> Vec<PathBuf> {
    let existing = raw.iter().map(|p| cwd.join(p)).filter(|p| p.exists());
    let mut out: Vec<PathBuf> = Vec::new();
    for path in existing {
        for path in [Some(super::super::lexical_normalize(&path)), resolve_path(&path, cwd)].into_iter().flatten() {
            if !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

/// 登記 `--plugin-dir`、`--settings`、`--mcp-config`、`--agents` 指定的路徑（僅第一次生效）。
/// 須在 `--worktree` 切換目錄之前呼叫，相對路徑才以啟動目錄解析。
pub fn register_startup(raw: &[&Path]) {
    if let Ok(cwd) = std::env::current_dir() {
        let _ = STARTUP.set(startup_paths(raw, &cwd));
    }
}

/// 已登記的路徑；未登記時為空。
pub fn startup() -> &'static [PathBuf] {
    STARTUP.get().map(Vec::as_slice).unwrap_or(&[])
}
