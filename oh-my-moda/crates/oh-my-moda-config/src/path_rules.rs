//! D-148／REQ-298：檔案路徑的權限規則。`Read(路徑)`、`Edit(路徑)` 比對實際檔案，不是模型寫的字串。
//!
//! deny、ask、allow 與所有檔案工具共用這一份：
//! - `parse`：規則文字 → 規則形式；`normalize`：路徑與起點；`matcher`：gitignore 比對。
//! - `sources`：每條規則來自哪個設定檔；`uses`：依來源決定起點與 `!` 例外（FR-298-08、09、12）。
//! - `links`：符號連結——要求的路徑與實際路徑都要比對（FR-298-07）。
//! - `legacy`：改版前的字串比對，只給 deny、ask 使用（FR-298-06）。
//! - `restrictions`：一次判定多個檔案（Bash 命令，FR-298-10）。
//! - `advice`：啟動警告、建議寫法與規則來源。

use std::path::{Path, PathBuf};

use crate::permission::protected::names::{is_protected, Worktrees};
use crate::permission_rules::{evaluate_rules, RuleDecision, RuleList};
use crate::settings::PermissionsSettings;
use crate::tool_names;

pub mod advice;
mod globs;
mod legacy;
mod links;
mod matcher;
pub mod normalize;
mod parse;
mod restrictions;
mod sources;
mod uses;

pub use globs::Globs;
pub use links::unresolvable;
use links::{matches_split, Places};
use matcher::PathPattern;
pub use normalize::{set_session_root, Roots};
use parse::{Form, Subject};
pub use restrictions::{has_unclear_read_rule, is_read_rule, CommandUse, Restrictions};
pub use sources::RuleSources;
use uses::{Use, Uses};

/// 工具對路徑做的事。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    /// 讀單一檔案。
    Read,
    /// 在檔案或目錄下搜尋（Grep、Glob）。
    Search,
    /// 建立或修改檔案。
    Write,
}

/// 一次檔案存取：`raw` 是模型寫的路徑，`path` 是正規化後、工具實際開啟的絕對路徑。
#[derive(Debug, Clone, Copy)]
pub struct FileAccess<'a> {
    pub kind: AccessKind,
    pub raw: &'a str,
    pub path: &'a Path,
}

/// 依 deny > ask > allow 判定一次檔案存取；`tool` 為 Claude Code 工具名。
/// 路徑無法解析時由呼叫端以 `unresolvable` 拒絕；這裡的 allow 也不會生效。
pub fn evaluate(permissions: &PermissionsSettings, tool: &str, access: &FileAccess, roots: &Roots) -> RuleDecision {
    if [&permissions.deny, &permissions.ask, &permissions.allow].iter().all(|l| l.is_empty()) {
        return RuleDecision::Unmatched;
    }
    let places = Places::new(access.path, roots);
    let find = |list| {
        let uses = Uses::new(permissions, list);
        uses.rules.iter().find(|r| restricts(r, &uses, tool, access, &places)).cloned()
    };
    if let Some(r) = find(RuleList::Deny) {
        return RuleDecision::Deny(r);
    }
    if let Some(r) = find(RuleList::Ask) {
        return RuleDecision::Ask(r);
    }
    allowing_rule(&Uses::new(permissions, RuleList::Allow), tool, access, &places).map_or(RuleDecision::Unmatched, RuleDecision::Allow)
}

/// 沒有路徑可比對的呼叫（非檔案工具，或檔案工具缺路徑參數）：沿用一般規則。
pub fn evaluate_without_path(permissions: &PermissionsSettings, tool: &str, arg: Option<&str>) -> RuleDecision {
    evaluate_rules(&permissions.allow, &permissions.ask, &permissions.deny, tool, arg)
}

/// deny、ask 規則是否生效：任一位置符合即可。
fn restricts(rule: &str, uses: &Uses, tool: &str, access: &FileAccess, places: &Places) -> bool {
    let (list, form) = (uses.list, parse::parsed(rule, uses.list));
    match &*form {
        Form::Bare(name) => bare_applies(name, list, tool, access.kind),
        Form::Path { subject, .. } => {
            let hit = |u: &Use| places.any_hit(u, list, access.kind) || text_hits(u, access);
            subject_applies(*subject, list, tool, access.kind) && uses.of(rule, &form).iter().any(hit)
        }
        Form::OwnText => legacy::rule_matches_as_before(rule, tool, access),
        Form::Exception { .. } | Form::Inert => false,
    }
}

/// 沿用改版前文字比對的規則是否符合（FR-298-06、12）。
fn text_hits(usage: &Use, access: &FileAccess) -> bool {
    usage.text().is_some_and(|t| legacy::text_matches(t, access))
}

/// 每個位置都有 allow 規則涵蓋時放行，不必是同一條（CC C31）；回傳涵蓋要求路徑的那一條。
fn allowing_rule(uses: &Uses, tool: &str, access: &FileAccess, places: &Places) -> Option<String> {
    if !places.resolved {
        return None;
    }
    let mut covering = places.paths.iter().map(|p| uses.rules.iter().find(|r| covers(r, uses, tool, access, p, places)));
    let first = covering.next()??;
    covering.all(|r| r.is_some()).then(|| first.clone())
}

