//! 子殼層範圍與命令的路徑選項（D-289）：`( … )` 結束時還原目錄；`git -C`、`git archive -o` 等選項值為寫入目標。

use super::cwd::{chdir_option, ChdirArg, Cwd};
use super::{operands, Target, Word, PATH_OPTIONS, State, RESERVED, WRAPPERS, GLOBAL_VALUE_OPTIONS};

impl State {
    /// `( … )` 子殼層：進入時保存目錄與 git 環境，結束時還原（`(cd sub); echo x > f` 的 `f` 在外層目錄）。
    /// 不成對的 `)` 視為目錄不可靠，之後的相對路徑 fail-closed。
    pub(super) fn paren(&mut self, open: bool) {
        if open {
            self.subshells.push((self.cwd.clone(), self.git_env.clone()));
        } else {
            let closed = self.subshells.pop();
            if closed.is_none() {
                self.git_env.chdir_unknown();
            }
            let (cwd, git_env) = closed.unwrap_or_else(|| (Cwd::Changed(None), self.git_env.clone()));
            self.cwd = cwd;
            self.git_env = git_env;
        }
    }

    /// `git -C dir`、`cargo --manifest-path=…` 等會改變寫入位置的選項。
    pub(super) fn push_path_options(&self, args: &[Word], out: &mut Vec<Target>) {
        let mut iter = args.iter();
        while let Some(w) = iter.next() {
            let t = w.text.as_str();
            if PATH_OPTIONS.contains(&t) {
                if let Some(v) = iter.next() {
                    out.extend(self.classify(v));
                }
            } else if let Some((opt, val)) = t.split_once('=') {
                if PATH_OPTIONS.contains(&opt) {
                    out.extend(self.classify(&Word { text: val.to_string(), dynamic: w.dynamic }));
                }
            }
        }
    }

    /// `git archive -o FILE`、`git format-patch -o DIR`、`git diff --output FILE`、`cargo install --root DIR --path DIR`：輸出選項的值是寫入目標；位置參數（revision、路徑、crate 名）不是。
    pub(super) fn push_output_option(&self, cmd: &str, args: &[Word], out: &mut Vec<Target>) {
        let Some(i) = subcommand_index(args) else {
            return;
        };
        let names: &[&str] = match (cmd, args[i].text.as_str()) {
            ("git", "archive") => &["-o", "--output"],
            ("git", "format-patch") => &["-o", "--output-directory"],
            ("git", "diff" | "log" | "show") => &["--output"],
            ("git", "bundle") => return self.push_bundle(args, i, out),
            ("cargo", "install") => &["--root", "--path"],
            _ => return,
        };
        let mut pending = false;
        for w in &args[i + 1..] {
            let t = w.text.as_str();
            if std::mem::take(&mut pending) {
                out.extend(self.classify(w));
            } else if names.contains(&t) {
                pending = true;
            } else if let Some(v) = names.iter().find_map(|n| attached_value(t, n)) {
                out.extend(self.classify(&Word { text: v.to_string(), dynamic: w.dynamic }));
            }
        }
    }
}

impl State {
    /// `git bundle create FILE REV…`：FILE 為寫入目標；`verify`、`list-heads` 等只讀動作不判定。動作為動態字詞時 fail-closed。
    fn push_bundle(&self, args: &[Word], i: usize, out: &mut Vec<Target>) {
        match operands(&args[i + 1..]).split_first() {
            Some((action, _)) if action.dynamic => out.push(Target::Dynamic(action.text.clone())),
            Some((action, rest)) if action.text == "create" => out.extend(rest.first().and_then(|w| self.classify(w))),
            _ => {}
        }
    }
}

/// 同一參數內的選項值：`--output=V`、`--output-directory=V`、`-oV`（長選項只接受 `=`）。
fn attached_value<'a>(t: &'a str, name: &str) -> Option<&'a str> {
    let rest = t.strip_prefix(name)?;
    match rest.strip_prefix('=') {
        Some(v) => Some(v),
        None if !name.starts_with("--") && !rest.is_empty() => Some(rest),
        None => None,
    }
}

