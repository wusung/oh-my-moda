//! 由設定得出各路徑的存取限制（FR-073-02）。路徑都已解析符號連結。

use super::credentials::{self, Credentials};
use super::mount_check::lookup;
use super::placeholder::Mark;
use super::session::Session;
use oh_my_moda_config::block::FixedDir;
use oh_my_moda_config::link_registry::Expected;
use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::settings::sandbox::SandboxFilesystem;
use std::path::{Path, PathBuf};

mod git;
mod listed;
mod startup;
pub(super) use listed::{close, Reason};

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

const USER_SETTINGS: [&str; 3] = ["settings.json", "settings.yaml", "settings.yml"];

/// 命令執行時的目錄。
pub(super) struct Context<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
    /// 每使用者暫存目錄。
    pub tmp: Option<&'a Path>,
    /// 附加目錄。
    pub additional: &'a [FixedDir],
    /// 專案與使用者目錄以外的設定檔（`--settings`、managed）。
    pub other_settings: &'a [PathBuf],
    /// 信任來源（使用者層、`--settings`、managed）的 `filesystem.allowWrite`（未解析）。
    pub trusted_allow_write: &'a [String],
    /// 執行命令的 bash：在沙箱內要能執行，但不能改寫（FR-320-07）。
    pub shell: Option<&'a Path>,
    pub session: &'a Session,
    /// 執行中的沙箱命令登記的連結（FR-073-23）。
    pub links: &'a Expected,
    /// 登記目錄；沙箱內看不到。
    pub registry: Option<&'a Path>,
    /// 正在載入設定，還沒有執行命令。
    pub loading: bool,
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Policy {
    pub writable: Vec<PathBuf>,
    /// 即使上層被隱藏仍要看得到：列入 `denyWrite` 的工作目錄，以及執行命令的 bash。
    pub visible: Vec<PathBuf>,
    pub read_only: Vec<PathBuf>,
    /// `read_only` 中需要特定佔位種類的 git 位置（不存在時）；其餘位置為既有的 JSON 佔位。
    pub marks: Vec<(PathBuf, Mark)>,
    pub hidden: Vec<PathBuf>,
    /// 通往 `read_only`、`hidden` 與可寫範圍途中的每個符號連結，與它的目標。
    pub links: Vec<(PathBuf, PathBuf)>,
    /// 可寫範圍解析後的位置，不存在或不開放的也列出：命令不得在途中放上連結（D-227）。
    pub roots: Vec<PathBuf>,
    /// 可寫範圍途中，其他執行中的命令已登記的位置。
    pub shared: Vec<PathBuf>,
}

