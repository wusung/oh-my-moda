//! 逐段命令讀哪些檔案；第一個要詢問的原因就停止。

use std::path::{Path, PathBuf};

use super::commands as extra;
use super::programs::{self, Program};
use super::{Construct, Why};
use crate::bash_script::{Ch, ShellWord, Simple};
use crate::permission::bash_files::commands::{self as listed, Operands};
use crate::permission::protected::command::{base_name, copy_operands, sed_files};
use crate::permission::protected::expand::{braces, globs, tilde};
use crate::permission::protected::options::{parse, Parsed, Spec};
use crate::permission::protected::walk::{Dir, State, Visitor};

pub(super) struct Judge<'a> {
    home: Option<&'a Path>,
    inside: &'a dyn Fn(&Path) -> bool,
    found: Option<Why>,
    links: bool,
    reads: bool,
}

/// 一段命令的執行環境。
#[derive(Clone, Copy)]
struct Place<'a> {
    state: &'a State,
    chdir: Option<&'a ShellWord>,
}

impl<'a> Judge<'a> {
    pub fn new(home: Option<&'a Path>, inside: &'a dyn Fn(&Path) -> bool) -> Self {
        Self { home, inside, found: None, links: false, reads: false }
    }

    pub fn finish(self) -> Option<Why> {
        self.found.or((self.links && self.reads).then_some(Why::Unanalyzable(Construct::LinkThenRead)))
    }

    fn stop(&mut self, construct: Construct) {
        self.found.get_or_insert(Why::Unanalyzable(construct));
    }

    /// 字詞展開後的各種內容；看不出內容時停止。
    fn expand(&mut self, word: &ShellWord, state: &State) -> Vec<ShellWord> {
        let pwd: Vec<_> = state.dirs.iter().map(|d| d.as_ref().map(|d| d.logical.as_path())).collect();
        let mut out = Vec::new();
        for word in braces(word) {
            let (words, complete) = state.vars.values(&word, self.home, &pwd, &state.budgets.targets);
            out.extend(words.iter().map(|w| tilde(w, state.home.as_deref())));
            if !complete {
                self.stop(Construct::Variable);
            }
        }
        out.retain(|w| !w.0.is_empty());
        if out.iter().any(ShellWord::is_unknown) {
            self.stop(Construct::Variable);
            out.clear();
        }
        out
    }

    /// 命令可能讀到的絕對路徑。
    fn paths(&mut self, word: &ShellWord, at: Place) -> Vec<PathBuf> {
        let root = Dir { logical: "/".into(), real: "/".into() };
        let mut out = Vec::new();
        for word in self.expand(word, at.state) {
            let absolute = word.text().starts_with('/');
            let dirs = if absolute { vec![Some(root.clone())] } else { at.state.places(at.chdir) };
            for dir in dirs {
                let Some(dir) = dir else {
                    self.stop(Construct::UnknownDirectory);
                    continue;
                };
                match globs(&word, &dir.real) {
                    Some(paths) => out.extend(paths),
                    None => self.stop(Construct::Wildcard),
                }
            }
        }
        out
    }

    /// 讀檔命令的一個檔案。
    fn read(&mut self, word: &ShellWord, at: Place) {
        if word.text() == "-" {
            return;
        }
        // `/dev/null`、`/dev/stdin` 等裝置沒有例外
        for path in self.paths(word, at) {
            self.reads = true;
            if !(self.inside)(&path) {
                self.found.get_or_insert(Why::Outside(path));
            }
        }
    }

    /// 不認得的程式：命令列上的路徑，以及執行時所在的目錄。
    fn named(&mut self, program: &str, args: &[ShellWord], at: Place) {
        for dir in at.state.places(at.chdir) {
            match dir {
                Some(dir) => self.name(program, dir.real, true),
                None => self.stop(Construct::UnknownDirectory),
            }
        }
        self.behind(args);
        for arg in args {
            for arg in self.expand(arg, at.state) {
                let text = arg.text();
                for value in extra::path_arguments(&text) {
                    // 路徑一定是引數的結尾
                    let word = arg.from(text.chars().count() - value.chars().count());
                    let written = value.starts_with(['/', '~']) || value.contains('/') || value == "..";
                    for path in self.paths(&word, at) {
                        self.name(program, path, written);
                    }
                }
            }
        }
    }

