//! Worktree 存取控制（REQ-189 FR-189-04/08/09/10）。
//!
//! 在 worktree 內部執行的寫入類工具呼叫，不得寫入同一 repo 的其他 linked worktree
//! （D-028／D-034）；其他寫入與所有讀取回到一般權限流程（D-032）。「在 worktree 內」＝有 EnterWorktree state 檔，
//! 或 cwd 位於 linked worktree（一般 repo 的主 working tree 不算）。
//! 提供：
//! - 讀取 `.claude/worktrees/.enter_worktree_state.json` 取得當前 worktree 路徑
//! - 讀取 worktree 根目錄下的 `.worktreeinclude` 安全名單
//! - 檢查 `permissions.blockWritesOutsideWorkingDirectories` 設定
//! - 判斷給定路徑是否允許在當前 worktree 內存取

use oh_my_moda_config::settings::Settings;
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const STATE_FILE: &str = ".enter_worktree_state.json";
const WORKTREES_DIR: &str = ".claude/worktrees";
const WORKTREE_INCLUDE: &str = ".worktreeinclude";

/// 詞法正規化路徑（不碰檔案系統）。
fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s),
            Component::RootDir => out.push(Path::new("/")),
            Component::Prefix(p) => out.push(p.as_os_str()),
        }
    }
    out
}

/// 路徑是否位於 root 之內（含 root 本身）；以元件為界。
fn path_within(path: &Path, root: &Path) -> bool {
    let root = lexical_normalize(root);
    path.starts_with(&root)
}

/// 狀態檔所在目錄：`<git 庫根目錄>/.claude/worktrees/`。
///
/// 優先以 `git rev-parse --git-common-dir` 定位庫根；在 linked worktree
/// 內執行仍會回到主庫的 `.git`，因此 EnterWorktreeTool 儲存狀態的位置
/// 與 ExitWorktreeTool／worktree_access 讀取的位置一致。非 git 目錄則
/// 退回處理序目前工作目錄（保留舊行為）。
pub fn state_dir() -> Option<PathBuf> {
    let output = Command::new("git")
        .arg("rev-parse")
        .arg("--git-common-dir")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let git_dir = String::from_utf8_lossy(&output.stdout);
    let git_dir = git_dir.trim();
    if git_dir.is_empty() {
        return None;
    }
    PathBuf::from(git_dir)
        .parent()
        .map(|root| root.join(".claude").join("worktrees"))
}

/// 當前是否處於 worktree 內，若是則回傳 worktree 根路徑。
///
/// 優先讀取 `.enter_worktree_state.json`（EnterWorktreeTool / setup_worktree 寫入）；
/// 若無 state 檔，則偵測處理序目前工作目錄所在的 linked git worktree 根，以確保 CLI
/// 在 linked worktree 內直接啟動時（未經 EnterWorktreeTool 亦能）綁定正確的 worktree 根，
/// 使 `is_path_allowed` 的 worktree 隔離能正常施加，禁止跨工作樹存取。
pub fn current_worktree_root() -> Option<PathBuf> {
    // 優先從 state 檔讀取
    if let Some(root) = state_worktree_root() {
        return Some(root);
    }
    // Fallback：偵測 cwd 所在的 git worktree 根
    detect_cwd_worktree_root()
}

/// 從 `.enter_worktree_state.json` 讀取當前 worktree 根。
fn state_worktree_root() -> Option<PathBuf> {
    let state_path = state_dir()
        .map(|dir| dir.join(STATE_FILE))
        .or_else(|| env::current_dir().ok().map(|cwd| cwd.join(WORKTREES_DIR).join(STATE_FILE)));
    let state_path = match state_path {
        Some(p) => p,
        None => return None,
    };
    let content = fs::read_to_string(&state_path).ok()?;
    let state: serde_json::Value = serde_json::from_str(&content).ok()?;
    let worktree = state.get("current_worktree")?.as_str()?;
    Some(PathBuf::from(worktree))
}

/// 在 `cwd` 執行 `git rev-parse <arg>`，回傳去除空白的輸出（失敗或空輸出 → None）。
fn git_rev_parse(cwd: &Path, arg: &str) -> Option<String> {
    let output = Command::new("git")
        .arg("rev-parse")
        .arg(arg)
        .current_dir(cwd)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!out.is_empty()).then_some(out)
}

/// 以 cwd 解析 git 回傳的（可能為相對的）目錄並正規化。
fn resolve_git_path(cwd: &Path, p: &str) -> PathBuf {
    let joined = cwd.join(p);
    fs::canonicalize(&joined).unwrap_or_else(|_| lexical_normalize(&joined))
}