impl Policy {
    pub fn new(fs: &SandboxFilesystem, ctx: &Context, cred: &Credentials) -> anyhow::Result<Self> {
        let entries = |list: &[String]| -> Vec<(String, PathBuf)> {
            let texts = list.iter().map(|s| s.trim()).filter(|s| !s.is_empty());
            texts.map(|s| (s.to_string(), normalize_path(s, ctx.cwd, ctx.home))).collect()
        };
        // 先固定可寫範圍：下面的錯誤不得讓它延後到命令執行之後才解析。
        // `allowWrite` 與附加目錄經過連結或無法解析時不開放，其他命令照常執行（D-237）。
        let listed = close(&entries(&fs.allow_write), ctx);
        let cred = &listed.without_closed(cred);
        // linked worktree：主 git 目錄可寫（其餘主工作樹檔案仍唯讀）；辨識條件見 `git::linked_worktree`。
        // 主與 worktree 自己的目錄都走與其他可寫路徑相同的 denyWrite、denyRead 判斷（SA-353 裁決 3）。
        let worktree = git::linked_worktree(ctx.cwd);
        let modules = module_dirs(ctx, worktree.as_ref());
        let implicit = implicit_modules(ctx, fs, &modules);
        let git_dirs: Vec<PathBuf> = worktree.iter().flat_map(|(main, own)| [main.clone(), own.clone()]).collect();
        let configured: Vec<PathBuf> = std::iter::once(ctx.cwd.to_path_buf())
            .chain(listed.open.iter().cloned())
            .chain(ctx.tmp.map(Path::to_path_buf))
            .chain(git_dirs)
            .chain(modules.clone())
            .collect();
        let candidates = ctx.session.writable(&configured, ctx.links, ctx.cwd, ctx.loading);

        let mut links = Vec::new();
        let mut resolved = |path: &Path| {
            let walk = ctx.links.walk(path, ctx.cwd);
            let walk = walk.map_err(|e| anyhow::anyhow!("沙箱無法解析路徑 {}（{e}），命令未執行", path.display()))?;
            links.extend(walk.links);
            anyhow::Ok(walk.path)
        };
        // 略過無法解析的路徑等於不登記，命令就能在該處留下連結（D-227a）。
        let mut roots = configured.iter().map(|path| resolved(path)).collect::<anyhow::Result<Vec<_>>>()?;
        roots.extend(listed.closed.iter().filter_map(|item| item.root(&mut resolved)));
        let shared = roots.iter().flat_map(|root| root.ancestors()).filter(|p| ctx.links.contains(p)).map(Path::to_path_buf).collect();
        let cwd = resolved(ctx.cwd)?;
        // 連同會話中曾經指向的位置：連結被換掉後，原本的位置仍受限制。
        // 路徑以 PathBuf 傳入，不經文字（非 UTF-8 路徑不被改寫）；文字只當登記的鍵。
        let mut denied = |items: &[(String, PathBuf)]| -> anyhow::Result<Vec<PathBuf>> {
            let mut out = Vec::new();
            for (text, path) in items {
                for path in ctx.session.denied(text, resolved(path)?) {
                    out.push(resolved(&path)?);
                }
            }
            out.sort();
            out.dedup();
            Ok(out)
        };
        // 使用者自己的 denyRead 與憑證位置分開記：憑證位置由 plan 依信任來源判斷。
        let user_hidden = denied(&entries(&fs.deny_read))?;
        let cred_items: Vec<(String, PathBuf)> = cred.locations.iter().map(|l| (l.display().to_string(), l.clone())).collect();
        let cred_hidden = denied(&cred_items)?;
        let mut hidden = user_hidden.clone();
        if let Some(registry) = ctx.registry {
            anyhow::ensure!(!cwd.starts_with(registry), "工作目錄位於沙箱的登記目錄 {} 內，命令未執行", registry.display());
            hidden.push(registry.to_path_buf());
        }
        let deny_write = denied(&entries(&fs.deny_write))?;
        // `denied` 的可變借用到此為止，之後才能用 `resolved`。
        let exists = |p: &Path| matches!(lookup(p), Ok(Some(_)));
        let plan = credentials::plan(cred, &mut resolved, &exists, &user_hidden, &cred_hidden)?;
        hidden.extend(plan.hidden.iter().cloned());
        let covers = |list: &[PathBuf], path: &Path| list.iter().any(|d| path.starts_with(d));

        // 工作目錄與暫存目錄不受上層的 denyRead 影響，否則沒有命令能執行（比照 Claude Code）。
        let needed = |p: &PathBuf| *p == cwd || ctx.tmp == Some(p.as_path());
        let mut writable: Vec<PathBuf> = Vec::new();
        for path in candidates {
            // 使用者 denyRead 一律移除可寫；憑證位置只在非信任來源的可寫項目上移除（FR-073-18）。
            let cred_blocked = covers(&plan.hidden, &path) && !covers(&plan.writable, &path);
            let denied = covers(&deny_write, &path) || ((covers(&user_hidden, &path) || cred_blocked) && !needed(&path));
            if !denied && !writable.contains(&path) {
                writable.push(path);
            }
        }
        listed.warn(&writable, ctx);
        let mut visible = if writable.contains(&cwd) { Vec::new() } else { vec![cwd.clone()] };
        // 信任來源對憑證位置的重新開放、`~/.ssh` 公開檔（plan 已過濾）。
        visible.extend(plan.visible.iter().cloned());
        // 一般 allowRead：若最深的可寫上層不比使用者 denyRead 淺，該處本來就可讀寫，不加唯讀蓋過（工作目錄等）。
        let depth = |list: &[PathBuf], p: &Path| list.iter().filter(|d| p.starts_with(d)).map(|d| d.components().count()).max();
        for path in &plan.general {
            if depth(&writable, path).zip(depth(&user_hidden, path)).is_some_and(|(w, d)| w >= d) {
                continue;
            }
            visible.push(path.clone());
        }
        let (protected_ro, marks) = protected_with_startup(&writable, worktree.as_ref(), &implicit, ctx, &listed.open, &mut resolved)?;
        let mut read_only = deny_write;
        read_only.extend(protected_ro);
        let shell = ctx.shell.map(&mut resolved).transpose()?;
        if let Some(shell) = shell.iter().find(|s| covers(&hidden, s) || covers(&writable, s)) {
            visible.push(shell.clone());
            read_only.push(shell.clone()); // 上層目錄也不能搬走
        }
        let hidden = hidden.into_iter().filter(|p| !needed(p) && shell.as_ref() != Some(p)).collect();
        Ok(Self { writable, visible, read_only, marks, hidden, links, roots, shared })
    }