    /// `strace sh -c …`、`uv run python3 -c …`：引數中的直譯器照直接執行時判斷。
    fn behind(&mut self, args: &[ShellWord]) {
        let texts: Vec<_> = args.iter().map(ShellWord::text).collect();
        for (at, text) in texts.iter().enumerate() {
            let (name, rest) = (base_name(text), &texts[at + 1..]);
            // 後面沒有引數時可能只是名稱（`git log -- python3`）
            if !rest.is_empty() && extra::runs_inline_code(&name, rest.iter().map(String::as_str)) {
                self.stop(Construct::Inline(name));
            }
        }
    }

    /// `awk -E 檔案`：之後的引數都是資料檔。
    fn awk_exec(&mut self, args: &[ShellWord], at: Place) -> bool {
        let p = parse(args, &programs::awk_spec(), false);
        if p.value(&["E", "exec"]).is_none() {
            return false;
        }
        self.values(&p, &["E", "exec", "f", "file"], at);
        p.operands.iter().for_each(|w| self.read(w, at));
        true
    }

    /// 單一名稱只有實際存在（例如指向外面的連結）才算路徑。
    fn name(&mut self, program: &str, path: PathBuf, written: bool) {
        if (written || path.symlink_metadata().is_ok()) && !(self.inside)(&path) {
            self.found.get_or_insert_with(|| Why::Named { program: program.to_string(), path });
        }
    }

    fn values(&mut self, p: &Parsed, names: &[&str], at: Place) {
        p.values_of(names).for_each(|w| self.read(w, at));
    }

    /// `bash_files` 命令表中的指令。
    fn listed(&mut self, name: &str, row: &listed::Row, args: &[ShellWord], at: Place) {
        let mut p = parse(args, &row.spec, false);
        self.values(&p, row.reads, at);
        self.values(&p, extra::extra_reads(name), at);
        match row.operands {
            Operands::Script { given_by } if p.value(given_by).is_none() && !p.operands.is_empty() => {
                p.operands.remove(0);
            }
            _ => {}
        }
        let recursive = ["r", "R", "recursive", "dereference-recursive"].iter().any(|f| p.has(f));
        let searches_here = matches!(row.operands, Operands::Script { .. }) && (recursive || name == "rg");
        if p.operands.is_empty() && (searches_here || row.operands == Operands::List) {
            p.operands.push(ShellWord(vec![Ch::new('.', false)]));
        }
        let count = if row.operands == Operands::Filter { 1 } else { p.operands.len() };
        p.operands.iter().take(count).for_each(|w| self.read(w, at));
    }

    fn other(&mut self, row: &extra::Row, args: &[ShellWord], at: Place) {
        let mut p = parse(args, &row.spec, false);
        self.values(&p, row.reads, at);
        if !row.script_given_by.is_empty() && p.value(row.script_given_by).is_none() && !p.operands.is_empty() {
            p.operands.remove(0);
        }
        p.operands.iter().for_each(|w| self.read(w, at));
    }

    /// `find`：起點與 `-newer` 等比較的檔案；`-exec` 接讀檔命令時檔案執行時才決定。
    fn find(&mut self, args: &[ShellWord], at: Place) {
        let is_option = |w: &&ShellWord| matches!(w.text().as_str(), "-H" | "-L" | "-P");
        let rest: Vec<_> = args.iter().skip_while(is_option).collect();
        let starts: Vec<_> = rest.iter().take_while(|w| !w.text().starts_with(['-', '(', '!'])).collect();
        if starts.is_empty() {
            self.read(&ShellWord(vec![Ch::new('.', false)]), at);
        }
        starts.iter().for_each(|w| self.read(w, at));
        for pair in rest.windows(2) {
            match pair[0].text().as_str() {
                "-newer" | "-anewer" | "-cnewer" | "-samefile" => self.read(pair[1], at),
                "-exec" | "-execdir" | "-ok" | "-okdir" => self.stop(Construct::FindExec),
                _ => {}
            }
        }
        if rest.iter().any(|w| w.text() == "-files0-from") {
            self.stop(Construct::Indirect);
        }
    }

