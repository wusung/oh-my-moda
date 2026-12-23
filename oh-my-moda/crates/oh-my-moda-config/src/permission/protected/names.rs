//! 受保護路徑的清單（REQ-289 FR-289-05 c）與名稱比對；`path_rules` 也用這一份。
//!
//! 只看路徑字面，不讀檔案系統；符號連結由呼叫端解析後再比對。名稱不分 ASCII 大小寫，
//! 因為 macOS 的檔案系統通常不分。

use std::path::Path;

/// 路徑中任一層符合即受保護。`.config/git` 是連續兩層，另外處理。
pub(crate) const DIRS: [&str; 11] = [
    ".cargo", ".claude", ".devcontainer", ".git", ".husky", ".idea", ".moda", ".mvn", ".ommd", ".vscode", ".yarn",
];

/// 檔名符合即受保護。
pub(crate) const FILES: [&str; 41] = [
    ".bash_aliases", ".bash_login", ".bash_logout", ".bash_profile", ".bashrc", ".bazeliskrc", ".bazelrc",
    ".bazelversion", ".bunfig.toml", ".claude.json", ".devcontainer.json", ".envrc", ".gitconfig", ".gitmodules",
    ".lefthook.yaml", ".lefthook.yml", ".mcp.json", ".npmrc", ".ommd.json", ".pnp.cjs", ".pnp.loader.mjs",
    ".pnpmfile.cjs", ".pre-commit-config.yaml", ".profile", ".ripgreprc", ".yarnrc", ".yarnrc.yml", ".zlogin",
    ".zlogout", ".zprofile", ".zshenv", ".zshrc", "bunfig.toml", "gradle-wrapper.properties", "lefthook.yaml",
    "lefthook.yml", "maven-wrapper.properties", "ommd.json", "ommd.yaml", "ommd.yml", "pyrightconfig.json",
];

/// `.claude/worktrees/<名稱>` 內的檔案是否不因 `.claude` 這一層而受保護。
#[derive(Debug, Clone, Copy)]
pub(crate) enum Worktrees<'a> {
    /// 全部不算（Write、Edit）。
    Exempt,
    /// 只有目前目錄所在的那一個不算（Bash）；否則在該 worktree 內工作時每個指令都要核准。
    Containing(&'a Path),
}

fn lower(path: &Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase()).collect()
}

/// 路徑中任一層是受保護目錄，或檔名是受保護檔案。
pub(crate) fn is_protected(path: &Path, worktrees: Worktrees) -> bool {
    let names = lower(path);
    let next_is = |i: usize, name: &str| names.get(i + 1).is_some_and(|n| n == name);
    let in_worktree = |i: usize| {
        next_is(i, "worktrees")
            && names.len() > i + 3
            && match worktrees {
                Worktrees::Exempt => true,
                Worktrees::Containing(cwd) => lower(cwd).starts_with(&names[..i + 3]),
            }
    };
    names.iter().enumerate().any(|(i, name)| match name.as_str() {
        ".claude" => !in_worktree(i),
        ".config" => next_is(i, "git"),
        name => DIRS.contains(&name),
    }) || names.last().is_some_and(|n| FILES.contains(&n.as_str()))
}

/// `path` 是否為 `root` 或在其下；不分 ASCII 大小寫。
pub(crate) fn within(path: &Path, root: &Path) -> bool {
    lower(path).starts_with(&lower(root))
}

/// 兩個路徑是否相同；不分 ASCII 大小寫。
pub(crate) fn same(a: &Path, b: &Path) -> bool {
    lower(a) == lower(b)
}

/// `/` 本身，或 `/` 下的第一層。
pub(crate) fn is_top_level(path: &Path) -> bool {
    path.components().count() <= 2
}
