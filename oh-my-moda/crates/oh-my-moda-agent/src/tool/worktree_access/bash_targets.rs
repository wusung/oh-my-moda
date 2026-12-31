//! Bash 命令的寫入目標（REQ-189 FR-189-19，D-289）。
//!
//! 以 shell 語法切出命令中所有可能寫入的位置：重定向（`>`、`>>`、`>|`、`N>`、`&>`、`<>`、`>&word`）、
//! 會寫檔的命令參數（`tee`、`cp`、`mv`、`rm`… 等）、`sh -c`／`eval` 的內層字串、`$(…)`、反引號與 `find -exec`。
//! 無法靜態確定的位置（變數、命令替換、萬用字元、`cd` 無法靜態確定時之後的相對路徑）回傳 [`Target::Dynamic`]，由呼叫端 fail-closed。
//! 不涵蓋直譯器（python、node…）內部的檔案寫入，那些回到一般權限流程（D-032）。

#[cfg(test)]
mod tests;
mod cwd;
mod git;
mod scope;

use std::env;

use cwd::{enter, join, plain_relative, writes_cwd, Cwd};
use git::{git_targets, GitEnv, home_target};
use scope::{command_start, subcommand_index};

/// 巢狀深度上限（`sh -c` 內再 `sh -c`…）；超過即視為無法判定。
const MAX_DEPTH: usize = 8;
/// 只在命令位置前略過的保留字。
const RESERVED: &[&str] = &["{", "}", "!", "if", "then", "else", "elif", "fi", "do", "done", "while", "until"];
/// 會以後面的參數執行另一個命令的前綴；略過其選項與環境變數指定。
const WRAPPERS: &[&str] = &[
    "command", "builtin", "exec", "env", "nohup", "time", "nice", "stdbuf", "sudo", "timeout", "setsid", "ionice",
];
const SHELLS: &[&str] = &["sh", "bash", "zsh", "dash", "ksh"];
/// 寫入每個非選項參數的命令。
const ALL_ARGS: &[&str] = &["tee", "rm", "rmdir", "unlink", "touch", "mkdir", "truncate", "shred", "install", "rustfmt"];
/// 寫入位於最後一個參數（或 `-t` 指定）的命令。
const DESTINATION: &[&str] = &["cp", "mv", "ln"];
/// 會刪除來源的命令：來源與目的地都是寫入目標（`mv /w2/f mine` 會搬走 `/w2/f`）。
const MOVES: &[&str] = &["mv"];
/// 後面接路徑的選項。
const PATH_OPTIONS: &[&str] = &["-C", "--git-dir", "--work-tree", "--manifest-path", "--target-dir"];
/// 子命令的位置參數即寫入路徑（`git rm /w2/f`、`git worktree remove /w2`、`cargo new /w2/x`）。
const PATH_SUBCOMMANDS: &[(&str, &str)] = &[
    ("cargo", "fmt"),
    ("cargo", "init"),
    ("cargo", "new"),
    ("cargo", "vendor"),
    ("git", "add"),
    ("git", "apply"),
    ("git", "checkout"),
    ("git", "clean"),
    ("git", "clone"),
    ("git", "init"),
    ("git", "mv"),
    ("git", "reset"),
    ("git", "restore"),
    ("git", "rm"),
    ("git", "update-index"),
    ("git", "worktree"),
];
/// 位於子命令之前、後接值的全域選項（`git -C dir`、`cargo --manifest-path f`）。
const GLOBAL_VALUE_OPTIONS: &[&str] = &[
    "-C",
    "-c",
    "-Z",
    "--color",
    "--config",
    "--git-dir",
    "--manifest-path",
    "--namespace",
    "--target-dir",
    "--work-tree",
];
/// `find` 中會寫入或執行命令的選項。
const FIND_WRITE: &[&str] = &["-delete", "-exec", "-execdir", "-ok", "-okdir", "-fls", "-fprint", "-fprint0", "-fprintf"];
const FIND_EXEC: &[&str] = &["-exec", "-execdir", "-ok", "-okdir"];
const FIND_OUTPUT: &[&str] = &["-fls", "-fprint", "-fprint0", "-fprintf"];
/// 可能由 stdin 取得參數而寫入任意位置的命令；出現在 `xargs` 參數中即無法判定。
const WRITERS: &[&str] = &[
    "tee", "rm", "rmdir", "unlink", "touch", "mkdir", "truncate", "shred", "install", "rustfmt", "cp", "mv", "ln", "dd",
    "git", "cargo", "find", "eval", "sh", "bash", "zsh", "dash", "ksh",
];