    /// `rm` 的攔截程式所在的目錄：不論設定，一律看得到而不可寫（REQ-328 FR-328-14）。
    pub fn with_rm_guard(mut self, dir: Option<&Path>) -> Self {
        if let Some(dir) = dir {
            self.writable.retain(|path| !path.starts_with(dir));
            self.hidden.retain(|path| !path.starts_with(dir));
            self.visible.push(dir.to_path_buf());
            self.read_only.push(dir.to_path_buf());
        }
        self
    }
}

/// `path` 存在（懸空的連結也算）。途中與它本身若是已登記的連結，以登記為準：另一個命令可能正好移除了它。
/// 無法確定時當成存在，由呼叫端解析時回報錯誤。
fn is_present(path: &Path, ctx: &Context) -> bool {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return true };
    let Ok(parent) = ctx.links.walk(parent, ctx.cwd) else { return true };
    let real = parent.path.join(name);
    ctx.links.is_link(&real) || !matches!(lookup(&real), Ok(None))
}

/// `path` 是目錄，或無法確定。連結同樣以登記為準。
fn may_be_dir(path: &Path, ctx: &Context) -> bool {
    ctx.links.walk(path, ctx.cwd).map_or(true, |walk| lookup(&walk.path).map_or(true, |node| node.is_some_and(|node| node.is_dir)))
}

/// 真正的目錄（不跟隨連結）。
fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_dir())
}

/// 已知 git 目錄（工作目錄的 `.git`、巢狀 repo、linked worktree 的主與自己的目錄）內的子模組目錄。
/// 可寫，但仍經過與其他可寫路徑相同的 `denyWrite`、`denyRead` 判斷（SA-353 裁決 5）。
fn module_dirs(ctx: &Context, worktree: Option<&(PathBuf, PathBuf)>) -> Vec<PathBuf> {
    let nested = ctx.session.nested(ctx.cwd, git::scan_nested);
    let linked = worktree.into_iter().flat_map(|(main, own)| [main.clone(), own.clone()]);
    let gitdirs = std::iter::once(ctx.cwd.join(".git")).chain(nested).chain(linked);
    gitdirs.filter(|gitdir| is_real_dir(gitdir)).flat_map(|gitdir| git::module_dirs(&gitdir)).collect()
}

/// 受保護位置解析後的路徑（一般位置與附佔位種類的 git 位置），以及 git 位置的種類。
fn resolve_protected(found: (Vec<PathBuf>, Vec<(PathBuf, Mark)>), resolved: &mut dyn FnMut(&Path) -> anyhow::Result<PathBuf>) -> anyhow::Result<(Vec<PathBuf>, Vec<(PathBuf, Mark)>)> {
    let (paths, git) = found;
    let mut out = paths.iter().map(|p| resolved(p.as_path())).collect::<anyhow::Result<Vec<_>>>()?;
    let marks = git.into_iter().map(|(p, mark)| anyhow::Ok((resolved(&p)?, mark))).collect::<anyhow::Result<Vec<_>>>()?;
    out.extend(marks.iter().map(|(p, _)| p.clone()));
    Ok((out, marks))
}

/// `resolve_protected` 之後加入家目錄 shell 啟動檔保護（D-431）：位於可寫範圍之下的啟動檔
/// 加入 `protected_ro`；信任來源明列的檔案從 `protected_ro` 移除，但 mark 照常登記。
fn protected_with_startup(
    writable: &[PathBuf],
    worktree: Option<&(PathBuf, PathBuf)>,
    implicit: &[PathBuf],
    ctx: &Context,
    listed_open: &[PathBuf],
    resolved: &mut dyn FnMut(&Path) -> anyhow::Result<PathBuf>,
) -> anyhow::Result<(Vec<PathBuf>, Vec<(PathBuf, Mark)>)> {
    let (mut protected_ro, mut marks) = resolve_protected(protected(writable, worktree, implicit, ctx), resolved)?;
    let (startup_ro, startup_marks, released) =
        startup::protected(ctx.home, ctx.cwd, &writable, ctx.trusted_allow_write, listed_open, resolved)?;
    // `protected()` 的 EXISTING 清單可能已把家目錄下的啟動檔加入 protected_ro，放行者須一併移除。
    protected_ro.retain(|p| !released.contains(p));
    protected_ro.extend(startup_ro);
    marks.extend(startup_marks);
    Ok((protected_ro, marks))
}

