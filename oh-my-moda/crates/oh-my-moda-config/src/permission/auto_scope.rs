//! `auto` 模式另外需要的分類與判定（REQ-289 FR-289-05 c～f）。
//!
//! 其他模式不使用這裡的結果。[`refine`] 在一般分類之後執行：
//! - 經符號連結寫到工作目錄外或受保護路徑：[`ToolClass::LinkEscape`]，要使用者核准。
//! - 檔案指令不能確定都在工作目錄內：[`ToolClass::FsCommandOutside`]，allow 規則不能核准，送分類器。
//! - 工作目錄內的 `mv`、`ln`、遞迴 `cp` 等：改為 [`ToolClass::Other`]，沒有 allow 規則就送分類器。

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::protected::command::copy_operands;
use super::protected::later;
use super::protected::names::{is_protected, Worktrees};
use super::protected::walk::{State, Visitor};
use super::protected::Hit;
use super::{bash_files, fs_command, lexical_normalize, normalize_path, path_within, resolve::resolve_path, Decision, ToolClass};
use crate::bash_script::{ShellKind, ShellWord, Simple};
use crate::bash_words::{split_words, Quote, Word};
use crate::tool_names;

/// 免權限、但 `auto` 模式仍要送分類器的工具（FR-289-05 e）。
const REVIEWED: [&str; 3] = ["agent", "create_subagent", "sendmessage"];

/// 依 `auto` 模式的規則調整分類。`home` 是命令使用的家目錄。
pub fn refine(class: ToolClass, tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>, shell: ShellKind) -> ToolClass {
    if matches!(class, ToolClass::AlwaysAsk(_) | ToolClass::ReadOnlyCommand | ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. }) {
        return class;
    }
    let text = |keys: &[&str]| keys.iter().find_map(|key| args.get(*key).and_then(Value::as_str));
    let scope = Scope { cwd, dirs: crate::block::writable_directories(cwd) };
    match tool_name.to_ascii_lowercase().as_str() {
        "write" | "edit" => {
            let Some(raw) = text(&["path", "file_path"]) else { return class };
            let path = if raw.starts_with('~') { normalize_path(raw, cwd, home) } else { cwd.join(raw) };
            scope.check(&path, Worktrees::Exempt).unwrap_or(class)
        }
        "notebookedit" => {
            let Some(raw) = text(&["notebook_path"]) else { return class };
            let path = if raw.starts_with('~') { normalize_path(raw, cwd, home) } else { cwd.join(raw) };
            scope.check(&path, Worktrees::Exempt).unwrap_or(class)
        }
        "bash" => match text(&["command"]) {
            Some(command) => scope.bash(class, command, home, shell),
            None => class,
        },
        name if REVIEWED.iter().any(|reviewed| tool_names::matches(reviewed, name)) => ToolClass::Other,
        _ => class,
    }
}

/// 先於 hook 與 allow 規則的判定；`None` 照原流程。
pub(super) fn decision(class: &ToolClass) -> Option<Decision> {
    let refuse = |path: &Path| Decision::Deny {
        reason: format!("permission denied: auto mode: {} cannot be resolved (symbolic link loop or unreadable component)", path.display()),
    };
    Some(match class {
        ToolClass::UnresolvablePath(path)
        | ToolClass::Guarded { hit: Hit::ProtectedWrite(path) | Hit::UnknownRemoval(path), unresolvable: true } => refuse(path),
        ToolClass::Guarded { hit: Hit::CriticalRemoval(path), .. } => Decision::Prompt {
            reason: format!("removes critical path {}; allow rules cannot approve this", path.display()),
        },
        ToolClass::LinkEscape(path) => Decision::Prompt {
            reason: format!("{} goes through a symbolic link to a location outside the working directories or to a protected path; allow rules cannot approve this", path.display()),
        },
        ToolClass::Guarded { .. } | ToolClass::AlwaysAsk(_) => Decision::Classifier,
        _ => return None,
    })
}

/// 沒有生效的 allow 規則時的結果。
pub(super) fn unmatched(class: &ToolClass) -> Decision {
    match class {
        ToolClass::ReadOnly
        | ToolClass::ReadOnlyCommand
        | ToolClass::ReadOnlyOutsideWorkingDirs(_)
        | ToolClass::FileEdit
        | ToolClass::FsCommandInCwd => Decision::Allow,
        _ => Decision::Classifier,
    }
}