/// 命令字串中的一個寫入目標。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Target {
    /// 可靜態確定的路徑；相對路徑以執行目錄為準，`~/` 已展開。`git` 為 true 時表示
    /// 此路徑是 git 命令指向的庫（`-C`/`--git-dir`/`--work-tree`、`cd`/`env -C` 後的 git cwd、
    /// 命令前或已 export 的 `GIT_DIR`/`GIT_WORK_TREE`），進入的會話連主工作樹都要拒絕（FR-189-25）。
    /// 所有由 `bash_targets.rs` 產生的檔案／選項目標皆為 `git: false`；`git: true` 僅由
    /// `bash_targets/git.rs` 產生。
    Path { path: String, git: bool },
    /// 無法靜態確定；附原始文字供訊息使用。
    Dynamic(String),
}

/// 命令字串中所有寫入目標。
pub(super) fn write_targets(command: &str) -> Vec<Target> {
    script(command, 0, Cwd::Original)
}

/// `cwd`：外層已經切換過目錄時，相對路徑的實際目錄不可靠（見 [`Cwd`]）。
fn script(text: &str, depth: usize, cwd: Cwd) -> Vec<Target> {
    if depth > MAX_DEPTH {
        return vec![Target::Dynamic(text.to_string())];
    }
    let mut lexer = Lexer::new(text);
    let mut state = State { cwd, depth, subshells: Vec::new(), git_env: GitEnv::default() };
    let mut out = Vec::new();
    let (mut words, mut redirs) = (Vec::new(), Vec::new());
    while let Some(tok) = lexer.token() {
        match tok {
            Tok::Word(w) => words.push(w),
            Tok::Target(w) => redirs.push(w),
            tok => {
                state.command(&words, &redirs, &mut out);
                words.clear();
                redirs.clear();
                if let Tok::Paren(open) = tok {
                    state.paren(open);
                }
            }
        }
    }
    state.command(&words, &redirs, &mut out);
    // 命令替換在外層目錄狀態下執行，保守地沿用最終的 cd 狀態。
    for sub in lexer.subs {
        out.extend(script(&sub, depth + 1, state.cwd.clone()));
    }
    out
}

/// 一個已切好的字詞。`dynamic` 表示含未展開的變數、命令替換、萬用字元或大括號展開。
#[derive(Debug, Clone, Default)]
struct Word {
    text: String,
    dynamic: bool,
}

enum Tok {
    Word(Word),
    /// 寫入重定向的目標。
    Target(Word),
    /// 命令分隔（`;`、`&`、`|`、換行）。
    Sep,
    /// 子殼層括號：`true` 為 `(`，`false` 為 `)`。
    Paren(bool),
}

struct State {
    cwd: Cwd,
    depth: usize,
    /// 進入子殼層 `(` 時保存的目錄與 git 環境，`)` 時還原。
    subshells: Vec<(Cwd, GitEnv)>,
    /// git 指向的庫環境（`cd`/`env -C` 後的目錄、`export GIT_DIR=`/`GIT_WORK_TREE=`）。
    git_env: GitEnv,
}