/// 偵測 cwd 所在的 **linked** git worktree 根路徑（D-032）。
///
/// 只有 `--git-dir` 與 `--git-common-dir` 正規化後不同（即 cwd 位於
/// `git worktree add` 建立的 linked worktree）才回傳根目錄；一般 repo 的
/// 主 working tree、submodule 與非 git 目錄回傳 None，不施加隔離。
fn detect_cwd_worktree_root() -> Option<PathBuf> {
    let cwd = env::current_dir().ok()?;
    let git_dir = resolve_git_path(&cwd, &git_rev_parse(&cwd, "--git-dir")?);
    let common_dir = resolve_git_path(&cwd, &git_rev_parse(&cwd, "--git-common-dir")?);
    if git_dir == common_dir {
        return None;
    }
    git_rev_parse(&cwd, "--show-toplevel").map(PathBuf::from)
}

/// 持久化 worktree 狀態（current_worktree 與 original_dir）。
///
/// 狀態檔寫入 `<git 庫根目錄>/.claude/worktrees/.enter_worktree_state.json`，
/// 與 EnterWorktreeTool／ExitWorktreeTool 的讀寫位置一致。
pub fn write_state(current_worktree: &Path, original_dir: &Path) -> anyhow::Result<()> {
    let worktrees_dir = state_dir().unwrap_or_else(|| {
        env::current_dir()
            .map(|cwd| cwd.join(WORKTREES_DIR))
            .unwrap_or_default()
    });
    fs::create_dir_all(&worktrees_dir)?;
    let state_path = worktrees_dir.join(STATE_FILE);
    let state = serde_json::json!({
        "original_dir": original_dir.to_string_lossy(),
        "current_worktree": current_worktree.to_string_lossy(),
    });
    fs::write(&state_path, serde_json::to_string_pretty(&state)?)?;
    Ok(())
}

/// 讀取 worktree 根目錄下的 `.worktreeinclude` 安全名單。
/// 回傳相對於 worktree 根的允許路徑清單（已正規化，排除註解與空行）。
pub fn read_worktree_include(worktree_root: &Path) -> Vec<PathBuf> {
    let include_path = worktree_root.join(WORKTREE_INCLUDE);
    let content = match fs::read_to_string(&include_path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p = PathBuf::from(line);
        let normalized = lexical_normalize(&p);
        if !normalized.as_os_str().is_empty() {
            out.push(normalized);
        }
    }
    out
}

/// 將寫入目標解析為實體路徑：存在則 canonicalize；不存在則 canonicalize
/// 最深的既存祖先目錄，再接回其餘元件（防 `..`／symlink 繞過，D-034）。
fn canonicalize_target(path: &Path) -> PathBuf {
    if let Ok(p) = fs::canonicalize(path) {
        return p;
    }
    let normalized = lexical_normalize(path);
    let mut rest = Vec::new();
    let mut cur = normalized.as_path();
    while let Some(parent) = cur.parent() {
        if let Some(name) = cur.file_name() {
            rest.push(name.to_os_string());
        }
        if let Ok(mut base) = fs::canonicalize(parent) {
            for name in rest.iter().rev() {
                base.push(name);
            }
            return base;
        }
        cur = parent;
    }
    normalized
}

/// 以 `git worktree list --porcelain` 列出 `dir` 所屬 repo 的所有 worktree 根
/// （第一筆為主 working tree），路徑皆已 canonicalize。git 失敗回傳空清單。
fn list_worktree_roots(dir: &Path) -> Vec<PathBuf> {
    let Ok(output) = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(dir)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .map(|p| canonicalize_target(Path::new(p)))
        .collect()
}

/// 寫入目標是否落在同一 repo 的**另一個 linked worktree**（D-034）。
///
/// 取所有 worktree 根中包含 `target` 的最深者：若它不是主 working tree、
/// 也不是目前 worktree，才算寫入其他 linked worktree（巢狀 worktree 以最深者為準）。
fn in_other_linked_worktree(target: &Path, current_root: &Path) -> bool {
    let mut roots = list_worktree_roots(current_root);
    if roots.is_empty() {
        if let Ok(cwd) = env::current_dir() {
            roots = list_worktree_roots(&cwd);
        }
    }
    let Some(main_root) = roots.first().cloned() else {
        return false;
    };
    let owner = roots
        .iter()
        .filter(|r| target.starts_with(r))
        .max_by_key(|r| r.components().count());
    match owner {
        Some(r) => r != &main_root && r != current_root,
        None => false,
    }
}