struct Scope<'a> {
    cwd: &'a Path,
    dirs: Vec<PathBuf>,
}

impl Scope<'_> {
    /// 寫入 `path` 是否經由符號連結離開工作目錄或進入受保護路徑；都不是時回 `None`。
    fn check(&self, path: &Path, worktrees: Worktrees) -> Option<ToolClass> {
        let requested = lexical_normalize(path);
        let Some(real) = resolve_path(path, self.cwd) else { return Some(ToolClass::UnresolvablePath(requested)) };
        let inside = |path: &Path| self.dirs.iter().any(|dir| path_within(path, dir));
        let leaves = (path_within(&requested, self.cwd) || inside(&requested)) && !inside(&real);
        let hides = is_protected(&real, worktrees) && !is_protected(&requested, worktrees);
        (leaves || hides).then_some(ToolClass::LinkEscape(requested))
    }

    fn bash(&self, class: ToolClass, command: &str, home: Option<&Path>, shell: ShellKind) -> ToolClass {
        let mut seen = Seen { files: false, links: Vec::new() };
        let unread = later::visit(&mut seen, command, shell, self.cwd, home);
        let written = bash_files::files(shell, command, self.cwd, home).into_iter().filter(|f| f.usage.obeys_edit()).map(|f| f.path);
        let found: Vec<ToolClass> = written.chain(seen.links).filter_map(|path| self.check(&path, Worktrees::Containing(self.cwd))).collect();
        let refused = found.iter().find(|class| matches!(class, ToolClass::UnresolvablePath(_)));
        if let Some(found) = refused.or(found.first()) {
            return found.clone();
        }
        match class {
            ToolClass::FsCommandInCwd if runs_directly(command) => ToolClass::FsCommandInCwd,
            ToolClass::FsCommandInCwd => ToolClass::Other,
            ToolClass::Other if seen.files || unread.command || unread.removal.is_some() => ToolClass::FsCommandOutside,
            class => class,
        }
    }
}

/// 工作目錄內不必核准的檔案指令（FR-289-05 e）；`command` 已確定是單一指令，路徑都在工作目錄內。
fn runs_directly(command: &str) -> bool {
    let Ok(words) = split_words(command) else { return false };
    let Some((name, args)) = words.split_first() else { return false };
    let wild = words.iter().flat_map(|w| &w.segments).any(|s| s.quote == Quote::None && s.text.contains(['*', '?', '[']));
    let args: Vec<String> = args.iter().map(Word::text).collect();
    let mut options = args.iter().take_while(|a| *a != "--").filter(|a| a.len() > 1 && a.starts_with('-'));
    // 長選項可縮寫；`--r…`、`--a…` 可能是 `--recursive`、`--archive`
    let recursive = |a: &String| match a.strip_prefix("--") {
        Some(long) => long.starts_with(['r', 'a']),
        None => a.contains(['r', 'R', 'a']),
    };
    !wild
        && match name.text().as_str() {
            "mkdir" | "rm" | "rmdir" | "sed" => true,
            "touch" => options.next().is_none(),
            "cp" => !options.any(recursive),
            _ => false,
        }
}

/// 命令中的檔案指令。
struct Seen {
    /// 有檔案指令，或有看不到內容的命令。
    files: bool,
    /// `ln` 建立連結的位置；`bash_files` 不列出符號連結。
    links: Vec<PathBuf>,
}

impl Visitor for Seen {
    fn redirects(&mut self, _: &Simple, _: &State) {}

    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        self.files |= fs_command::is_listed(name);
        let dest = if name == "ln" { copy_operands(name, args).map(|copy| copy.dest) } else { None };
        if let Some(dest) = dest.filter(|dest| !dest.is_unknown() && !dest.is_wild()) {
            let places = state.places(chdir).into_iter().flatten();
            self.links.extend(places.map(|dir| dir.logical.join(dest.text())));
        }
    }

    fn opaque(&mut self, _: &Simple) {
        self.files = true;
    }

    fn unread(&mut self, _: &str, _: Option<&str>) {
        self.files = true;
    }
}

#[cfg(all(test, unix))]
mod tests;
