//! 追蹤命令內的變數設定，把刪除目標中已知的變數換成值（REQ-289 FR-289-05 f、f-1）。
//! 換成值的部分在 `replace`，傳給內嵌腳本的部分在 `inherit`。

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::command::skip_assignments;
use super::wrapper::{element_name, is_assignment};
use crate::bash_script::{Ch, Form, Heading, ShellWord, Simple, Source, UNKNOWN};

mod inherit;
mod replace;

pub(super) use inherit::Environment;
pub(super) use replace::Choice;

#[derive(Clone, Default)]
pub(in crate::permission) struct Vars {
    /// 可能是由列印目錄的命令替換或 `$PWD` 設定的變數。
    printed: HashSet<String>,
    /// 確定重新設定過的變數；`HOME`、`PWD` 不再是原本的值。
    reset: HashSet<String>,
    /// 不確定是否重新設定過的變數；`HOME`、`PWD` 的原值與未知值都要判定（D-194）。
    maybe_reset: HashSet<String>,
    /// 確定設為固定文字的變數，不會是空的；看不懂的命令之後就清除。
    known: HashMap<String, Rc<str>>,
    /// 可能是這個內容、也可能是空的或其他內容的變數：設定之後，環境可能被清除（`sudo`、`env -i`）。
    possible: HashMap<String, Rc<str>>,
    /// 確定以 `export` 匯出的變數；內嵌腳本看得到。
    exported: HashSet<String>,
    /// 可能匯出的變數。
    maybe_exported: HashSet<String>,
    /// 改過 `IFS`：未加引號的變數可能被切開，不再採用 `known`。
    splits: bool,
    /// `$0` 的內容；`None` 表示有值但看不出內容。
    zero: Option<Rc<ShellWord>>,
    /// `$1`…：確定有給的位置參數；`None` 表示有值但看不出內容。
    args: Vec<Option<Rc<ShellWord>>>,
    /// 其餘可能的位置參數，不知道是第幾個，也可能不存在。內容不重複，最多 [`MAX_EXTRA`] 個。
    extra: Vec<Rc<ShellWord>>,
}