impl State {
    fn command(&mut self, words: &[Word], redirs: &[Word], out: &mut Vec<Target>) {
        out.extend(redirs.iter().filter_map(|w| self.classify(w)));
        // 重定向由外層 shell 先套用；包裝命令的目錄只作用於被執行的命令本身（`env -C sub true; echo x > f` 的 `f` 在外層）。
        let (command, chdir, assignments) = command_start(words);
        // wrapper 的目錄選項（env -C / sudo -D）也更新 git 執行目錄（FR-189-25 第 3 點）。
        if let Some(dir) = &chdir {
            if !dir.dynamic {
                self.git_env.chdir(&self.cwd, Some(dir));
            }
        }
        // 一般變數指定（D=值）記入 git_env，供後續 $D 展開（FR-189-25 第 3、4 點）。
        for w in &assignments {
            if let Some((name, value)) = w.text.split_once('=') {
                if !matches!(name, "GIT_DIR" | "GIT_WORK_TREE") {
                    self.git_env.set_var(name, value);
                }
            }
        }
        let env_assignments: Vec<Word> = assignments
            .into_iter()
            .filter(|w| {
                !w.dynamic
                    && w.text
                        .split_once('=')
                        .is_some_and(|(n, _)| matches!(n, "GIT_DIR" | "GIT_WORK_TREE"))
            })
            .collect();
        let outer = chdir.map(|dir| enter(&self.cwd, Some(dir))).map(|next| std::mem::replace(&mut self.cwd, next));
        self.simple(command, &env_assignments, out);
        if let Some(cwd) = outer {
            self.cwd = cwd;
        }
    }

    /// 單一簡單命令（已略過包裝命令與其目錄選項）。
    fn simple(&mut self, command: &[Word], env_assignments: &[Word], out: &mut Vec<Target>) {
        let Some((name, args)) = command.split_first() else {
            return;
        };
        if name.dynamic && (name.text.contains('$') || name.text.contains('`')) {
            out.push(Target::Dynamic(name.text.clone()));
            return;
        }
        match name.text.as_str() {
            "cd" => {
                let first = operands(args).first().copied();
                self.git_env.chdir(&self.cwd, first);
                self.cwd = enter(&self.cwd, first.cloned());
            }
            "pushd" => {
                let first = operands(args).first().copied();
                self.git_env.chdir(&self.cwd, first);
                self.cwd = Cwd::Changed(None);
            }
            "popd" => {
                self.git_env.chdir(&self.cwd, None);
                self.cwd = Cwd::Changed(None);
            }
            n if ALL_ARGS.contains(&n) => self.push_operands(args, out),
            n if DESTINATION.contains(&n) => self.push_destination(MOVES.contains(&n), args, out),
            "dd" => self.push_dd(args, out),
            g @ ("git" | "cargo") => {
                if g == "git" {
                    // git_targets 負責 -C/--git-dir/--work-tree、命令前 GIT_DIR/GIT_WORK_TREE、
                    // export 值與 cwd（git: true 庫目標，FR-189-25）。push_output_option /
                    // push_subcommand_operands 產生 git: false 的檔案目標（維持 main 原樣）。
                    self.push_output_option("git", args, out);
                    self.push_subcommand_operands("git", args, out);
                    git_targets(name.text.as_str(), args, env_assignments, &self.cwd, &self.git_env, self.depth, out);
                } else {
                    self.push_path_options(args, out);
                    self.push_output_option(g, args, out);
                    self.push_subcommand_operands(g, args, out);
                    self.push_cwd_write(g, args, out);
                }
            }
            "eval" => self.eval(args, out),
            "xargs" => self.xargs(args, out),
            "find" => self.find(args, out),
            "export" => {
                for w in args {
                    if !w.dynamic {
                        if let Some((n, v)) = w.text.split_once('=') {
                            if matches!(n, "GIT_DIR" | "GIT_WORK_TREE") {
                                self.git_env.set_exported(v.to_string());
                            }
                        }
                    }
                }
            }
            n if SHELLS.contains(&n) => self.shell(args, out),
            _ => {}
        }
    }

