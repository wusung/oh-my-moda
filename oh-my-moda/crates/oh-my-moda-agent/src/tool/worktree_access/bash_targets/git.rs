//! Bash 中的 git 指向哪個庫（REQ-189 FR-189-25，D-275），以及同一條命令內的變數值。
//!
//! [`GitEnv`] 依序記錄 `cd`、`pushd`、固定值變數與 `export`；[`GitEnv::targets`] 由此算出 git 命令指向的庫，
//! 標為 `git: true`，使進入的會話連主工作樹都拒絕。無法確定時，唯讀的 git 不產生目標，
//! 會寫入的 git 回傳 [`Target::Dynamic`]，由呼叫端 fail-closed（D-289）。

use std::collections::BTreeMap;
use std::env;

use super::cwd::writes_cwd;
use super::scope::{assignment, subcommand_index};
use super::{joined, operands, Target, Word, GLOBAL_VALUE_OPTIONS};

/// git 以環境變數指定的庫位置，與命令列選項的對應。
const LOCATIONS: &[(&str, &str)] = &[("GIT_DIR", "--git-dir"), ("GIT_WORK_TREE", "--work-tree")];

/// 執行到某個命令時的 git 執行目錄與變數。
#[derive(Debug, Clone)]
pub(super) struct GitEnv {
    /// 執行目錄；空字串為原目錄，`None` 為無法確定。與 `Cwd` 不同，允許 `..`（判定時會解析成實際位置）。
    dir: Option<String>,
    /// 命令中指定過的變數；`None` 為值無法確定。
    vars: BTreeMap<String, Option<String>>,
    /// 已 export 的 [`LOCATIONS`]；`None` 為值無法確定。
    exported: BTreeMap<String, Option<String>>,
}

impl Default for GitEnv {
    fn default() -> Self {
        Self { dir: Some(String::new()), vars: BTreeMap::new(), exported: BTreeMap::new() }
    }
}

impl GitEnv {
    /// `cd D`、`pushd D`、`env -C D`：切換執行目錄。
    pub(super) fn chdir(&mut self, dir: &Word) {
        let unknown = dir.text == "-" || dir.text.starts_with('+');
        self.dir = self.expand(dir).filter(|_| !unknown).and_then(|d| join(self.dir.as_deref(), &d));
    }

    /// `cd`（無參數）：切換到 HOME。
    pub(super) fn chdir_home(&mut self) {
        self.dir = self.value("HOME");
    }

    /// `popd`、無參數的 `pushd`：目錄無法確定。
    pub(super) fn chdir_unknown(&mut self) {
        self.dir = None;
    }

    /// 目前的執行目錄；包裝命令（`env -C`）結束後以 [`Self::restore_dir`] 還原。
    pub(super) fn dir(&self) -> Option<String> {
        self.dir.clone()
    }

    pub(super) fn restore_dir(&mut self, dir: Option<String>) {
        self.dir = dir;
    }

    /// 整段只有 `D=值`。已 export 的變數同時更新。
    pub(super) fn assign(&mut self, words: &[Word]) {
        for (name, value) in words.iter().filter_map(assignment) {
            let value = self.expand(&value);
            if let Some(exported) = self.exported.get_mut(name) {
                exported.clone_from(&value);
            }
            self.vars.insert(name.to_string(), value);
        }
    }

    /// 會改變變數的 shell 內建命令：`export`、`declare`、`unset`、`read`、`for`、`D+=值`。
    pub(super) fn builtin(&mut self, name: &str, args: &[Word]) {
        match name {
            "export" | "declare" | "typeset" | "local" | "readonly" => {
                self.assign(args);
                if name == "export" {
                    self.export(args);
                }
            }
            "unset" => {
                for w in operands(args) {
                    self.vars.insert(w.text.clone(), None);
                    self.exported.remove(&w.text);
                }
            }
            "read" => operands(args).into_iter().for_each(|w| self.forget(&w.text)),
            "for" => args.iter().take(1).for_each(|w| self.forget(&w.text)),
            _ => {
                if let Some((var, _)) = name.split_once("+=") {
                    self.forget(var);
                }
            }
        }
    }

    fn export(&mut self, args: &[Word]) {
        for w in operands(args) {
            let name = w.text.split('=').next().unwrap_or_default();
            if LOCATIONS.iter().any(|(var, _)| *var == name) {
                if let Some(value) = self.vars.get(name) {
                    self.exported.insert(name.to_string(), value.clone());
                }
            }
        }
    }

    fn forget(&mut self, name: &str) {
        self.vars.insert(name.to_string(), None);
        if let Some(value) = self.exported.get_mut(name) {
            *value = None;
        }
    }

    fn value(&self, name: &str) -> Option<String> {
        match self.vars.get(name) {
            Some(value) => value.clone(),
            None if name == "HOME" => env::var("HOME").ok().filter(|home| !home.is_empty()),
            None => None,
        }
    }

