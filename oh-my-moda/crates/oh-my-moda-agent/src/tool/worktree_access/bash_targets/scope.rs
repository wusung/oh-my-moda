//! 子殼層範圍與命令的路徑選項（D-289）：`( … )` 結束時還原目錄；`git -C`、`git archive -o` 等選項值為寫入目標。

use super::cwd::Cwd;
use super::{operands, subcommand_index, Target, Word, PATH_OPTIONS, State};

impl State {
    /// `( … )` 子殼層：進入時保存目錄，結束時還原（`(cd sub); echo x > f` 的 `f` 在外層目錄）。
    /// 不成對的 `)` 視為目錄不可靠，之後的相對路徑 fail-closed。
    pub(super) fn paren(&mut self, open: bool) {
        if open {
            self.subshells.push(self.cwd.clone());
        } else {
            self.cwd = self.subshells.pop().unwrap_or(Cwd::Changed(None));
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
