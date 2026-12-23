//! Bash 命令的判定：逐段找出檔案指令與重新導向，並追蹤 `cd` 之後的目錄。
//!
//! 無法確定某個 `cd` 是否執行時，同時保留變更前後的目錄，任一個命中就算。

use std::path::{Path, PathBuf};

use super::check::{shown, Checker};
use super::expand::{components, globs, tilde};
use super::options::{parse, Parsed, Spec};
use super::vars::Vars;
use super::wrapper::{is_assignment, unwrap, Unwrapped};
use super::Hit;
use crate::bash_script::{self, Ch, Item, Op, ShellWord, Simple};
use crate::permission::lexical_normalize;
use crate::permission::resolve::resolve_path;

/// 命令執行時的目錄：`logical` 是 shell 記錄的路徑，`real` 是實際位置。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Dir {
    logical: PathBuf,
    real: PathBuf,
}

/// `None` 表示無法得知。
type Place = Option<Dir>;

/// 同時追蹤的目錄上限。每個可能失敗的 `cd` 都會讓數量加倍，超過時改為無法得知（從嚴）。
const MAX_PLACES: usize = 32;

fn add(list: &mut Vec<Place>, more: &[Place]) {
    for place in more {
        if !list.contains(place) {
            list.push(place.clone());
        }
    }
    if list.len() > MAX_PLACES {
        *list = vec![None];
    }
}

#[derive(Clone)]
struct State {
    dirs: Vec<Place>,
    /// `cd` 沒有執行或失敗時的目錄；到 `;`、`||` 為止只有成功的情況會繼續。
    if_failed: Vec<Place>,
    /// 目前這個分支沒有執行時的目錄。
    if_skipped: Vec<Place>,
    /// 目前這一串命令開始時的目錄；整串放到背景時恢復。
    list_start: Vec<Place>,
    /// 同上，變數的狀態。
    vars_start: Vars,
    /// 曾經所在的目錄（`cd -`、`popd`）。
    seen: Vec<Place>,
    /// 已執行過 `cd`、`pushd`（f-2）。
    moved: bool,
    depth: usize,
    in_function: bool,
    home: Option<PathBuf>,
    cdpath: bool,
    vars: Vars,
}

impl State {
    /// 子 shell 的起始狀態；其中的變更不影響外層。
    fn subshell(&self) -> State {
        State { list_start: self.dirs.clone(), vars_start: self.vars.clone(), ..self.clone() }
    }

    /// 開始新的一串命令。在群組或分支內時，外層那一串也可能整個放到背景，因此保留先前的狀態。
    fn start_list(&mut self) {
        if self.depth == 0 {
            self.list_start.clear();
            self.vars_start = self.vars.clone();
        } else {
            self.vars_start.weaken(&self.vars);
        }
        add(&mut self.list_start, &self.dirs);
    }
}

/// 每種結果各記第一個；關鍵路徑優先回報，因此找到其他結果時不立即停止。
struct Walker<'a> {
    checker: &'a Checker<'a>,
    write: Option<Hit>,
    critical: Option<Hit>,
    unknown: Option<Hit>,
}

/// 判定整個 Bash 命令。
pub(super) fn check(command: &str, checker: &Checker) -> Option<Hit> {
    let (items, parsed) = bash_script::parse(command);
    let here = vec![Some(Dir { logical: checker.cwd.to_path_buf(), real: checker.cwd.to_path_buf() })];
    let mut state = State {
        dirs: here.clone(),
        if_failed: Vec::new(),
        if_skipped: Vec::new(),
        list_start: here,
        vars_start: Vars::default(),
        seen: Vec::new(),
        moved: false,
        depth: 0,
        in_function: false,
        home: checker.home.map(Path::to_path_buf),
        cdpath: false,
        vars: Vars::default(),
    };
    let mut walker = Walker { checker, write: None, critical: None, unknown: None };
    walker.run(&items, &mut state);
    if parsed.is_err() && walker.critical.is_none() && mentions_removal(command) {
        walker.critical = Some(Hit::CriticalRemoval(PathBuf::from(command.trim())));
    }
    walker.critical.or(walker.write).or(walker.unknown)
}