/// 超過時改為一個看不出內容的引數（從嚴）。
const MAX_EXTRA: usize = 256;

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
    /// `cmd` 是否確定不會改變變數；多數命令都是，不必為此複製一份狀態。
    pub fn unaffected_by(cmd: &Simple) -> bool {
        let sets = |name: &str| OPAQUE.contains(&name) || matches!(name, "export" | "set" | "shift");
        !matches!(cmd.written.heading, Some(Heading::For(_) | Heading::Select(_)))
            && skip_assignments(&cmd.words).first().and_then(|name| plain_text(&name.0)).is_some_and(|name| !sets(&name))
    }

    /// 記錄一個簡單命令的設定。`certain` 表示一定會執行，而且影響後面的命令。
    pub fn observe(&mut self, cmd: &Simple, certain: bool) {
        if let Some(Heading::For(words) | Heading::Select(words)) = &cmd.written.heading {
            self.maybe_reset.extend(words.first().map(|w| w.plain.clone()));
        }
        // 重新導向可能失敗，此時設定不一定執行
        self.observe_words(&cmd.words, certain && cmd.written.redirects.is_empty());
    }

    fn observe_words(&mut self, words: &[ShellWord], certain: bool) {
        let rest = skip_assignments(words);
        if let Some(name) = rest.first() {
            if plain_text(&name.0).is_none_or(|name| OPAQUE.contains(&name.as_str())) {
                self.forget_values();
                self.maybe_reset.extend(rest[1..].iter().map(|w| w.text().split(['=', '+', '[']).next().unwrap_or_default().to_string()));
            }
        }
        let options = rest.iter().skip(1).any(|w| w.text().starts_with('-'));
        let assigned = match rest.split_first().map(|(name, args)| (name.text(), args)) {
            None => words,
            Some((name, args)) => match name.as_str() {
                "export" | "declare" | "typeset" | "local" | "readonly" => {
                    if name == "export" || options {
                        self.export(args, certain && name == "export" && !options);
                    }
                    args
                }
                "unset" => {
                    return args.iter().for_each(|a| {
                        self.exported.remove(&a.text());
                        self.assign(a.text(), false, certain);
                    })
                }
                "set" => return self.set(args, certain),
                "shift" => return self.shift_args(),
                // 指令前的設定不影響同一個指令的引數
                _ => return,
            },
        };
        assigned.iter().filter(|w| is_assignment(w)).for_each(|w| self.assign_word(w, certain, options));
    }

    /// `NAME=value`、`NAME+=value`、`NAME[i]=value`。
    fn assign_word(&mut self, word: &ShellWord, certain: bool, options: bool) {
        // `a[0]=x` 也會改變 `$a`
        if let Some(name) = element_name(word) {
            return self.assign(name, false, certain);
        }
        let eq = word.0.iter().position(|c| c.c == '=').unwrap_or(0);
        let name: String = word.0[..eq].iter().map(|c| c.c).collect();
        self.splits |= name.trim_end_matches('+') == "IFS";
        if let Some(name) = name.strip_suffix('+') {
            self.known.remove(name);
            self.maybe_reset.insert(name.to_string());
            return;
        }
        let mut value = word.0[eq + 1..].iter().filter(|c| c.c != '/');
        let first = value.next().and_then(|c| c.source.as_ref());
        let printed = first.is_some_and(|s| self.is_directory(s)) && value.next().is_none();
        self.assign(name.clone(), printed, certain);
        if let Some(text) = plain_text(&word.0[eq + 1..]).filter(|_| certain && !options && !is_special(&name)) {
            self.known.insert(name, text.into());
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
        self.known.get(name).filter(|_| !self.splits).map(|text| &**text)
    }

    pub fn forget_values(&mut self) {
        self.known.clear();
    }

    /// 無法得知是目前還是 `other` 的狀態時，只保留兩者都成立的內容。
    pub fn weaken(&mut self, other: &Vars) {
        self.known.retain(|name, value| other.known.get(name) == Some(value));
        for (name, value) in &other.possible {
            self.possible.entry(name.clone()).or_insert_with(|| value.clone());
        }
        let one_side: Vec<_> = self.reset.symmetric_difference(&other.reset).cloned().collect();
        self.maybe_reset.extend(one_side.into_iter().chain(other.maybe_reset.iter().cloned()));
        self.reset.retain(|name| other.reset.contains(name));
        self.printed.extend(other.printed.iter().cloned());
        self.exported.retain(|name| other.exported.contains(name));
        self.maybe_exported.extend(other.maybe_exported.iter().cloned());
        self.splits |= other.splits;
        self.merge_args(&other.args);
        self.add_extra(other.extra.iter().cloned());
    }

    fn assign(&mut self, name: String, printed: bool, certain: bool) {
        self.known.remove(&name);
        if certain {
            self.possible.remove(&name);
            self.printed.remove(&name);
            self.maybe_reset.remove(&name);
            self.reset.insert(name.clone());
        } else {
            self.maybe_reset.insert(name.clone());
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
        let given: Vec<_> = values.iter().take_while(|w| !w.0.is_empty() && !w.is_unknown()).cloned().map(|w| Some(Rc::new(w))).collect();
        if certain {
            self.args = given;
            self.extra.clear();
        } else {
            self.merge_args(&given);
        }
    }

    /// 不知道目前還是 `other` 的位置參數：個數取較少的，內容不同時視為看不出內容。
    fn merge_args(&mut self, other: &[Option<Rc<ShellWord>>]) {
        let all: Vec<_> = self.args.iter().chain(other).flatten().cloned().collect();
        let differs = self.args != other;
        self.args.truncate(other.len());
        for (mine, theirs) in self.args.iter_mut().zip(other) {
            if mine != theirs {
                *mine = None;
            }
        }
        if differs {
            self.add_extra(all);
        }
    }

    fn add_extra(&mut self, words: impl IntoIterator<Item = Rc<ShellWord>>) {
        for word in words {
            if !self.extra.contains(&word) {
                self.extra.push(word);
            }
            if self.extra.len() > MAX_EXTRA {
                self.extra = vec![Rc::new(ShellWord(vec![Ch::new(UNKNOWN, true)]))];
                return;
            }
        }
    }

    /// `shift` 之後不知道哪一個是 `$1`，也可能都沒有了。
    fn shift_args(&mut self) {
        let args = std::mem::take(&mut self.args);
        self.add_extra(args.into_iter().flatten());
    }

    /// 執行了看不到內容的命令：`HOME`、`PWD`、位置參數與所有的值都可能改變。
    pub fn forget(&mut self) {
        self.forget_values();
        self.maybe_reset.extend(["HOME", "PWD"].map(str::to_string));
        self.shift_args();
        self.splits = true;
    }

    pub fn clear_args(&mut self) {
        self.args.clear();
        self.extra.clear();
    }
}
