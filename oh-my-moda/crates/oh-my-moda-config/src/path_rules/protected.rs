//! 受保護路徑（REQ-289 FR-289-05 c 的清單）。
//!
//! 這裡只用來避免新的 allow 比對多放行（NFR-298-02）；各模式的完整判定由 D-133、D-135 實作，
//! 屆時共用這份清單。

use std::path::Path;

const DIRS: [&str; 11] = [
    ".claude", ".cargo", ".devcontainer", ".git", ".husky", ".idea", ".moda", ".mvn", ".ommd", ".vscode", ".yarn",
];

const FILES: [&str; 41] = [
    ".bash_aliases", ".bash_login", ".bash_logout", ".bash_profile", ".bashrc", ".bazeliskrc", ".bazelrc",
    ".bazelversion", ".bunfig.toml", ".claude.json", ".devcontainer.json", ".envrc", ".gitconfig", ".gitmodules",
    ".lefthook.yaml", ".lefthook.yml", ".mcp.json", ".npmrc", ".ommd.json", ".pnp.cjs", ".pnp.loader.mjs",
    ".pnpmfile.cjs", ".pre-commit-config.yaml", ".profile", ".ripgreprc", ".yarnrc", ".yarnrc.yml", ".zlogin",
    ".zlogout", ".zprofile", ".zshenv", ".zshrc", "bunfig.toml", "gradle-wrapper.properties", "lefthook.yaml",
    "lefthook.yml", "maven-wrapper.properties", "ommd.json", "ommd.yaml", "ommd.yml", "pyrightconfig.json",
];

/// 路徑中任一層是受保護目錄，或檔名是受保護檔案。`.claude/worktrees/` 本身不算。
pub(super) fn is_protected(path: &Path) -> bool {
    let names: Vec<String> = path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    let next_is = |i: usize, name: &str| names.get(i + 1).is_some_and(|n| n == name);
    names.iter().enumerate().any(|(i, name)| match name.as_str() {
        ".claude" => !next_is(i, "worktrees"),
        ".config" => next_is(i, "git"),
        name => DIRS.contains(&name),
    }) || names.last().is_some_and(|n| FILES.contains(&n.as_str()))
}
