//! 刪除目標含變數或命令替換時，哪些寫法仍是關鍵路徑（REQ-289 FR-289-05 f-1）。

use std::path::Path;

use super::check::Checker;
use super::expand::{braces, MAX_ADDED};
use crate::bash_script::{Ch, Form, ShellWord, Source, UNKNOWN};

/// `/` 下第一層的常見名稱（f-1 所列，CC 實測會判為關鍵路徑者）；不分 ASCII 大小寫。
const TOP_LEVEL: [&str; 30] = [
    "applications", "bin", "boot", "cores", "dev", "etc", "home", "lib", "lib32", "lib64", "library", "lost+found", "media", "mnt",
    "nix", "opt", "private", "proc", "root", "run", "sbin", "snap", "srv", "sys", "system", "tmp", "users", "usr", "var", "volumes",
];

fn is_variable(ch: &Ch) -> bool {
    matches!(ch.source, Some(Source::Variable { .. }))
}

fn is_command(ch: &Ch) -> bool {
    matches!(ch.source, Some(Source::Command { .. }))
}

fn trim_end(chars: &[Ch], drop: impl Fn(&Ch) -> bool) -> &[Ch] {
    &chars[..chars.iter().rposition(|c| !drop(c)).map_or(0, |i| i + 1)]
}

impl Checker<'_> {
    /// `word` 含展開；回傳是否仍可確定為關鍵路徑。`dir` 為命令執行時的目錄。
    pub(super) fn is_critical_unknown(&self, word: &ShellWord, dir: &Path, recursive: bool) -> bool {
        // 不是變數或命令替換，但看不出內容：`~user`、`$'…'`、`{a..z}`、改過的 HOME
        if word.0.iter().any(|c| c.c == UNKNOWN && c.source.is_none()) {
            return true;
        }
        if recursive && word.0.iter().all(is_command) {
            return true;
        }
        let Some(word) = self.with_printed_dirs(word) else { return true };
        // 結尾的命令替換以結果為空來判定：`~/$(cmd)`
        let rest = ShellWord(trim_end(&word.0, is_command).to_vec());
        if rest.0.is_empty() {
            return false;
        }
        if rest.is_unknown() { reaches_root_when_empty(&rest.0) } else { self.critical_word(&rest, Some(dir), recursive).is_some() }
    }

    /// 列印目錄的命令替換以 cwd 代入；cwd 及其上層都是關鍵路徑。太長時回 `None`。
    fn with_printed_dirs(&self, word: &ShellWord) -> Option<ShellWord> {
        let cwd: Vec<Ch> = self.cwd.to_string_lossy().chars().map(|c| Ch::new(c, false)).collect();
        let printed = Some(Source::Command { prints_dir: true });
        let count = word.0.iter().filter(|c| c.source == printed).count();
        if count.saturating_mul(cwd.len()) > MAX_ADDED {
            return None;
        }
        Some(ShellWord(word.0.iter().flat_map(|c| if c.source == printed { cwd.clone() } else { vec![c.clone()] }).collect()))
    }
}

/// 每個展開都有 `:?` 保護；變數是空的時 shell 會停止執行。
fn is_guarded(word: &[Ch]) -> bool {
    let guarded = |c: &Ch| matches!(c.source, Some(Source::Variable { form: Form::Guarded, .. }));
    word.iter().filter(|c| c.c == UNKNOWN).all(guarded)
}

/// 只有變數與 `/`，而且以變數開頭；變數都是空的時就是根目錄。
fn is_only_variables(head: &[Ch]) -> bool {
    head.first().is_some_and(is_variable) && head.iter().all(|c| is_variable(c) || c.c == '/')
}

/// `$D/{a,b}`：變數後直接接大括號而結束。`word` 尚未展開大括號。
pub(super) fn lists_below_variable(word: &ShellWord) -> bool {
    let Some(open) = word.0.iter().position(|c| *c == Ch::new('{', true)) else { return false };
    let head = &word.0[..open];
    if !head.last().is_some_and(|c| c.c == '/') || !is_only_variables(head) || is_guarded(&word.0) {
        return false;
    }
    let words = braces(word);
    words.len() > 1 && words.iter().any(|w| w.0.iter().skip(open).all(|c| c.c != '/'))
}

/// 變數後直接接 `/`、`/*` 而結束，或只有變數再接第一層名稱（`$D/usr`）、萬用字元開頭的樣式
/// （`$D/*.log`）、另一個變數（`$A/$B`）。每個展開都有 `:?` 保護時不算。
fn reaches_root_when_empty(word: &[Ch]) -> bool {
    if is_guarded(word) {
        return false;
    }
    let slash = |c: &Ch| c.c == '/';
    let before_glob = trim_end(word, |c| c.bare && c.c == '*');
    let parent = trim_end(before_glob, slash);
    if parent.len() < before_glob.len() && parent.last().is_some_and(is_variable) {
        return true;
    }
    let path = trim_end(word, slash);
    let Some(at) = path.iter().rposition(slash) else { return false };
    let last = &path[at + 1..];
    let name: String = last.iter().map(|c| c.c.to_ascii_lowercase()).collect();
    let pattern = last.first().is_some_and(|c| c.bare && matches!(c.c, '*' | '?' | '['));
    is_only_variables(&path[..at]) && (pattern || last.iter().all(is_variable) || TOP_LEVEL.contains(&name.as_str()))
}