    fn classify(&self, w: &Word) -> Option<Target> {
        // `$HOME` / `${HOME}` 總是展開（即使在雙引號內被標記為 dynamic），FR-189-24。
        if let Some(rest) = w.text.strip_prefix("$HOME") {
            return git::home_target(w, rest);
        }
        if let Some(rest) = w.text.strip_prefix("${HOME}") {
            return git::home_target(w, rest);
        }
        if w.dynamic {
            return Some(Target::Dynamic(w.text.clone()));
        }
        if w.text.is_empty() {
            return None;
        }
        if let Some(rest) = w.text.strip_prefix('~') {
            return match env::var("HOME") {
                Ok(home) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => {
                    Some(Target::Path { path: format!("{home}{rest}"), git: false })
                }
                _ => Some(Target::Dynamic(w.text.clone())),
            };
        }
        // `$HOME` / `${HOME}` 檔案寫入目標：展開後判定，不再因「無法確定」而 fail-closed（FR-189-24）。
        if let Some(rest) = w.text.strip_prefix("$HOME") {
            return home_target(w, rest);
        }
        if let Some(rest) = w.text.strip_prefix("${HOME}") {
            return home_target(w, rest);
        }
        if !w.text.starts_with('/') {
            return match &self.cwd {
                Cwd::Original => Some(Target::Path { path: w.text.clone(), git: false }),
                Cwd::Static(base) if plain_relative(&w.text) => Some(Target::Path { path: join(base, &w.text), git: false }),
                _ => Some(Target::Dynamic(w.text.clone())),
            };
        }
        Some(Target::Path { path: w.text.clone(), git: false })
    }

    fn push_operands(&self, args: &[Word], out: &mut Vec<Target>) {
        out.extend(operands(args).into_iter().filter_map(|w| self.classify(w)));
    }

    /// `cp`、`mv`、`ln`：寫入位置為 `-t` 指定的目錄，否則為最後一個參數；`mv` 另把所有位置參數（來源）列為寫入目標。
    fn push_destination(&self, all_operands: bool, args: &[Word], out: &mut Vec<Target>) {
        let mut explicit: Option<Word> = None;
        let mut positional: Vec<&Word> = Vec::new();
        let mut options = true;
        let mut iter = args.iter();
        while let Some(w) = iter.next() {
            let t = w.text.as_str();
            if options && !w.dynamic {
                if t == "--" {
                    options = false;
                    continue;
                }
                if let Some(opt) = target_dir_option(t) {
                    explicit = match opt {
                        DirOption::Attached(dir) => Some(Word { text: dir.to_string(), dynamic: w.dynamic }),
                        DirOption::Next => iter.next().cloned(),
                    };
                    continue;
                }
                if t.starts_with('-') && t.len() > 1 {
                    continue;
                }
            }
            positional.push(w);
        }
        if all_operands {
            out.extend(positional.iter().copied().filter_map(|w| self.classify(w)));
        }
        match explicit {
            Some(dir) => out.extend(self.classify(&dir)),
            None if !all_operands => out.extend(positional.last().copied().and_then(|w| self.classify(w))),
            None => {}
        }
    }

    fn push_dd(&self, args: &[Word], out: &mut Vec<Target>) {
        for w in args {
            if let Some(dst) = w.text.strip_prefix("of=") {
                out.extend(self.classify(&Word { text: dst.to_string(), dynamic: w.dynamic }));
            }
        }
    }

    /// 子命令的位置參數為寫入路徑；子命令為動態字詞時整體 fail-closed 判定。
    fn push_subcommand_operands(&self, cmd: &str, args: &[Word], out: &mut Vec<Target>) {
        let Some(i) = subcommand_index(args) else {
            return;
        };
        let sub = &args[i];
        if !sub.dynamic && !PATH_SUBCOMMANDS.contains(&(cmd, sub.text.as_str())) {
            return;
        }
        let mut ops = operands(&args[i + 1..]);
        if !sub.dynamic && sub.text == "worktree" {
            // `git worktree <動作> …`：第一個位置參數是動作名稱。只有 add／remove／move 會建立、刪除或搬移目錄；
            // lock、unlock、list、prune 只改 metadata，不判定路徑。
            let Some(action) = ops.first().copied() else {
                return;
            };
            if action.dynamic {
                out.push(Target::Dynamic(action.text.clone()));
            } else if !matches!(action.text.as_str(), "add" | "move" | "remove") {
                return;
            }
            ops.remove(0);
        }
        out.extend(ops.into_iter().filter_map(|w| self.classify(w)));
    }