    fn xargs(&mut self, args: &[ShellWord], at: Place) {
        let spec = Spec { short: "adEILnPs", attached: "eil", long: &["arg-file", "delimiter", "max-args", "max-chars", "max-procs"] };
        let p = parse(args, &spec, true);
        self.values(&p, &["a", "arg-file"], at);
        let command = &args[args.len() - p.rest..];
        let Some((name, rest)) = command.split_first() else { return };
        let program = base_name(&name.text());
        if reads_files(&program) || extra::is_interpreter(&program) {
            self.stop(Construct::Indirect);
        } else {
            self.named(&program, rest, at);
        }
    }

    /// `builtin`、`setsid` 等後面接著另一個命令。
    fn carried(&mut self, args: &[ShellWord], short: &'static str, at: Place) {
        let p = parse(args, &Spec { short, attached: "", long: &["input", "output", "error"] }, true);
        if let Some((name, rest)) = args[args.len() - p.rest..].split_first() {
            self.command(&base_name(&name.text()), rest, at.state, at.chdir);
        }
    }
}

/// 把引數當檔案讀，或可能執行任意程式的命令。
fn reads_files(name: &str) -> bool {
    listed::find(name).is_some_and(|row| row.operands != Operands::Write)
        || extra::find(name).is_some()
        || extra::is_shell(name)
        || matches!(name, "parallel" | "watch")
        || matches!(name, "." | "cp" | "dd" | "mv" | "sed" | "source")
}

impl Visitor for Judge<'_> {
    fn redirects(&mut self, cmd: &Simple, state: &State) {
        // 只看輸入重導向；`</dev/null` 與其他檔案相同（REQ-172 重導向實測）
        cmd.reads.iter().for_each(|w| self.read(w, Place { state, chdir: None }));
    }

    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        let at = Place { state, chdir };
        let texts: Vec<_> = args.iter().map(ShellWord::text).collect();
        let texts = || texts.iter().map(String::as_str);
        if extra::runs_inline_code(name, texts()) || extra::runs_command_string(name, texts()) {
            return self.stop(Construct::Inline(name.to_string()));
        }
        if matches!(name, "awk" | "gawk" | "mawk" | "nawk" | "sed") {
            match programs::check(name, args) {
                Program::Safe => {}
                Program::Risky => return self.stop(Construct::Inline(name.to_string())),
                Program::Unknown => return self.stop(Construct::Variable),
            }
            if name != "sed" && self.awk_exec(args, at) {
                return;
            }
        }
        if texts().any(|t| t.starts_with("--files0-from")) {
            return self.stop(Construct::Indirect);
        }
        match name {
            "." => self.stop(Construct::Runs("source".into())),
            "eval" | "source" => self.stop(Construct::Runs(name.to_string())),
            "builtin" | "busybox" | "setsid" => self.carried(args, "", at),
            "stdbuf" => self.carried(args, "ioe", at),
            "xargs" => self.xargs(args, at),
            "find" => self.find(args, at),
            "dd" => args.iter().filter(|a| a.text().starts_with("if=")).for_each(|a| self.read(&a.from(3), at)),
            "cp" | "ln" | "mv" => {
                self.links |= name == "ln";
                // 符號連結不讀來源；經由它讀檔時判定實際位置
                if let Some(copy) = copy_operands(name, args).filter(|c| !c.symbolic) {
                    copy.sources.iter().for_each(|w| self.read(w, at));
                }
            }
            "sed" => {
                let (p, _) = sed_files(args);
                self.values(&p, &["f", "file"], at);
                p.operands.iter().for_each(|w| self.read(w, at));
            }
            _ if name.contains('\0') => self.stop(Construct::Variable),
            _ => {
                if extra::reads_nothing(name) {
                } else if let Some(row) = listed::find(name).filter(|row| row.operands != Operands::Write) {
                    self.listed(name, row, args, at);
                } else if let Some(row) = extra::find(name) {
                    self.other(row, args, at);
                } else {
                    self.named(name, args, at);
                }
            }
        }
    }

    fn opaque(&mut self, _: &Simple) {
        self.stop(Construct::Indirect);
    }

    fn unread(&mut self, _: &str, _: Option<&str>) {
        self.stop(Construct::Unparsed);
    }

    fn finished(&self) -> bool {
        self.found.is_some()
    }
}