/// 子模組目錄中，使用者沒有明列（`allowWrite`、附加目錄）的部分：不套用工作目錄的設定檔保護，也不在其中建立檔案（審查第 3 點）。
fn implicit_modules(ctx: &Context, fs: &SandboxFilesystem, modules: &[PathBuf]) -> Vec<PathBuf> {
    let allowed = fs.allow_write.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| normalize_path(s, ctx.cwd, ctx.home));
    let explicit: Vec<PathBuf> = allowed.chain(ctx.additional.iter().map(|dir| dir.path.clone())).chain(std::iter::once(ctx.cwd.to_path_buf())).collect();
    let same = |a: &Path, b: &Path| a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y);
    // 存解析後的路徑：工作目錄經由連結時，與 `protected` 的 `root`（已解析）比對才會一致（審查第 2 點）。
    let real = |p: &PathBuf| p.canonicalize().unwrap_or_else(|_| p.clone());
    modules.iter().filter(|module| !explicit.iter().any(|e| same(module, e))).map(real).collect()
}

/// 沙箱內一律不可寫的位置：路徑，與需要特定佔位種類的 git 位置（後者另回傳）。
fn protected(writable: &[PathBuf], worktree: Option<&(PathBuf, PathBuf)>, implicit: &[PathBuf], ctx: &Context) -> (Vec<PathBuf>, Vec<(PathBuf, Mark)>) {
    let mut out = ctx.other_settings.to_vec();
    let mut git_marks = Vec::new();
    // 另一個會話可能正好把目錄移走或換成連結，所以只有確定是檔案時才略過。
    let is_file = |path: &Path| matches!(lookup(path), Ok(Some(node)) if !node.is_dir);
    // linked worktree 的主 git 目錄與 worktree 自己的目錄：不是工作目錄，不套用工作目錄的設定檔保護。
    let git_home: Vec<&Path> = worktree.map(|(main, own)| vec![main.as_path(), own.as_path()]).unwrap_or_default();
    for root in writable.iter().filter(|r| !is_file(r) && Some(r.as_path()) != ctx.tmp) {
        // 可寫的根目錄本身是 git 目錄（主 git 目錄、allowWrite 直接列出的 `.git`）：額外保護其內容。
        // 一旦判定為 git 目錄即記在會話中，之後移走 `refs` 等也不解除（SA-353）。
        if ctx.session.gitdir(root, git::is_gitdir(root)) {
            git_marks.extend(git::protected_in_gitdir(root));
        }
        // 使用者沒有明列的子模組目錄：只保護 git 目錄本身，不建立設定檔佔位（審查第 3 點）。
        if git_home.contains(&root.as_path()) || implicit.contains(root) {
            continue;
        }
        out.extend(SETTINGS.iter().map(|f| root.join(f)));
        out.extend(EXISTING.iter().map(|f| root.join(f)).filter(|p| is_present(p, ctx)));
        let dotgit = root.join(".git");
        if may_be_dir(&dotgit, ctx) {
            git_marks.extend(git::protected_in_gitdir(&dotgit));
        } else if matches!(lookup(&dotgit), Ok(Some(node)) if !node.is_dir) {
            out.push(dotgit); // linked worktree 的 `.git` 檔
        }
        // 可寫的是設定目錄本身（例如 allowWrite 列出 `~/.claude`）。
        if root.ends_with(".claude") || root.ends_with(".ommd") {
            out.extend(USER_SETTINGS.iter().chain(&["settings.local.json"]).map(|f| root.join(f)));
        }
    }
    if let Some((_, own)) = worktree.filter(|(_, own)| writable.contains(own)) {
        git_marks.extend(git::protected_in_worktree(own));
    }
    for dir in ctx.home.iter().flat_map(|h| [h.join(".ommd"), h.join(".claude")]) {
        out.extend(USER_SETTINGS.iter().map(|f| dir.join(f)));
    }
    // 資料夾信任清單，以及 MCP 伺服器與其核准紀錄：改寫後，專案的 hooks 或伺服器會在沙箱外執行。
    out.extend(ctx.home.iter().flat_map(|h| [oh_my_moda_config::trust::list_path(h), h.join(".ommd.json")]));
    // worktree 狀態決定離開時切換到哪裡、移除哪個目錄（REQ-189 FR-189-17）。
    out.extend(ctx.home.iter().map(|h| crate::tool::worktree_access::state::dir_in(h)));
    // `--settings` 的行內 JSON：會話中會重新讀取（D-268）。
    out.extend(ctx.home.iter().map(|h| oh_my_moda_config::inline_settings::dir_in(h)));
    // 巢狀 repo 與子模組工作目錄的 `.git`（SA-353 裁決 5）：每個命令只保護清單中仍存在的；不存在的不建立佔位。
    for entry in ctx.session.nested(ctx.cwd, git::scan_nested).iter().filter(|p| p.symlink_metadata().is_ok()) {
        if is_real_dir(entry) {
            git_marks.extend(git::protected_nested(entry));
        } else {
            out.push(entry.clone()); // 子模組工作目錄的 `.git` 檔
        }
    }
    (out, git_marks)
}

#[cfg(test)]
mod tests;