    /// 切換目錄後，不帶路徑的寫入子命令（`cd /w2 && git reset --hard`）以切換後的目錄為寫入位置；目錄不可靠即 fail-closed。
    fn push_cwd_write(&self, cmd: &str, args: &[Word], out: &mut Vec<Target>) {
        if matches!(self.cwd, Cwd::Original) {
            return;
        }
        let Some(i) = subcommand_index(args) else {
            return;
        };
        if !writes_cwd(cmd, &args[i]) {
            return;
        }
        match &self.cwd {
            Cwd::Original => {}
            Cwd::Static(dir) => out.push(Target::Path { path: dir.clone(), git: false }),
            Cwd::Changed(Some(dir)) => out.extend(self.classify(dir)),
            Cwd::Changed(None) => out.push(Target::Dynamic(joined(args))),
        }
    }

    fn eval(&self, args: &[Word], out: &mut Vec<Target>) {
        let text = joined(args);
        if args.iter().any(|w| w.dynamic) {
            out.push(Target::Dynamic(text));
        } else {
            out.extend(script(&text, self.depth + 1, self.cwd.clone()));
        }
    }

    /// `xargs` 的實際命令由 stdin 決定；參數中出現會寫檔的命令即無法判定。
    fn xargs(&self, args: &[Word], out: &mut Vec<Target>) {
        if args.iter().any(|w| w.dynamic || WRITERS.contains(&w.text.as_str())) {
            out.push(Target::Dynamic(joined(args)));
        }
    }

    /// `sh -c '…'`：解析內層字串。無 `-c` 的腳本檔案不在此範圍（D-032）。
    fn shell(&self, args: &[Word], out: &mut Vec<Target>) {
        let mut iter = args.iter();
        while let Some(w) = iter.next() {
            let t = w.text.as_str();
            if t == "-o" || t == "+o" {
                iter.next();
            } else if t.starts_with("--") {
                continue;
            } else if t.starts_with('-') {
                if t.contains('c') {
                    if let Some(cmd) = iter.next() {
                        if cmd.dynamic {
                            out.push(Target::Dynamic(cmd.text.clone()));
                        } else {
                            out.extend(script(&cmd.text, self.depth + 1, self.cwd.clone()));
                        }
                    }
                    return;
                }
            } else {
                return;
            }
        }
    }

    /// `find` 的 `-delete`、`-exec`、`-fprint` 等會寫入：搜尋根目錄、輸出檔與執行的命令都要判定。
    fn find(&mut self, args: &[Word], out: &mut Vec<Target>) {
        if !args.iter().any(|w| FIND_WRITE.contains(&w.text.as_str())) {
            return;
        }
        out.extend(args.iter().take_while(|w| !w.text.starts_with(['-', '(', '!'])).filter_map(|w| self.classify(w)));
        for pair in args.windows(2) {
            if FIND_OUTPUT.contains(&pair[0].text.as_str()) {
                out.extend(self.classify(&pair[1]));
            }
        }
        let mut rest = args;
        while let Some(i) = rest.iter().position(|w| FIND_EXEC.contains(&w.text.as_str())) {
            let tail = &rest[i + 1..];
            let end = tail.iter().position(|w| matches!(w.text.as_str(), ";" | "+")).unwrap_or(tail.len());
            self.command(&tail[..end], &[], out);
            rest = &tail[end..];
        }
    }
}



/// 去掉選項（`--` 之後全部是參數）後的位置參數。
fn operands(args: &[Word]) -> Vec<&Word> {
    let mut options = true;
    let mut out = Vec::new();
    for w in args {
        let t = w.text.as_str();
        if options && !w.dynamic {
            if t == "--" {
                options = false;
                continue;
            }
            if t.starts_with('-') && t.len() > 1 {
                continue;
            }
        }
        out.push(w);
    }
    out
}

/// `cp`、`mv`、`ln` 的目錄選項值：`Attached` 為同一參數內的值（`-t/dir`、`-rt/dir`、`--target-directory=dir`），`Next` 為下一個參數。
enum DirOption<'a> {
    Attached(&'a str),
    Next,
}

