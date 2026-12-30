//! 重新導向的寫入目標（FR-153-31）。Bash 的 allow 規則不核准寫入的檔案，另依檔案編輯判定。

use std::path::{Component, Path, PathBuf};

use super::short;
use crate::bash_script::ShellWord;
use crate::path_rules::{self, AccessKind, FileAccess, Roots};
use crate::permission::protected::names::{is_protected, Worktrees};
use crate::permission::resolve::resolve_path;
use crate::permission::scope::within_writable_directories;
use crate::permission_rules::{parse_rule_parts, RuleDecision};
use crate::settings::PermissionsSettings;
use crate::tool_names;

/// 判定寫入目標與 `cd` 需要的環境。
#[derive(Debug, Clone, Copy)]
pub struct Place<'a> {
    pub permissions: &'a PermissionsSettings,
    pub cwd: &'a Path,
    pub roots: &'a Roots,
    /// acceptEdits 模式：工作目錄內的寫入不需規則。
    pub accept_edits: bool,
}

/// 判定寫入目標用的規則：只寫入的目標只比對 `Edit(路徑)`，不看 `Read`（REQ-298 FR-298-10、AC-298-53）。
/// 檔案工具的 deny `Read(路徑)` 會擋寫入，所以要先去掉；同時涵蓋 Edit 的 `*` 仍要保留。
pub(super) fn edit_rules(permissions: &PermissionsSettings) -> PermissionsSettings {
    let list = |rules: &[String]| {
        let only_read = |tool: &str| tool_names::matches(tool, "read") && !tool_names::matches(tool, "edit");
        rules.iter().filter(|r| !parse_rule_parts(r).is_some_and(|(tool, _)| only_read(&tool))).cloned().collect()
    };
    let (allow, ask, deny) = (list(&permissions.allow), list(&permissions.ask), list(&permissions.deny));
    PermissionsSettings { allow, ask, deny, sources: permissions.sources.clone(), ..Default::default() }
}

/// acceptEdits 可直接編輯：在工作目錄內，而且要求的路徑與實際路徑都不受保護。
fn is_editable(path: &Path, cwd: &Path) -> bool {
    let open = |p: &Path| !is_protected(p, Worktrees::Exempt);
    within_writable_directories(path, cwd) && open(path) && resolve_path(path, cwd).is_some_and(|actual| open(&actual))
}

/// 路徑含變數、萬用字元、大括號或 `~`，或是空的。
pub(super) fn is_uncertain(target: &ShellWord) -> bool {
    let special = |c: char| target.0.iter().any(|t| t.bare && t.c == c);
    let text = target.text();
    target.is_unknown() || target.is_wild() || special('{') || (text.starts_with('~') && special('~')) || text.is_empty()
}

/// 絕對路徑；連結之後的 `..` 使 shell 與字面處理的結果不同時回 `None`。
pub(super) fn resolved(text: &str, place: &Place) -> Option<PathBuf> {
    let path = path_rules::normalize::absolute(&place.cwd.join(text).to_string_lossy(), place.cwd, None);
    let climbs = Path::new(text).components().any(|c| c == Component::ParentDir);
    let differs = climbs && resolve_path(Path::new(text), place.cwd) != resolve_path(&path, place.cwd);
    (!differs).then_some(path)
}

/// 寫入 `target` 是否已核准；`moved` 表示同一個命令先執行過 `cd`。
pub(super) fn approve(target: &ShellWord, moved: bool, place: Option<&Place>) -> Result<(), String> {
    let text = target.text();
    if text == "/dev/null" {
        return Ok(());
    }
    if is_uncertain(target) {
        return Err("寫入的檔案含變數、萬用字元或 `~`，無法事先判定，allow 規則不放行".to_string());
    }
    if moved {
        return Err(format!("同一個命令先執行了 `cd`，寫入「{}」不能由 allow 規則放行", short(&text)));
    }
    let needed = || format!("寫入「{}」另需核准；可加上 Edit 的 allow 規則", short(&text));
    let place = place.ok_or_else(needed)?;
    let path = resolved(&text, place).ok_or_else(needed)?;
    let access = FileAccess { kind: AccessKind::Write, raw: &text, path: &path };
    match path_rules::evaluate(place.permissions, "Edit", &access, place.roots) {
        RuleDecision::Allow(_) => Ok(()),
        RuleDecision::Unmatched if place.accept_edits && is_editable(&path, place.cwd) => Ok(()),
        RuleDecision::Unmatched | RuleDecision::Ask(_) | RuleDecision::Deny(_) => Err(needed()),
    }
}
