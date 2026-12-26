//! deny、ask 也比對的內層命令（FR-153-33）：`sh -c`、`eval`、`trap`、`find -exec`、`source <(…)`、`hash -p`。

use std::rc::Rc;

use super::restrict::Texts;
use super::segment::base_name;
use super::variants::{contents, exec_commands, rename, Definitions};
use crate::bash_script::{invocation, is_shell, Invocation, Redirect, ShellKind, Token};

impl Texts {
    /// `words[at..]` 是一個命令；比對它執行的其他命令。`before` 是寫在前面的變數設定與前綴。
    pub(super) fn inner(&mut self, words: &[Token], at: usize, redirects: &[Redirect], depth: usize) {
        let Some((name, args)) = words[at.min(words.len())..].split_first() else { return };
        match base_name(&name.plain) {
            shell if is_shell(shell) => self.shell(shell, args, &words[..at], redirects, depth),
            "eval" => {
                let args = if args.first().is_some_and(|w| w.plain == "--") { &args[1..] } else { args };
                let (texts, unknown): (Vec<_>, Vec<_>) = args.iter().map(contents).unzip();
                self.script(&texts.join(" "), unknown.contains(&true), self.defs.clone(), depth, self.shell);
            }
            // `trap - EXIT`、`trap EXIT` 是還原，`trap -p` 是列出
            "trap" => {
                let args = if args.first().is_some_and(|w| w.plain == "--") { &args[1..] } else { args };
                if args.len() > 1 && !args[0].plain.starts_with('-') {
                    let (text, unknown) = contents(&args[0]);
                    self.script(&text, unknown, self.defs.clone(), depth, self.shell);
                }
            }
            "." | "source" => {
                // 執行的是輸出或字串的內容，看不出來；`<(…)` 內的命令已另外比對
                self.unclear |= args.iter().any(is_output) || redirects.iter().any(|r| r.op == "<<<" || is_output(&r.target));
                self.here_strings(redirects, depth, self.shell);
            }
            "hash" => {
                let paths = rename(&args.iter().collect::<Vec<_>>());
                paths.into_iter().for_each(|(_, path)| self.path(&path));
            }
            "find" => {
                for (start, end) in exec_commands(args) {
                    if depth < super::restrict::MAX_DEPTH {
                        // 執行的命令讀的是 `find` 的標準輸入
                        self.words(&args[start..end], redirects, depth + 1);
                    } else {
                        self.unclear = true;
                    }
                }
            }
            _ => {}
        }
    }

    fn shell(&mut self, name: &str, args: &[Token], before: &[Token], redirects: &[Redirect], depth: usize) {
        let texts: Vec<&str> = args.iter().map(|w| w.plain.as_str()).collect();
        match invocation(name, &texts) {
            Invocation::Script(_) if self.shallow && !self.loose => {}
            Invocation::Script(at) => {
                let (text, unknown) = contents(&args[at]);
                let defs = Definitions::for_script(before, &args[at + 1..], &self.defs);
                self.script(&text, unknown, defs, depth, ShellKind::of_script(name, &texts[..at]));
            }
            // `bash <(…)`：腳本是命令的輸出
            Invocation::File(at) => {
                self.unclear |= is_output(&args[at]);
                self.here_strings(redirects, depth, ShellKind::of_script(name, &texts[..at]));
            }
            Invocation::Stdin => {
                self.unclear |= redirects.iter().any(|r| is_output(&r.target));
                self.here_strings(redirects, depth, ShellKind::of_script(name, &texts));
            }
            Invocation::Nothing => {}
        }
    }

    /// `bash <<< '…'`。
    fn here_strings(&mut self, redirects: &[Redirect], depth: usize, shell: ShellKind) {
        for redirect in redirects.iter().filter(|r| r.op == "<<<") {
            let (text, unknown) = contents(&redirect.target);
            self.script(&text, unknown, Rc::clone(&self.defs), depth, shell);
        }
    }
}

/// 整個字詞是 `<(…)`。
fn is_output(word: &Token) -> bool {
    word.expansions.iter().any(|e| e.starts_with("<("))
}