/// 辨識 `-t`／`--target-directory`（含唯一縮寫）與叢集中的 `t`（`-rt DIR`、`-sft DIR`）；`-S SUFFIX` 的值不解讀。
fn target_dir_option(t: &str) -> Option<DirOption<'_>> {
    if let Some(long) = t.strip_prefix("--") {
        let (name, value) = match long.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (long, None),
        };
        if name.is_empty() || !"target-directory".starts_with(name) {
            return None;
        }
        return Some(value.map_or(DirOption::Next, DirOption::Attached));
    }
    let body = t.strip_prefix('-').filter(|b| !b.is_empty())?;
    for (i, c) in body.char_indices() {
        match c {
            't' => {
                let rest = &body[i + 1..];
                return Some(if rest.is_empty() { DirOption::Next } else { DirOption::Attached(rest) });
            }
            'S' => return None,
            _ => {}
        }
    }
    None
}

fn joined(args: &[Word]) -> String {
    args.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
}

/// 把命令字串切成字詞、分隔與重定向目標。命令替換的內容另存於 `subs`。
struct Lexer {
    chars: Vec<char>,
    pos: usize,
    /// 等待本行結束後跳過的 here-doc 結束標記。
    heredocs: Vec<String>,
    subs: Vec<String>,
}

impl Lexer {
    fn new(text: &str) -> Self {
        Self { chars: text.chars().collect(), pos: 0, heredocs: Vec::new(), subs: Vec::new() }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn token(&mut self) -> Option<Tok> {
        loop {
            while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
                self.pos += 1;
            }
            match self.peek()? {
                '\\' if self.peek_at(1) == Some('\n') => self.pos += 2,
                '\n' => {
                    self.pos += 1;
                    self.skip_heredocs();
                    return Some(Tok::Sep);
                }
                '#' => self.skip_comment(),
                '0'..='9' if self.fd_redirect() => self.skip_digits(),
                '<' | '>' | '&' | '|' | ';' | '(' | ')' => {
                    if let Some(tok) = self.operator() {
                        return Some(tok);
                    }
                }
                _ => return self.word().map(Tok::Word),
            }
        }
    }

    fn skip_comment(&mut self) {
        while self.peek().is_some_and(|c| c != '\n') {
            self.pos += 1;
        }
    }

    /// `2>` 之類的檔案描述子前綴。
    fn fd_redirect(&self) -> bool {
        let digits = self.chars[self.pos..].iter().take_while(|c| c.is_ascii_digit()).count();
        matches!(self.chars.get(self.pos + digits).copied(), Some('>' | '<'))
    }

    fn skip_digits(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
    }

    fn operator(&mut self) -> Option<Tok> {
        let s: String = self.chars[self.pos..].iter().take(3).collect();
        if s.starts_with("&>") {
            self.pos += if s.starts_with("&>>") { 3 } else { 2 };
            return self.write_target();
        }
        if s.starts_with(">>") || s.starts_with(">|") || s.starts_with("<>") {
            self.pos += 2;
            return self.write_target();
        }
        if s.starts_with(">&") {
            self.pos += 2;
            let w = self.redirect_word()?;
            let fd_or_close = w.text == "-" || (!w.dynamic && !w.text.is_empty() && w.text.chars().all(|c| c.is_ascii_digit()));
            return (!fd_or_close).then_some(Tok::Target(w));
        }
        if s.starts_with(">(") || s.starts_with("<(") {
            let write = s.starts_with('>');
            self.pos += 2;
            let inner = self.until_paren();
            self.subs.push(inner);
            // 程序替換的寫入端無法靜態確定。
            return write.then(|| Tok::Target(Word { text: "(process substitution)".into(), dynamic: true }));
        }
        if s.starts_with("<<<") {
            self.pos += 3;
            self.redirect_word();
            return None;
        }
        if s.starts_with("<<") {
            self.pos += 2;
            if self.peek() == Some('-') {
                self.pos += 1;
            }
            if let Some(delim) = self.redirect_word() {
                self.heredocs.push(delim.text);
            }
            return None;
        }
        if s.starts_with('<') {
            self.pos += 1;
            self.redirect_word();
            return None;
        }
        if s.starts_with('>') {
            self.pos += 1;
            return self.write_target();
        }
        let paren = s.starts_with(['(', ')']).then(|| s.starts_with('('));
        self.pos += if s.starts_with("&&") || s.starts_with("||") || s.starts_with("|&") { 2 } else { 1 };
        Some(paren.map_or(Tok::Sep, Tok::Paren))
    }

