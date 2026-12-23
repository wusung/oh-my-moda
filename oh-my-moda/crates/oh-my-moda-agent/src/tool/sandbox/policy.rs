//! 由設定得出各路徑的存取限制（FR-073-02）。路徑都已解析符號連結。

use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::permission::resolve::resolve_path;
use oh_my_moda_config::settings::sandbox::SandboxFilesystem;
use std::path::{Path, PathBuf};

/// 專案目錄下 ommd 會載入的設定檔。尚不存在時也不能建立，否則命令可以自行解除沙箱。
const SETTINGS: [&str; 8] = [
    ".claude/settings.json",
    ".claude/settings.local.json",
    ".claude/settings.yaml",
    ".claude/settings.yml",
    ".mcp.json",
    "ommd.json",
    "ommd.yaml",
    "ommd.yml",
];

/// 內容日後會在沙箱外執行或載入的檔案（比照 Claude Code）。已存在的才保護：
/// 替不存在的檔案擺佔位檔會弄亂工作目錄。
const EXISTING: [&str; 15] = [
    ".bash_profile",
    ".bashrc",
    ".claude/agents",
    ".claude/commands",
    ".claude/skills",
    ".gitconfig",
    ".gitmodules",
    ".idea",
    ".moda",
    ".ommd",
    ".profile",
    ".ripgreprc",
    ".vscode",
    ".zprofile",
    ".zshrc",
];

/// git 會執行或據以執行程式的內容；repo 存在時一律保護。
const GIT: [&str; 2] = [".git/config", ".git/hooks"];

const USER_SETTINGS: [&str; 3] = ["settings.json", "settings.yaml", "settings.yml"];

/// 命令執行時的目錄。
pub(super) struct Context<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
    /// 每使用者暫存目錄。
    pub tmp: Option<&'a Path>,
    /// 工作目錄與附加目錄。
    pub working_dirs: &'a [PathBuf],
    /// 專案與使用者目錄以外的設定檔（`--settings`、managed）。
    pub other_settings: &'a [PathBuf],
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Policy {
    pub writable: Vec<PathBuf>,
    /// 工作目錄列入 `denyWrite` 時仍要看得到，即使上層被隱藏。
    pub visible: Vec<PathBuf>,
    pub read_only: Vec<PathBuf>,
    pub hidden: Vec<PathBuf>,
    /// `read_only` 解析前的路徑，用來找出途中的符號連結。
    pub read_only_raw: Vec<PathBuf>,
}

impl Policy {
    pub fn new(fs: &SandboxFilesystem, ctx: &Context) -> anyhow::Result<Self> {
        let named = |list: &[String]| -> Vec<PathBuf> {
            list.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| normalize_path(s, ctx.cwd, ctx.home)).collect()
        };
        let resolved = |path: &Path| {
            resolve_path(path, ctx.cwd)
                .ok_or_else(|| anyhow::anyhow!("沙箱無法解析路徑 {}（符號連結迴圈或無法讀取），命令未執行", path.display()))
        };
        let cwd = resolved(ctx.cwd)?;
        let hidden: Vec<PathBuf> = named(&fs.deny_read).iter().map(|p| resolved(p)).collect::<Result<_, _>>()?;
        let mut raw = named(&fs.deny_write);
        let deny_write: Vec<PathBuf> = raw.iter().map(|p| resolved(p)).collect::<Result<_, _>>()?;
        let covers = |list: &[PathBuf], path: &Path| list.iter().any(|d| path.starts_with(d));

        // 工作目錄與暫存目錄不受上層的 denyRead 影響，否則沒有命令能執行（比照 Claude Code）。
        let needed = |p: &PathBuf| *p == cwd || ctx.tmp == Some(p.as_path());
        let allowed = named(&fs.allow_write);
        let mut writable: Vec<PathBuf> = Vec::new();
        for path in ctx.working_dirs.iter().chain(&allowed).map(PathBuf::as_path).chain(ctx.tmp) {
            // allowWrite 不存在或無法解析時沒有作用。
            let Some(path) = resolve_path(path, ctx.cwd).filter(|p| p.exists()) else { continue };
            let denied = covers(&deny_write, &path) || (covers(&hidden, &path) && !needed(&path));
            if !denied && !writable.contains(&path) {
                writable.push(path);
            }
        }
        let visible = if writable.contains(&cwd) { Vec::new() } else { vec![cwd.clone()] };
        raw.extend(protected(&writable, ctx));
        let read_only = raw.iter().map(|p| resolved(p)).collect::<Result<_, _>>()?;
        let hidden = hidden.into_iter().filter(|p| !needed(p)).collect();
        Ok(Self { writable, visible, read_only, hidden, read_only_raw: raw })
    }
}

/// 沙箱內一律不可寫的檔案。
fn protected(writable: &[PathBuf], ctx: &Context) -> Vec<PathBuf> {
    let mut out = ctx.other_settings.to_vec();
    for root in writable.iter().filter(|r| r.is_dir() && Some(r.as_path()) != ctx.tmp) {
        out.extend(SETTINGS.iter().map(|f| root.join(f)));
        out.extend(EXISTING.iter().map(|f| root.join(f)).filter(|p| p.symlink_metadata().is_ok()));
        if root.join(".git").is_dir() {
            out.extend(GIT.iter().map(|f| root.join(f)));
        }
        // 可寫的是設定目錄本身（例如 allowWrite 列出 `~/.claude`）。
        if root.ends_with(".claude") || root.ends_with(".ommd") {
            out.extend(USER_SETTINGS.iter().chain(&["settings.local.json"]).map(|f| root.join(f)));
        }
    }
    for dir in ctx.home.iter().flat_map(|h| [h.join(".ommd"), h.join(".claude")]) {
        out.extend(USER_SETTINGS.iter().map(|f| dir.join(f)));
    }
    // 資料夾信任清單，以及 MCP 伺服器與其核准紀錄：改寫後，專案的 hooks 或伺服器會在沙箱外執行。
    out.extend(ctx.home.iter().flat_map(|h| [oh_my_moda_config::trust::list_path(h), h.join(".ommd.json")]));
    out
}

#[cfg(test)]
mod tests;