/// allow 規則是否涵蓋 `path`（`places` 中的一個位置）。
fn covers(rule: &str, uses: &Uses, tool: &str, access: &FileAccess, path: &Path, places: &Places) -> bool {
    let form = parse::parsed(rule, RuleList::Allow);
    let applies = match &*form {
        Form::Bare(name) => return bare_applies(name, RuleList::Allow, tool, access.kind) && !leads_to_protected(access, path),
        Form::Path { subject, .. } => {
            let names = matcher::names(path);
            let hit = |u: &Use| u.hits(&names, &places.roots, RuleList::Allow, access.kind);
            subject_applies(*subject, RuleList::Allow, tool, access.kind) && uses.of(rule, &form).iter().any(hit)
        }
        _ => false,
    };
    applies && !newly_allows_protected(rule, tool, access, path)
}

/// 帶路徑的規則適用檔案工具的哪些存取（FR-298-03）。Bash 命令另依 `CommandUse`。
fn subject_applies(subject: Subject, list: RuleList, tool: &str, kind: AccessKind) -> bool {
    match (subject, kind) {
        (Subject::Edit, AccessKind::Write) => true,
        (Subject::Edit, _) => false,
        // deny `Read(路徑)` 也擋寫入，但不含 NotebookEdit（CC C21）。
        (Subject::Read, AccessKind::Write) => list == RuleList::Deny && !tool.eq_ignore_ascii_case("notebookedit"),
        (Subject::Read, _) => true,
    }
}

/// 只寫工具名的規則（FR-298-04、CC C24）。
fn bare_applies(name: &str, list: RuleList, tool: &str, kind: AccessKind) -> bool {
    if tool_names::matches(name, tool) {
        return true;
    }
    if list == RuleList::Allow {
        return false; // allow `Read`／`Edit`／`Write` 不放行其他工具
    }
    // deny `Read` 也擋寫入，但不含 NotebookEdit。
    tool_names::matches(name, "read")
        && kind == AccessKind::Write
        && list == RuleList::Deny
        && !tool.eq_ignore_ascii_case("notebookedit")
}

/// 受保護路徑只有在改版前就會放行時才由 allow 放行，不因新比對變寬（NFR-298-02、AC-298-21）。
/// 只由 `covers`（allow 清單）呼叫；deny、ask 走 `restricts`，不受影響。`path` 是要求的路徑或實際路徑。
fn newly_allows_protected(rule: &str, tool: &str, access: &FileAccess, path: &Path) -> bool {
    access.kind == AccessKind::Write
        && is_protected(path, Worktrees::Exempt)
        && (leads_to_protected(access, path) || !legacy::rule_matches_as_before(rule, tool, access))
}

/// 要求的路徑看不出是受保護路徑，實際卻經連結指向它：任何 allow 都不放行。
fn leads_to_protected(access: &FileAccess, path: &Path) -> bool {
    let protected = |p: &Path| is_protected(p, Worktrees::Exempt);
    access.kind == AccessKind::Write && protected(path) && !protected(access.path)
}

/// 搜尋與列出時要略過的檔案：命中 deny `Read(路徑)` 者。規則與起點只準備一次，逐檔比對。
#[derive(Debug, Default)]
pub struct HiddenPaths {
    /// （規則, 它經過連結後的實際位置）。
    rules: Vec<(Use, Vec<PathPattern>)>,
    start: PathBuf,
    roots: Vec<Roots>,
    dirs: links::DirCache,
}

impl HiddenPaths {
    pub fn new(permissions: &PermissionsSettings, roots: &Roots) -> Self {
        let uses = Uses::new(permissions, RuleList::Deny);
        let reads = uses.rules.iter().map(|r| (r, parse::parsed(r, RuleList::Deny)));
        let reads = reads.filter(|(_, form)| matches!(**form, Form::Path { subject: Subject::Read, .. }));
        let rules: Vec<Use> = reads.flat_map(|(r, form)| uses.of(r, &form)).collect();
        if rules.is_empty() {
            return Self::default(); // 沒有規則時不解析任何路徑
        }
        let views = roots.views();
        let dirs = links::DirCache::default();
        let with_moved = |u: Use| {
            let moved = u.moved(&views, &dirs, |_| true);
            (u, moved)
        };
        let rules = rules.into_iter().map(with_moved).collect();
        Self { rules, start: roots.start.clone(), roots: views, dirs }
    }

    /// `path`（絕對路徑）不得出現在結果中。呼叫端必須在開啟檔案之前檢查。
    /// 連結迴圈等無法解析的項目也略過，不讓整次搜尋失敗。
    pub fn hides(&self, path: &Path) -> bool {
        if self.rules.is_empty() {
            return false;
        }
        let asked = normalize::absolute(&path.to_string_lossy(), &self.start, None);
        let raw = asked.to_string_lossy();
        let access = FileAccess { kind: AccessKind::Read, raw: &raw, path: &asked };
        if self.hit(&asked) || self.rules.iter().any(|(u, _)| text_hits(u, &access)) {
            return true;
        }
        // 解析原本的 `path`：先去掉 `..` 會略過它前面的連結。
        self.dirs.real(&self.start.join(path)).is_none_or(|actual| actual != asked && self.hit(&actual))
    }

    fn hit(&self, path: &Path) -> bool {
        let names = matcher::names(path);
        let moved_hit = |p: &PathPattern| matches_split(p, &names, &self.roots, RuleList::Deny, AccessKind::Read);
        let hit = |u: &Use| u.hits(&names, &self.roots, RuleList::Deny, AccessKind::Read);
        self.rules.iter().any(|(u, moved)| hit(u) || moved.iter().any(moved_hit))
    }
}

#[cfg(test)]
mod tests;