    /// 展開開頭的 `~` 與所有變數；含命令替換、萬用字元或未知變數時為 `None`。
    fn expand(&self, w: &Word) -> Option<String> {
        if w.dynamic {
            return expand(&w.text, |name| self.value(name));
        }
        match w.text.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => Some(self.value("HOME")? + rest),
            Some(_) => None,
            None => Some(w.text.clone()),
        }
    }

    /// 只展開 `$HOME`、`${HOME}`，供檔案寫入目標使用（FR-189-24）；含其他變數，或命令內改過 HOME 時維持動態。
    pub(super) fn fixed(&self, w: &Word) -> Word {
        let home = |name: &str| (name == "HOME" && !self.vars.contains_key("HOME")).then(|| self.value(name)).flatten();
        match w.dynamic.then(|| expand(&w.text, home)).flatten() {
            Some(text) => Word { text, dynamic: false },
            None => w.clone(),
        }
    }

    /// git 命令指向的庫。`assigned` 為寫在命令前或 `env` 之後的變數指定。
    pub(super) fn targets(&self, args: &[Word], assigned: &[Word], out: &mut Vec<Target>) {
        let options = Options::parse(args);
        let dir = options.dirs.iter().fold(self.dir.clone(), |dir, word| {
            self.expand(word).and_then(|d| join(dir.as_deref(), &d))
        });
        let mut found = Vec::new();
        if dir.as_deref() != Some("") {
            found.push(dir.clone());
        }
        for (var, option) in LOCATIONS {
            let given = options.locations.iter().rev().find(|(name, _)| name == option).map(|(_, value)| value.clone());
            let before = || assigned.iter().rev().filter_map(assignment).find(|(name, _)| name == var).map(|(_, value)| value);
            let value = match given.or_else(before) {
                Some(word) => self.expand(&word),
                None => match self.exported.get(*var) {
                    Some(value) => value.clone(),
                    None => continue,
                },
            };
            found.push(value.and_then(|value| join(dir.as_deref(), &value)));
        }
        let unknown = found.iter().any(Option::is_none);
        out.extend(found.into_iter().flatten().map(|path| Target::Path { path, git: true }));
        if unknown && !reads_only(args) {
            out.push(Target::Dynamic(format!("git {}", joined(args))));
        }
    }
}

/// 子命令之前的位置選項。子命令之後的 `-C` 不是目錄（`git commit -C HEAD`、`git grep -C 3`）。
#[derive(Default)]
struct Options {
    dirs: Vec<Word>,
    locations: Vec<(String, Word)>,
}

impl Options {
    fn parse(args: &[Word]) -> Self {
        let mut found = Self::default();
        let mut iter = args[..subcommand_index(args).unwrap_or(args.len())].iter();
        while let Some(w) = iter.next() {
            let (name, value) = match w.text.split_once('=') {
                Some((name, value)) => (name, Some(Word { text: value.to_string(), dynamic: w.dynamic })),
                None if GLOBAL_VALUE_OPTIONS.contains(&w.text.as_str()) => (w.text.as_str(), iter.next().cloned()),
                None => continue,
            };
            let Some(value) = value else { continue };
            if name == "-C" {
                found.dirs.push(value);
            } else if LOCATIONS.iter().any(|(_, option)| *option == name) {
                found.locations.push((name.to_string(), value));
            }
        }
        found
    }
}

/// 是否為唯讀的 git 命令；沒有子命令（`git --version`）也算。
pub(super) fn reads_only(args: &[Word]) -> bool {
    let Some(i) = subcommand_index(args) else { return true };
    if !args[i].dynamic && args[i].text == "worktree" {
        return operands(&args[i + 1..]).first().is_some_and(|action| !action.dynamic && action.text == "list");
    }
    !writes_cwd("git", &args[i])
}

/// `rel` 為絕對路徑時取代 `base`；空字串不改變目錄。
fn join(base: Option<&str>, rel: &str) -> Option<String> {
    let trimmed = rel.trim_end_matches('/');
    match base {
        _ if rel.starts_with('/') => Some(if trimmed.is_empty() { "/" } else { trimmed }.to_string()),
        Some(base) if trimmed.is_empty() => Some(base.to_string()),
        Some("") => Some(trimmed.to_string()),
        Some(base) => Some(format!("{}/{trimmed}", base.trim_end_matches('/'))),
        None => None,
    }
}

/// 以 `lookup` 展開 `$D`、`${D}`；其他展開寫法、萬用字元或查不到的變數回傳 `None`。
/// 沒有 `$` 的動態字詞（例如程序替換）沒有可展開的內容，也回傳 `None`，不可當成固定值。
fn expand(text: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    if !text.contains('$') {
        return None;
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(['$', '`', '*', '?', '[', '{']) {
        out += &rest[..at];
        let tail = rest[at..].strip_prefix('$')?;
        let (name, after) = match tail.strip_prefix('{') {
            Some(inner) => inner.split_once('}')?,
            None => tail.split_at(tail.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(tail.len())),
        };
        out += &lookup(name)?;
        rest = after;
    }
    Some(out + rest)
}