/// 命令文字中是否有單獨的 `rm`、`rmdir`（含完整路徑）；只用於無法解析的命令。
fn mentions_removal(command: &str) -> bool {
    let plain: String = command.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect();
    let words = plain.split(|c: char| c.is_whitespace() || ";&|()<>{}`$=".contains(c));
    words.map(base_name).any(|w| matches!(w.as_str(), "rm" | "rmdir"))
}

/// 指令名稱：去掉目錄，並轉成小寫（macOS 的檔案系統通常不分大小寫）。
pub(super) fn base_name(name: &str) -> String {
    name.rsplit('/').next().unwrap_or_default().to_ascii_lowercase()
}

impl Walker<'_> {
    fn run(&mut self, items: &[Item], state: &mut State) {
        let mut before = Op::Seq;
        for (i, item) in items.iter().enumerate() {
            match item {
                Item::Command(cmd) => {
                    let after = items[i + 1..].iter().find_map(|i| if let Item::Op(op) = i { Some(*op) } else { None });
                    self.simple(cmd, state, before, after.unwrap_or(Op::Seq));
                }
                Item::Group(inner) => self.run(inner, &mut state.subshell()),
                Item::Op(op) => {
                    before = *op;
                    if !matches!(op, Op::And | Op::Pipe) {
                        let failed = std::mem::take(&mut state.if_failed);
                        add(&mut state.dirs, &failed);
                    }
                    if *op == Op::Background {
                        let start = state.list_start.clone();
                        add(&mut state.dirs, &start);
                        state.vars.weaken(&state.vars_start);
                    }
                    if matches!(op, Op::Seq | Op::Background) {
                        state.start_list();
                    }
                }
                Item::Open => {
                    state.depth += 1;
                    state.vars.forget_values(); // `for D in …`、迴圈內稍後的設定
                }
                // 群組內的變更不一定執行，也可能在子 shell 中，與分支同樣處理
                Item::Brace => state.depth += 1,
                Item::Coproc => state.vars.forget_values(),
                Item::Branch | Item::Close => {
                    before = Op::Seq;
                    let skipped = state.if_skipped.clone();
                    add(&mut state.dirs, &skipped);
                    if matches!(item, Item::Close) {
                        state.depth = state.depth.saturating_sub(1);
                        if state.depth == 0 {
                            state.if_skipped.clear();
                        }
                    }
                }
                Item::Function => {
                    state.in_function = true;
                    state.vars.clear_args(); // 函式有自己的位置參數
                    state.vars.forget_values();
                }
            }
        }
    }

    fn simple(&mut self, cmd: &Simple, state: &mut State, before: Op, after: Op) {
        for sub in &cmd.subs {
            self.run(sub, &mut state.subshell());
        }
        cmd.writes.iter().for_each(|w| self.write(w, state, None));
        for word in cmd.words.iter().map(ShellWord::text) {
            // `HOME=…`、`export HOME=…`、`unset HOME`、`read HOME` 之後 `~` 無法得知
            match word.split(['=', '+']).next().unwrap_or_default() {
                "HOME" => state.home = None,
                "CDPATH" => state.cdpath = true,
                _ => {}
            }
        }
        match unwrap(&cmd.words) {
            Unwrapped::Command { name, args, chdir, in_shell } => match name.as_str() {
                "cd" | "pushd" | "popd" if in_shell => self.change_dir(&name, args, state, before, after),
                _ => self.file_command(&name, args, state, chdir.as_ref()),
            },
            // 無法得知要執行什麼（`env -S`）
            Unwrapped::Opaque if cmd.words.iter().any(|w| mentions_removal(&w.text())) => {
                self.critical.get_or_insert(Hit::CriticalRemoval(shown(&cmd.words[cmd.words.len() - 1])));
            }
            _ => {}
        }
        let certain = before == Op::Seq && !matches!(after, Op::Pipe | Op::Background) && state.depth == 0 && !state.in_function;
        state.vars.observe(&cmd.words, certain);
    }

    /// 命令可能的執行目錄；`chdir` 是 `env -C`、`sudo -D` 指定的目錄。
    fn places(&self, state: &State, chdir: Option<&ShellWord>) -> Vec<Option<PathBuf>> {
        let Some(to) = chdir else { return state.dirs.iter().map(|d| d.as_ref().map(|d| d.real.clone())).collect() };
        state.dirs.iter().flat_map(|from| go(from, to, state)).map(|d| d.map(|d| d.real)).collect()
    }

    fn write(&mut self, word: &ShellWord, state: &State, chdir: Option<&ShellWord>) {
        for dir in self.places(state, chdir) {
            if self.write.is_none() {
                self.write = self.checker.write(word, dir.as_deref(), state.home.as_deref());
            }
        }
    }

    fn remove(&mut self, word: &ShellWord, state: &State, chdir: Option<&ShellWord>, recursive: bool) {
        let pwd: Vec<_> = state.dirs.iter().map(|d| d.as_ref().map(|d| d.logical.as_path())).collect();
        let words = state.vars.values(word, self.checker.home, &pwd);
        if state.vars.has_known_value(word) {
            // 換成固定文字後不是危險目標，仍與其他含變數的目標一樣照一般規則判定
            self.unknown.get_or_insert(Hit::UnknownRemoval(shown(word)));
        }
        for dir in self.places(state, chdir) {
            for hit in words.iter().flat_map(|w| self.checker.removal(w, dir.as_deref(), state.home.as_deref(), recursive, state.moved)) {
                let slot = match hit {
                    Hit::CriticalRemoval(_) => &mut self.critical,
                    Hit::ProtectedWrite(_) => &mut self.write,
                    Hit::UnknownRemoval(_) => &mut self.unknown,
                };
                slot.get_or_insert(hit);
            }
        }
    }

    fn file_command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        let spec = |short, long| Spec { short, attached: "", long };
        match name {
            "rm" | "rmdir" => {
                let p = parse(args, &spec("", &[]), false);
                // 長選項可縮寫；單獨的 `r` 也可能是 `-r`
                let recursive = name == "rm" && p.flags.iter().any(|f| f == "R" || (!f.is_empty() && "recursive".starts_with(f.as_str())));
                p.operands.iter().for_each(|w| self.remove(w, state, chdir, recursive));
            }
            "mkdir" => parse(args, &spec("m", &["mode"]), false).operands.iter().for_each(|w| self.write(w, state, chdir)),
            "touch" => {
                let p = parse(args, &spec("rdt", &["reference", "date"]), false);
                p.operands.iter().for_each(|w| self.write(w, state, chdir));
            }
            "sed" => {
                let p = parse(args, &Spec { short: "efl", attached: "i", long: &["expression", "file", "line-length"] }, false);
                let in_place = p.flags.iter().any(|f| f.starts_with('i') && "in-place".starts_with(f.as_str()));
                // 沒有 -e、-f 時第一個引數是腳本
                let script = p.value(&["e", "f", "expression", "file"]).is_none();
                if in_place {
                    p.operands.iter().skip(usize::from(script)).for_each(|w| self.write(w, state, chdir));
                }
            }
            "cp" | "mv" | "ln" => self.copy(name, &parse(args, &spec("tS", &["target-directory", "suffix"]), false), state, chdir),
            _ => {}
        }
    }

    /// cp、ln 的目的地；mv 另含來源。目的地是目錄時，實際寫入「目的地／來源名稱」。
    fn copy(&mut self, name: &str, p: &Parsed, state: &State, chdir: Option<&ShellWord>) {
        let given = p.value(&["t", "target-directory"]);
        let here = ShellWord(vec![Ch::new('.', false)]);
        let (dest, sources) = match (given, p.operands.split_last()) {
            (Some(dest), _) => (dest, &p.operands[..]),
            (None, Some((only, []))) if name == "ln" => (&here, std::slice::from_ref(only)),
            (None, Some((dest, sources))) => (dest, sources),
            (None, None) => return,
        };
        if name == "mv" {
            sources.iter().for_each(|w| self.write(w, state, chdir));
        }
        self.write(dest, state, chdir);
        let into = given.is_some() || sources.len() > 1 || dest.0.last().is_some_and(|c| c.c == '/');
        for dir in self.places(state, chdir) {
            let base = dir.clone().unwrap_or_else(|| PathBuf::from("/"));
            let target = tilde(dest, state.home.as_deref());
            if !into && !globs(&target, &base).is_some_and(|d| d.iter().any(|d| d.is_dir())) {
                continue;
            }
            for name in sources.iter().flat_map(|s| names_of(&tilde(s, state.home.as_deref()), &base)) {
                let mut full = dest.clone();
                full.0.extend(ShellWord::slash().0);
                full.0.extend(name.chars().map(|c| Ch::new(c, false)));
                if self.write.is_none() {
                    self.write = self.checker.write(&full, dir.as_deref(), state.home.as_deref());
                }
            }
        }
    }

    fn change_dir(&mut self, name: &str, args: &[ShellWord], state: &mut State, before: Op, after: Op) {
        state.moved = true;
        let old = state.dirs.clone();
        let args: Vec<_> = args.iter().skip_while(|a| a.text().starts_with('-') && a.text().len() > 1).collect();
        let to = args.first().map(|a| a.text());
        let back = name == "popd" || to.as_deref() == Some("-") || (name == "pushd" && to.is_none());
        let new = if back {
            if state.seen.is_empty() { vec![None] } else { state.seen.clone() }
        } else {
            let home = || state.home.as_ref().and_then(|h| h.to_str()).map(|h| ShellWord(h.chars().map(|c| Ch::new(c, false)).collect()));
            match args.first().map(|a| (*a).clone()).or_else(home) {
                Some(to) => old.iter().flat_map(|from| go(from, &to, state)).collect(),
                None => vec![None],
            }
        };
        add(&mut state.seen, &old);
        let exists = new.iter().all(|d| d.as_ref().is_some_and(|d| d.real.is_dir()));
        if before == Op::Pipe || matches!(after, Op::Pipe | Op::Background) {
            add(&mut state.dirs, &new); // 在子 shell 中執行，或整串在背景執行
            return;
        }
        state.dirs = Vec::new();
        add(&mut state.dirs, &new);
        if !exists || state.in_function || matches!(before, Op::And | Op::Or) {
            add(&mut state.if_failed, &old);
        }
        if state.depth > 0 {
            add(&mut state.if_skipped, &old);
        }
    }
}