/// 判斷給定路徑是否允許在當前 worktree 內存取。
///
/// 規則：
/// 0. 讀取（`is_write` 為 false）不受 worktree 隔離限制，回到一般權限流程（D-032，對標 Claude Code）。
/// 1. 若當前不在 worktree 內（無 state，且 cwd 不在 linked worktree），一律允許。
/// 2. 路徑位於 worktree 根內 → 允許。
/// 3. 路徑符合 `.worktreeinclude` 中任一條目 → 允許。
/// 4. 路徑（canonicalize 後）落在同一 repo 的其他 linked worktree → 拒絕（D-028）。
/// 5. 其他寫入（主 working tree、/tmp 等）→ 允許，回到一般權限流程（D-034）。
///
/// `is_write` 表示該呼叫是否為寫入操作（write/edit/fs write/rm 等）。
pub fn is_path_allowed(
    path: &Path,
    _settings: &Settings,
    is_write: bool,
) -> bool {
    if !is_write {
        return true;
    }
    let Some(worktree_root) = current_worktree_root() else {
        // 不在 worktree 內：不施加 worktree 隔離
        return true;
    };

    let abs_path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let abs_path = lexical_normalize(&abs_path);
    let worktree_root = lexical_normalize(&worktree_root);
    let target = canonicalize_target(&abs_path);
    let current_root = canonicalize_target(&worktree_root);

    // 規則 2：在 worktree 內（以實體路徑比對，symlink 指向他處不算）
    if target.starts_with(&current_root) {
        return true;
    }

    // 規則 3：符合 .worktreeinclude 安全名單
    let includes = read_worktree_include(&worktree_root);
    for inc in &includes {
        let inc_path = worktree_root.join(inc);
        let inc_path = lexical_normalize(&inc_path);
        if path_within(&abs_path, &inc_path) {
            return true;
        }
    }

    // 規則 4／5：只拒絕寫入其他 linked worktree（D-028／D-034）
    !in_other_linked_worktree(&target, &current_root)
}

/// 從工具呼叫參數中提取主要路徑參數（用於存取檢查）。
///
/// Bash 的 `command` 字串中提取第一個絕對（`/` 開頭）或 tilde（`~` 開頭）
/// 路徑 token 作為檢查目標；無此類 token 則以整個命令字串當路徑檢查，
/// 使 `blockWritesOutsideWorkingDirectories` 對 Bash 寫入生效（FR-189-04/09）。
pub fn tool_main_path(tool_name: &str, args: &Value) -> Option<PathBuf> {
    match tool_name {
        "read" | "write" | "edit" | "fs" => {
            args.get("path").and_then(Value::as_str).map(PathBuf::from)
        }
        "bash" => {
            let Some(cmd) = args.get("command").and_then(Value::as_str) else {
                return None;
            };
            let path = cmd
                .split_whitespace()
                .find(|t| t.starts_with('/') || t.starts_with('~'))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(cmd));
            Some(path)
        }
        _ => return None,
    }
}

/// Bash 命令是否屬於寫入操作（以命令字串啟發式判斷）。
fn is_write_command(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    lower.contains('>')
        || lower.contains(" tee ")
        || lower.starts_with("rm ")
        || lower.contains(" rm ")
        || lower.starts_with("mv ")
        || lower.contains(" mv ")
        || lower.starts_with("cp ")
        || lower.contains(" cp ")
        || lower.starts_with("mkdir")
        || lower.contains(" mkdir ")
        || lower.starts_with("touch ")
        || lower.contains(" touch ")
        || lower.starts_with("git ")
        || lower.contains(" git ")
        || lower.starts_with("cargo ")
        || lower.contains(" cargo ")
        || lower == "rm"
        || lower == "mv"
        || lower == "cp"
}

/// 判斷工具呼叫是否為寫入操作。
pub fn is_write_tool(tool_name: &str, args: &Value) -> bool {
    match tool_name {
        "write" | "edit" => true,
        "bash" => args
            .get("command")
            .and_then(|v| v.as_str())
            .map(is_write_command)
            .unwrap_or(false),
        "fs" => args
            .get("operation")
            .and_then(|v| v.as_str())
            .map(|op| op == "write" || op == "edit" || op == "delete" || op == "remove")
            .unwrap_or(false),
        _ => false,
    }
}

/// worktree 隔離檢查（FR-189-04/09，D-034）：該工具呼叫寫入同一 repo 其他 linked worktree 時回傳拒絕訊息。
pub fn deny_message(tool_name: &str, args: &Value, settings: &Settings) -> Option<String> {
    let path = tool_main_path(tool_name, args)?;
    if is_path_allowed(&path, settings, is_write_tool(tool_name, args)) {
        return None;
    }
    Some(format!(
        "permission denied: worktree isolation blocks access to '{}' in another linked worktree of this repository",
        path.display()
    ))
}

#[cfg(test)]
mod tests;