    fn write_target(&mut self) -> Option<Tok> {
        self.redirect_word().map(Tok::Target)
    }

    fn redirect_word(&mut self) -> Option<Word> {
        while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
            self.pos += 1;
        }
        self.word()
    }

    /// 讀一個字詞，處理引號、跳脫與展開。沒有可讀字元時回傳 `None`。
    fn word(&mut self) -> Option<Word> {
        let mut w = Word::default();
        let start = self.pos;
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\r' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>' => break,
                '\\' => {
                    self.pos += 1;
                    if let Some(n) = self.bump() {
                        if n != '\n' {
                            w.text.push(n);
                        }
                    }
                }
                '\'' => {
                    self.pos += 1;
                    let inner = self.until('\'');
                    w.text.push_str(&inner);
                }
                '"' => {
                    self.pos += 1;
                    self.double_quoted(&mut w);
                }
                '$' => {
                    self.pos += 1;
                    self.dollar(&mut w);
                }
                '`' => {
                    self.pos += 1;
                    let inner = self.until('`');
                    w.text.push_str(&format!("`{inner}`"));
                    self.subs.push(inner);
                    w.dynamic = true;
                }
                '*' | '?' | '[' | '{' => {
                    self.pos += 1;
                    w.text.push(c);
                    w.dynamic = true;
                }
                _ => {
                    self.pos += 1;
                    w.text.push(c);
                }
            }
        }
        (self.pos > start).then_some(w)
    }

    fn double_quoted(&mut self, w: &mut Word) {
        while let Some(c) = self.bump() {
            match c {
                '"' => return,
                '\\' => match self.peek() {
                    Some(n @ ('"' | '\\' | '$' | '`')) => {
                        self.pos += 1;
                        w.text.push(n);
                    }
                    Some('\n') => self.pos += 1,
                    _ => w.text.push('\\'),
                },
                '$' => self.dollar(w),
                '`' => {
                    let inner = self.until('`');
                    w.text.push_str(&format!("`{inner}`"));
                    self.subs.push(inner);
                    w.dynamic = true;
                }
                _ => w.text.push(c),
            }
        }
    }

    /// `$` 之後：`$(…)` 的內容另存於 `subs`；其餘展開無法靜態確定。
    fn dollar(&mut self, w: &mut Word) {
        w.dynamic = true;
        w.text.push('$');
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let inner = self.until_paren();
                w.text.push_str(&format!("({inner})"));
                self.subs.push(inner);
            }
            Some('{') => {
                self.pos += 1;
                let inner = self.until('}');
                w.text.push_str(&format!("{{{inner}}}"));
            }
            _ => {}
        }
    }

    /// 讀到 `close`（含）為止，回傳不含 `close` 的內容。
    fn until(&mut self, close: char) -> String {
        let mut s = String::new();
        while let Some(c) = self.bump() {
            if c == close {
                break;
            }
            s.push(c);
        }
        s
    }

    /// 讀到與開頭 `(` 配對的 `)`（含），回傳不含該 `)` 的內容；引號內的括號不計。
    fn until_paren(&mut self) -> String {
        let mut s = String::new();
        let mut depth = 1usize;
        while let Some(c) = self.bump() {
            match c {
                '\'' | '"' => {
                    let inner = self.until(c);
                    s.push(c);
                    s.push_str(&inner);
                    s.push(c);
                }
                '(' => {
                    depth += 1;
                    s.push(c);
                }
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    s.push(c);
                }
                _ => s.push(c),
            }
        }
        s
    }

    /// 換行後跳過所有等待中的 here-doc 內容（到結束標記為止）。
    fn skip_heredocs(&mut self) {
        for delim in std::mem::take(&mut self.heredocs) {
            loop {
                if self.pos >= self.chars.len() {
                    return;
                }
                let start = self.pos;
                while self.peek().is_some_and(|c| c != '\n') {
                    self.pos += 1;
                }
                let line: String = self.chars[start..self.pos].iter().collect();
                if self.peek() == Some('\n') {
                    self.pos += 1;
                }
                if line.trim_start_matches('\t') == delim {
                    break;
                }
            }
        }
    }
}
