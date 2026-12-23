//! 追蹤命令內的變數設定，把刪除目標中已知的變數換成值（REQ-289 FR-289-05 f、f-1）。

use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::command::skip_assignments;
use super::wrapper::{element_name, is_assignment};
use crate::bash_script::{Ch, Form, ShellWord, Source};

#[derive(Clone, Default)]
pub(in crate::permission) struct Vars {
    /// 可能是由列印目錄的命令替換或 `$PWD` 設定的變數。
    printed: HashSet<String>,
    /// 確定重新設定過的變數；`HOME`、`PWD` 不再是原本的值。
    reset: HashSet<String>,
    /// 確定設為固定文字的變數，不會是空的；看不懂的命令之後就清除。
    known: HashMap<String, String>,
    /// 改過 `IFS`：未加引號的變數可能被切開，不再採用 `known`。
    splits: bool,
    /// 確定有值的位置參數個數。
    args: usize,
}

/// 可能改變變數、但看不出改了什麼的內建指令。
const OPAQUE: [&str; 19] = [
    ".", "builtin", "command", "coproc", "declare", "eval", "getopts", "let", "local", "mapfile", "printf", "read", "readarray", "readonly",
    "source", "time", "trap", "typeset", "unset",
];

/// shell 自行維護的變數，設定後的值不一定是所設的內容。
fn is_special(name: &str) -> bool {
    matches!(name, "HOME" | "PWD" | "OLDPWD" | "_" | "DIRSTACK" | "FUNCNAME" | "GROUPS") || name.starts_with("BASH")
}

/// 沒有展開、萬用字元、空白等特殊內容的固定文字。
fn plain_text(value: &[Ch]) -> Option<String> {
    let plain = |c: &Ch| c.c.is_alphanumeric() || matches!(c.c, '/' | '.' | '_' | '-');
    (!value.is_empty() && value.iter().all(plain)).then(|| value.iter().map(|c| c.c).collect())
}

impl Vars {
    /// 記錄一個簡單命令的設定。`certain` 表示一定會執行，而且影響後面的命令。
    pub fn observe(&mut self, words: &[ShellWord], certain: bool) {
        let rest = skip_assignments(words);
        if let Some(name) = rest.first() {
            if plain_text(&name.0).is_none_or(|name| OPAQUE.contains(&name.as_str())) {
                self.forget_values();
            }
        }
        let options = rest.iter().skip(1).any(|w| w.text().starts_with('-'));
        let assigned = match rest.split_first().map(|(name, args)| (name.text(), args)) {
            None => words,
            Some((name, args)) => match name.as_str() {
                "export" | "declare" | "typeset" | "local" | "readonly" => args,
                "unset" => return args.iter().for_each(|a| self.assign(a.text(), false, certain)),
                "set" => return self.set(args, certain),
                "shift" => return self.clear_args(),
                // 指令前的設定不影響同一個指令的引數
                _ => return,
            },
        };
        for word in assigned.iter().filter(|w| is_assignment(w)) {
            // `a[0]=x` 也會改變 `$a`
            if let Some(name) = element_name(word) {
                self.assign(name, false, certain);
                continue;
            }
            let eq = word.0.iter().position(|c| c.c == '=').unwrap_or(0);
            let name: String = word.0[..eq].iter().map(|c| c.c).collect();
            self.splits |= name.trim_end_matches('+') == "IFS";
            if let Some(name) = name.strip_suffix('+') {
                self.known.remove(name);
                continue;
            }
            let mut value = word.0[eq + 1..].iter().filter(|c| c.c != '/');
            let first = value.next().and_then(|c| c.source.as_ref());
            let printed = first.is_some_and(|s| self.is_directory(s)) && value.next().is_none();
            self.assign(name.clone(), printed, certain);
            if let Some(text) = plain_text(&word.0[eq + 1..]).filter(|_| certain && !options && !is_special(&name)) {
                self.known.insert(name, text);
            }
        }
    }

    /// 內容是目前目錄或列印出的目錄。
    fn is_directory(&self, source: &Source) -> bool {
        match source {
            Source::Command { prints_dir } => *prints_dir,
            Source::Variable { name, form } => name == "PWD" && *form != Form::Modified && !self.reset.contains(name),
        }
    }

    fn known(&self, name: &str) -> Option<&str> {
        self.known.get(name).filter(|_| !self.splits).map(String::as_str)
    }