/// 從 `from` 執行 `cd to` 之後可能的目錄。
fn go(from: &Place, to: &ShellWord, state: &State) -> Vec<Place> {
    let to = tilde(to, state.home.as_deref());
    let text = to.text();
    let absolute = text.starts_with('/');
    let plain_dot = text == "." || text == ".." || text.starts_with("./") || text.starts_with("../");
    if to.is_unknown() || to.is_wild() || text.contains('{') || (state.cdpath && !absolute && !plain_dot) {
        return vec![None];
    }
    let root = Dir { logical: "/".into(), real: "/".into() };
    let Some(from) = from.as_ref().or(absolute.then_some(&root)) else { return vec![None] };
    // shell 預設以記錄的路徑處理 `..`，`cd -P` 則以實際位置處理；兩者不同時都算
    let logical = lexical_normalize(&from.logical.join(&text));
    let mut out: Vec<Place> = Vec::new();
    for real in [resolve_path(&logical, Path::new("/")), resolve_path(Path::new(&text), &from.real)] {
        add(&mut out, &[real.map(|real| Dir { logical: logical.clone(), real })]);
    }
    out
}

/// 來源複製到目錄下之後的名稱；看不出來的略過。
fn names_of(source: &ShellWord, base: &Path) -> Vec<String> {
    let last = components(source).pop().filter(|l| !l.is_unknown());
    let Some(last) = last else { return Vec::new() };
    if !last.is_wild() {
        return Some(last.text()).filter(|n| n != "." && n != "..").into_iter().collect();
    }
    if source.is_unknown() {
        return Vec::new();
    }
    let paths = globs(source, base).unwrap_or_default();
    paths.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect()
}

/// 供 `wrapper` 略過開頭的變數設定。
pub(super) fn skip_assignments(words: &[ShellWord]) -> &[ShellWord] {
    let n = words.iter().take_while(|w| is_assignment(w)).count();
    &words[n..]
}
