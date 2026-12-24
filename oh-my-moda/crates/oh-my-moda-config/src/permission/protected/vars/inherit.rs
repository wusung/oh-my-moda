//! 內嵌腳本看得到的變數（D-194）：確定匯出的、寫在命令前面的，以及後面的引數。

use std::rc::Rc;

use super::{is_assignment, Vars};
use crate::bash_script::{ShellWord, UNKNOWN};

/// 啟動內層 shell 的命令對環境變數的影響。
#[derive(Default, Clone)]
pub(in crate::permission) struct Environment {
    /// 命令前面與 `env`、`sudo` 之後的 `NAME=value`。
    pub assigned: Vec<ShellWord>,
    /// `env -i`、`env -u`、`sudo`：可能清除匯出的變數。
    pub cleared: bool,
}

impl Vars {
    /// [`Self::inherited`] 會帶進內層的名稱與值的總長度，不含引數。
    pub fn inherited_len(&self, env: &Environment) -> usize {
        let known = self.exported_values().map(|(name, value)| name.len() + value.len());
        known.sum::<usize>() + env.assigned.iter().map(|w| w.0.len()).sum::<usize>()
    }

    /// 內層 shell 開始時的變數。不確定是否匯出的視為未知。
    pub fn inherited(&self, env: &Environment, args: Vec<ShellWord>) -> Vars {
        let mut inner = Vars {
            printed: self.printed.intersection(&self.maybe_exported).cloned().collect(),
            reset: self.reset.iter().filter(|n| *n == "HOME").cloned().collect(),
            maybe_reset: self.maybe_reset.iter().filter(|n| *n == "HOME").cloned().collect(),
            known: self.exported_values().filter(|_| !self.splits).map(|(n, v)| (n.clone(), v.clone())).collect(),
            ..Vars::default()
        };
        if env.cleared {
            inner.known.clear();
            inner.maybe_reset.insert("HOME".to_string());
        }
        // 環境變數在內層仍是匯出的，更內層也看得到
        inner.exported.extend(inner.known.keys().cloned());
        inner.maybe_exported.extend(inner.printed.iter().chain(inner.known.keys()).cloned().collect::<Vec<_>>());
        for word in &env.assigned {
            let name = word.text().split(['=', '+', '[']).next().unwrap_or_default().to_string();
            if is_assignment(word) {
                inner.assign_word(word, true, false);
            } else {
                inner.assign(name.clone(), false, true);
            }
            inner.exported.insert(name.clone());
            inner.maybe_exported.insert(name);
        }
        // shell 啟動時重新設定 PWD，也不採用環境中的 IFS
        inner.reset.remove("PWD");
        inner.maybe_reset.remove("PWD");
        inner.splits = false;
        inner.set_arguments(args);
        inner
    }

    /// 確定匯出、而且知道內容的變數。通常只有少數，不必看過全部變數。
    fn exported_values(&self) -> impl Iterator<Item = (&String, &Rc<str>)> {
        self.exported.iter().filter_map(|name| self.known.get_key_value(name))
    }

    /// `args` 依序是 `$0`、`$1`…。未加引號的展開與萬用字元可能變成零個或多個，之後的位置就不確定。
    fn set_arguments(&mut self, args: Vec<ShellWord>) {
        let certain = |w: &&ShellWord| !w.is_wild() && !w.0.iter().any(|c| c.bare && c.c == UNKNOWN);
        let fixed = args.iter().take_while(certain).count();
        let mut args = args.into_iter().map(Rc::new);
        let mut fixed = args.by_ref().take(fixed);
        self.zero = fixed.next();
        self.args = fixed.map(Some).collect();
        self.extra.clear();
        self.add_extra(args);
    }

    /// `export`、`declare -x`；`certain` 時確定匯出。
    pub(super) fn export(&mut self, args: &[ShellWord], certain: bool) {
        for word in args {
            let name = word.text().split(['=', '+', '[']).next().unwrap_or_default().to_string();
            if certain {
                self.exported.insert(name.clone());
            } else if args.iter().any(|a| a.text().starts_with('-')) {
                self.exported.remove(&name); // `export -n`
            }
            self.maybe_exported.insert(name);
        }
    }
}