    pub fn forget_values(&mut self) {
        self.known.clear();
    }

    /// 無法得知是目前還是 `other` 的狀態時，只保留兩者都成立的內容。
    pub fn weaken(&mut self, other: &Vars) {
        self.known.retain(|name, value| other.known.get(name) == Some(value));
        self.reset.retain(|name| other.reset.contains(name));
        self.printed.extend(other.printed.iter().cloned());
        self.splits |= other.splits;
        self.args = self.args.min(other.args);
    }

    /// 是否使用了確定設為固定文字的變數。
    pub fn has_known_value(&self, word: &ShellWord) -> bool {
        word.0.iter().any(|c| matches!(&c.source, Some(Source::Variable { name, form }) if *form != Form::Modified && self.known(name).is_some()))
    }

    fn assign(&mut self, name: String, printed: bool, certain: bool) {
        self.known.remove(&name);
        if certain {
            self.printed.remove(&name);
            self.reset.insert(name.clone());
        }
        if printed {
            self.printed.insert(name);
        }
    }

    /// `set -- a b`、`set a b`；只設定選項時不影響位置參數。
    fn set(&mut self, args: &[ShellWord], certain: bool) {
        let Some(at) = args.iter().position(|a| a.text() == "--" || !a.text().starts_with(['-', '+'])) else { return };
        let explicit = args[at].text() == "--";
        if !explicit && args[..at].iter().any(|a| a.text().ends_with('o')) {
            return; // `set -o pipefail`
        }
        let values = &args[at + usize::from(explicit)..];
        let count = values.iter().take_while(|w| !w.0.is_empty() && !w.is_unknown()).count();
        self.args = if certain { count } else { self.args.min(count) };
    }

    pub fn clear_args(&mut self) {
        self.args = 0;
    }

    /// 位置參數是否確定有值。
    fn is_given(&self, name: &str) -> bool {
        match name {
            "@" | "*" => self.args > 0,
            _ => name.parse::<usize>().is_ok_and(|n| n <= self.args),
        }
    }

    /// 刪除目標可能的內容。`pwd` 為目前可能的目錄，`None` 表示無法得知。
    pub fn values(&self, word: &ShellWord, home: Option<&Path>, pwd: &[Option<&Path>]) -> Vec<ShellWord> {
        let uses = |wanted: &dyn Fn(&str) -> bool| {
            word.0.iter().any(|c| matches!(&c.source, Some(Source::Variable { name, form }) if *form != Form::Modified && wanted(name)))
        };
        let places = if uses(&|name| name == "PWD") { pwd } else { &[None] };
        let mut out: Vec<_> = places.iter().map(|pwd| self.replace(word, home, *pwd)).collect();
        if uses(&|name| self.printed.contains(name)) {
            out.push(ShellWord(word.0.iter().map(|c| self.as_printed(c)).collect()));
        }
        out
    }

    fn replace(&self, word: &ShellWord, home: Option<&Path>, pwd: Option<&Path>) -> ShellWord {
        let mut out = Vec::new();
        for ch in &word.0 {
            let value = match &ch.source {
                Some(Source::Variable { name, form }) if *form != Form::Modified => match name.as_str() {
                    name if self.known(name).is_some() => self.known(name),
                    name if self.reset.contains(name) || self.printed.contains(name) => None,
                    "HOME" => home.and_then(Path::to_str),
                    "PWD" => pwd.and_then(Path::to_str),
                    name if self.is_given(name) => {
                        // 有值的位置參數不會是空的，等同 `:?` 保護
                        let source = Source::Variable { name: name.to_string(), form: Form::Guarded };
                        out.push(Ch { source: Some(source), ..ch.clone() });
                        continue;
                    }
                    _ => None,
                },
                _ => None,
            };
            match value {
                Some(text) => out.extend(text.chars().map(|c| Ch::new(c, false))),
                None => out.push(ch.clone()),
            }
        }
        ShellWord(out)
    }

    fn as_printed(&self, ch: &Ch) -> Ch {
        match &ch.source {
            Some(Source::Variable { name, form }) if *form != Form::Modified && self.printed.contains(name) => {
                Ch { source: Some(Source::Command { prints_dir: true }), ..ch.clone() }
            }
            _ => ch.clone(),
        }
    }
}