/// `名稱=值` 的名稱與值；不是變數指定時為 `None`。
pub(super) fn assignment(w: &Word) -> Option<(&str, Word)> {
    let (name, value) = w.text.split_once('=')?;
    let valid = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| (name, Word { text: value.to_string(), dynamic: w.dynamic }))
}

/// 略過保留字、變數指定，以及包裝命令與其選項，回傳真正的命令與參數，以及包裝命令指定的目錄（`env -C`、`sudo -D`）與略過的變數指定。
pub(super) fn command_start(words: &[Word]) -> (&[Word], Option<Word>, Vec<Word>) {
    let mut i = 0;
    let mut wrapper: Option<&str> = None;
    let mut positionals = 0;
    let mut value_pending = false;
    let mut chdir_next = false;
    let mut chdir = None;
    let mut assigned = Vec::new();
    while let Some(w) = words.get(i) {
        let t = w.text.as_str();
        let skip = if value_pending {
            value_pending = false;
            if std::mem::take(&mut chdir_next) {
                chdir = Some(w.clone());
            }
            true
        } else if RESERVED.contains(&t) {
            true
        } else if !w.dynamic && assignment(w).is_some() {
            assigned.push(w.clone());
            true
        } else if WRAPPERS.contains(&t) {
            wrapper = Some(t);
            positionals += wrapper_positionals(t);
            true
        } else if wrapper.is_some() && t.starts_with('-') {
            match chdir_option(wrapper, t) {
                Some(ChdirArg::Attached(dir)) => chdir = Some(Word { text: dir.to_string(), dynamic: w.dynamic }),
                Some(ChdirArg::Next) => chdir_next = true,
                None => {}
            }
            value_pending = chdir_next || wrapper_value_options(wrapper).contains(&t);
            true
        } else if wrapper.is_some() && positionals > 0 {
            positionals -= 1;
            true
        } else {
            false
        };
        if !skip {
            break;
        }
        i += 1;
    }
    (&words[i..], chdir, assigned)
}

/// 包裝命令中後接值的選項；該值不是被執行的命令（`nice -n 5 rm`）。
pub(super) fn wrapper_value_options(wrapper: Option<&str>) -> &'static [&'static str] {
    match wrapper {
        Some("nice") => &["-n", "--adjustment"],
        Some("ionice") => &["-c", "--class", "-n", "--classdata"],
        Some("timeout") => &["-s", "--signal", "-k", "--kill-after"],
        Some("stdbuf") => &["-i", "-o", "-e", "--input", "--output", "--error"],
        Some("sudo") => &["-u", "-g", "-C", "-D", "-r", "-t", "-T", "-U", "--user", "--group", "--chdir", "--role", "--type"],
        Some("env") => &["-u", "--unset", "-C", "--chdir"],
        Some("exec") => &["-a"],
        Some("time") => &["-f", "--format", "-o", "--output"],
        _ => &[],
    }
}

/// 包裝命令在被執行命令之前的位置參數數量（`timeout DURATION`）。
pub(super) fn wrapper_positionals(wrapper: &str) -> usize {
    usize::from(wrapper == "timeout")
}

/// 跳過子命令之前的全域選項（含其後的值），回傳子命令的索引。只有值是動態的選項（`--git-dir=${D}`）仍是選項。
pub(super) fn subcommand_index(args: &[Word]) -> Option<usize> {
    let mut i = 0;
    while let Some(w) = args.get(i) {
        let t = w.text.as_str();
        if GLOBAL_VALUE_OPTIONS.contains(&t) {
            i += 2;
        } else if t.starts_with('-') && (!w.dynamic || t.split_once('=').is_some_and(|(name, _)| !name.contains(['$', '`', '*', '?', '[', '{']))) {
            i += 1;
        } else {
            return Some(i);
        }
    }
    None
}
