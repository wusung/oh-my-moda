//! 每條規則來自哪個設定檔（FR-298-08、09、12；SA-322）。
//!
//! 合併後的 `permissions` 只剩規則文字，但單一斜線的起點與 `!` 例外都取決於來源，所以另外保留
//! 每個來源的清單與順序。是否生效仍以合併後的清單為準：這裡有而清單沒有的規則不會放行或拒絕。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use super::normalize::{absolute, Roots};
use super::parse::{is_single_slash, slash_path};
use crate::permission_rules::RuleList;
use crate::settings::Settings;
use crate::tool_rules::split_tool_list;

/// 一條規則與它所屬的清單。
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    list: RuleList,
    rule: String,
    /// 看起來是絕對路徑（FR-298-12）；載入時判定一次，之後不變。
    suspect: bool,
}

/// 一個設定檔的一組清單，或命令列。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Source {
    /// 單一斜線的起點；`None` 為會話起始目錄。
    pub base: Option<PathBuf>,
    entries: Vec<Entry>,
}

impl Source {
    /// `list` 中有沒有 `rule`；有的話，它是不是疑似絕對路徑。
    pub(super) fn find(&self, list: RuleList, rule: &str) -> Option<bool> {
        self.entries.iter().find(|e| e.list == list && e.rule == rule).map(|e| e.suspect)
    }

    /// 同一個清單中排在 `rule` 後面的規則；`rule` 重複時以最後一次為準。
    pub(super) fn after<'a>(&'a self, list: RuleList, rule: &str) -> impl Iterator<Item = &'a str> {
        let at = self.entries.iter().rposition(|e| e.list == list && e.rule == rule).map_or(self.entries.len(), |i| i + 1);
        self.entries[at..].iter().filter(move |e| e.list == list).map(|e| e.rule.as_str())
    }
}

/// 誰寫的規則：決定「疑似絕對路徑」的判準。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Author {
    /// 專案、local、使用者層、`--settings`。
    File,
    /// managed、命令列：起點卻是 repo，repo 不得用同名目錄讓保護失效（PM 裁決 2026-12-23）。
    Operator,
}

/// 判定一條單一斜線規則（不含工具名）是否疑似絕對路徑：（路徑, 起點, 是否採較嚴的判準）。
type Judge<'a> = &'a dyn Fn(&str, &Path, bool) -> bool;

/// 所有來源；設定檔之後是命令列。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuleSources(Arc<Vec<Source>>);

