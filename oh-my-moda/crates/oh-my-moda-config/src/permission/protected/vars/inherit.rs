//! 內嵌腳本看得到的變數（D-194）：確定匯出的、寫在命令前面的，以及後面的引數。

use std::rc::Rc;

use super::{is_assignment, Vars};
use crate::bash_script::{ShellWord, UNKNOWN};
use crate::permission_rules::bash::variants::is_name;

/// 啟動內層 shell 的命令對環境變數的影響。
#[derive(Default, Clone)]
pub(in crate::permission) struct Environment {
    /// 寫在清除環境的指令之前的 `NAME=value`；可能已被清除，也可能還在。
    before: Vec<ShellWord>,
    /// 之後（或沒有清除時）的 `NAME=value`，內層一定看得到。
    pub assigned: Vec<ShellWord>,
    /// `env -i`、`env -u`、`exec -c`、`sudo`：可能清除匯出的變數。
    cleared: bool,
}

impl Environment {
    pub fn new(assigned: &[ShellWord]) -> Self {
        Environment { assigned: assigned.to_vec(), ..Environment::default() }
    }

    /// 執行到可能清除環境的指令。
    pub fn clear(&mut self) {
        self.before.append(&mut self.assigned);
        self.cleared = true;
    }

    /// 是否與外層的環境相同。
    pub fn is_unchanged(&self) -> bool {
        self.assigned.is_empty() && !self.cleared
    }

    /// 先套用 `self`，再套用 `next`。
    pub fn followed_by(&self, next: Environment) -> Environment {
        let mut all = self.clone();
        if next.cleared {
            all.clear();
            all.before.extend(next.before);
        }
        all.assigned.extend(next.assigned);
        all
    }
}

impl Vars {
    /// [`Self::inherited`] 會帶進內層的名稱與值的總長度，不含引數。
    pub fn inherited_len(&self, env: &Environment) -> usize {
        let known = self.exported_values().map(|(name, value)| name.len() + value.len());
        let possible = self.possible.iter().map(|(name, value)| name.len() + value.len());
        known.chain(possible).sum::<usize>() + env.before.iter().chain(&env.assigned).map(|w| w.0.len()).sum::<usize>()
    }

    /// 內層 shell 開始時的變數。不確定是否匯出的視為未知。
    pub fn inherited(&self, env: &Environment, args: Vec<ShellWord>) -> Vars {
        let mut inner = Vars {
            printed: self.printed.intersection(&self.maybe_exported).cloned().collect(),
            reset: self.reset.iter().filter(|n| *n == "HOME").cloned().collect(),
            maybe_reset: self.maybe_reset.iter().filter(|n| *n == "HOME").cloned().collect(),
            known: self.exported_values().filter(|_| !self.splits).map(|(n, v)| (n.clone(), v.clone())).collect(),
            possible: self.possible.iter().filter(|(n, _)| self.maybe_exported.contains(*n)).map(|(n, v)| (n.clone(), v.clone())).collect(),
            ..Vars::default()
        };
        // 環境變數在內層仍是匯出的，更內層也看得到
        inner.exported.extend(inner.known.keys().cloned());
        inner.maybe_exported.extend(inner.printed.iter().chain(inner.known.keys()).chain(inner.possible.keys()).cloned().collect::<Vec<_>>());
        inner.set_environment(&env.before);
        if env.cleared {
            // 之前的設定可能已被清除，也可能還在（`sudo -E`），兩種都要判定
            inner.exported.clear();
            inner.possible.extend(std::mem::take(&mut inner.known));
            inner.reset.clear();
            inner.maybe_reset.insert("HOME".to_string());
        }
        inner.set_environment(&env.assigned);
        // shell 啟動時重新設定 PWD，也不採用環境中的 IFS
        inner.reset.remove("PWD");
        inner.maybe_reset.remove("PWD");
        inner.splits = false;
        inner.set_arguments(args);
        inner
    }

    /// 依序套用環境變數的設定；這些變數都是匯出的。
    fn set_environment(&mut self, words: &[ShellWord]) {
        for word in words {
            let name = word.text().split(['=', '+', '[']).next().unwrap_or_default().to_string();
            // `env`、`sudo` 的 `NAME=value` 可以整個加引號
            if is_assignment(word) || is_name(&name) && word.0.get(name.len()).is_some_and(|c| c.c == '=') {
                self.assign_word(word, true, false);
            } else {
                self.assign(name.clone(), false, true);
            }
            self.exported.insert(name.clone());
            self.maybe_exported.insert(name);
        }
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
        let zero = fixed.next();
        self.args = fixed.map(Some).collect();
        self.extra.clear();
        // `xargs sh -c '…'`：`$0` 也可能是看不出內容的引數
        let mut args = args.peekable();
        self.zero = zero.or_else(|| args.peek().cloned());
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