impl RuleSources {
    /// 各設定檔的（層, 路徑, 該檔自己的設定）。專案層未受信任的 allow 在載入時已移除。
    pub(crate) fn from_layers<'a>(layers: impl Iterator<Item = (&'a str, &'a Path, &'a Settings)>) -> Self {
        Self::build(layers, &session_start(), &judged)
    }

    fn build<'a>(layers: impl Iterator<Item = (&'a str, &'a Path, &'a Settings)>, start: &Path, judge: Judge) -> Self {
        let mut sources = Vec::new();
        let mut managed_tools = false; // managed 的 `allowedTools` 取代其他層的
        for (layer, path, settings) in layers {
            let (base, author) = origin(layer, path);
            let mut add = |lists: &[(RuleList, &[String])]| {
                let source = source(base.clone(), author, lists, start, judge);
                sources.extend((!source.entries.is_empty()).then_some(source));
            };
            let p = &settings.permissions;
            add(&[(RuleList::Deny, &p.deny), (RuleList::Ask, &p.ask), (RuleList::Allow, &p.allow)]);
            // 頂層的 `allowedTools`、`disallowedTools` 是另外的清單，不與上面互相排除
            let tools = |list: &Option<Vec<String>>| split(list.as_deref().unwrap_or_default());
            let allowed = if managed_tools { Vec::new() } else { tools(&settings.allowed_tools) };
            add(&[(RuleList::Deny, &tools(&settings.disallowed_tools)), (RuleList::Allow, &allowed)]);
            managed_tools |= layer == "managed" && settings.allowed_tools.is_some();
        }
        Self(Arc::new(sources))
    }

    /// 加入命令列的 `--allowed-tools`、`--disallowed-tools`。
    pub(crate) fn add_command_line(&mut self, allowed: &[String], disallowed: &[String]) {
        self.add_operator(allowed, disallowed, &session_start(), &judged);
    }

    fn add_operator(&mut self, allowed: &[String], disallowed: &[String], start: &Path, judge: Judge) {
        let lists: [(RuleList, &[String]); 2] = [(RuleList::Deny, &split(disallowed)), (RuleList::Allow, &split(allowed))];
        let source = source(None, Author::Operator, &lists, start, judge);
        if !source.entries.is_empty() {
            Arc::make_mut(&mut self.0).push(source);
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &Source> {
        self.0.iter()
    }

    /// 任一來源把 `rule` 判為疑似絕對路徑時，回傳那個來源的起點。
    pub(crate) fn suspect_start(&self, list: RuleList, rule: &str) -> Option<PathBuf> {
        let source = self.iter().find(|s| s.find(list, rule) == Some(true))?;
        Some(source.base.clone().unwrap_or_else(session_start))
    }
}

/// 與 `apply_tool_rules` 相同的切分。
fn split(items: &[String]) -> Vec<String> {
    items.iter().flat_map(|s| split_tool_list(s)).collect()
}

fn source(base: Option<PathBuf>, author: Author, lists: &[(RuleList, &[String])], start: &Path, judge: Judge) -> Source {
    let from = base.as_deref().unwrap_or(start);
    let entry = |list: RuleList, rule: &String| {
        let strict = author == Author::Operator && list != RuleList::Allow;
        let suspect = slash_path(rule).is_some_and(|path| judge(&path, from, strict));
        Entry { list, rule: rule.clone(), suspect }
    };
    let entries = lists.iter().flat_map(|(list, rules)| rules.iter().map(|r| entry(*list, r))).collect();
    Source { base, entries }
}

/// 設定檔的起點（FR-298-08）。行內的 `--settings` 沒有自己的目錄，比照命令列。
fn origin(layer: &str, path: &Path) -> (Option<PathBuf>, Author) {
    match layer {
        "managed" => (None, Author::Operator),
        "custom" if crate::inline_settings::is_stored(path) => (None, Author::Operator),
        "custom" | "user" => {
            let path = absolute(&path.to_string_lossy(), &std::env::current_dir().unwrap_or_default(), None);
            (path.parent().map(Path::to_path_buf), Author::File)
        }
        _ => (None, Author::File),
    }
}

/// 設定檔 `path` 中的 `rule` 若疑似絕對路徑，回傳它的起點；與載入時的判定相同。
pub(super) fn suspect_in_file(list: RuleList, rule: &str, layer: &str, path: &Path) -> Option<PathBuf> {
    let (base, author) = origin(layer, path);
    let base = base.unwrap_or_else(session_start);
    let strict = author == Author::Operator && list != RuleList::Allow;
    judged(&slash_path(rule)?, &base, strict).then_some(base)
}

fn session_start() -> PathBuf {
    Roots::current(&std::env::current_dir().unwrap_or_default(), None).start
}

/// 判定過的規則：（路徑, 起點, 判準）→ 結果。
type Known = HashMap<(String, PathBuf, bool), bool>;
static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

/// 以實際的根目錄判定；同一行程只判定一次，之後才建立的目錄不影響結果。
fn judged(path: &str, base: &Path, strict: bool) -> bool {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (path.to_string(), base.to_path_buf(), strict);
    *known.get_or_insert_default().entry(key).or_insert_with(|| is_suspect(path, base, Path::new("/"), strict))
}

/// `rule` 是否曾在任一來源判為疑似絕對路徑；供拒絕訊息決定要不要附建議寫法。
pub(super) fn known_suspect(rule: &str) -> bool {
    let Some(path) = slash_path(rule) else { return false };
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    known.iter().flatten().any(|((p, ..), suspect)| *suspect && *p == path)
}

/// FR-298-12 的判準：比較萬用字元之前的各層，在 `root` 與 `base` 下連續存在幾層。
/// `strict` 時只要 `root` 下存在第一層就算。查詢失敗視為不存在。
fn is_suspect(path: &str, base: &Path, root: &Path, strict: bool) -> bool {
    debug_assert!(is_single_slash(path));
    let names = path.split('/').filter(|n| !n.is_empty() && *n != ".");
    let names: Vec<String> = names.map_while(|n| (!n.contains(['*', '?', '['])).then(|| n.replace('\\', ""))).collect();
    let depth = |from: &Path| {
        let mut at = from.to_path_buf();
        names.iter().take_while(|n| { at.push(n); at.exists() }).count()
    };
    let outside = depth(root);
    outside > 0 && (strict || outside > depth(base))
}

#[cfg(all(test, unix))]
mod tests;
