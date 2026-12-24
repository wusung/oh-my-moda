//! 走訪 Bash 命令的每一段，追蹤 `cd` 之後可能的目錄與變數；每段做什麼由 [`Visitor`] 判定。
//!
//! 無法確定某個 `cd` 是否執行時，同時保留變更前後的目錄，由判定端逐一檢查。

use std::path::{Path, PathBuf};

use super::expand::{expanded, tilde};
use super::vars::Vars;
use super::wrapper::{unwrap, Unwrapped};
use super::command::base_name;
use crate::bash_script::{Ch, Item, Op, ShellWord, Simple, Token};
use crate::permission::lexical_normalize;
use crate::permission::resolve::resolve_path;

/// 對每段命令的判定；`state` 是該段執行前的狀態。
pub(in crate::permission) trait Visitor {
    /// 一段命令的重新導向；在該段的變數設定生效之前呼叫。
    fn redirects(&mut self, cmd: &Simple, state: &State);
    /// 去掉包裝後的指令（不含 `cd`、`pushd`、`popd`）；`chdir` 是 `env -C`、`sudo -D` 指定的目錄。
    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>);
    /// 無法得知要執行什麼（`env -S`）。
    fn opaque(&mut self, cmd: &Simple);
}

/// 命令執行時的目錄：`logical` 是 shell 記錄的路徑，`real` 是實際位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::permission) struct Dir {
    pub logical: PathBuf,
    pub real: PathBuf,
}

/// `None` 表示無法得知。
pub(in crate::permission) type Place = Option<Dir>;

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
pub(in crate::permission) struct State {
    pub dirs: Vec<Place>,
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
    pub moved: bool,
    depth: usize,
    in_function: bool,
    pub home: Option<PathBuf>,
    cdpath: bool,
    pub vars: Vars,
}

impl State {
    /// 從 session 的目前目錄開始。
    pub fn new(cwd: &Path, home: Option<&Path>) -> State {
        let here = vec![Some(Dir { logical: cwd.to_path_buf(), real: cwd.to_path_buf() })];
        State {
            dirs: here.clone(),
            if_failed: Vec::new(),
            if_skipped: Vec::new(),
            list_start: here,
            vars_start: Vars::default(),
            seen: Vec::new(),
            moved: false,
            depth: 0,
            in_function: false,
            home: home.map(Path::to_path_buf),
            cdpath: false,
            vars: Vars::default(),
        }
    }

    /// 命令可能的執行目錄；`chdir` 是 `env -C`、`sudo -D` 指定的目錄。
    pub fn places(&self, chdir: Option<&ShellWord>) -> Vec<Place> {
        let Some(to) = chdir else { return self.dirs.clone() };
        self.dirs.iter().flat_map(|from| go(from, to, self)).collect()
    }

    /// 不知道何時執行的命令所用的狀態：可能在 `places` 任一個目錄，變數的內容無法得知。
    pub fn at_any_time(mut self, places: &[Place]) -> State {
        add(&mut self.dirs, places);
        self.vars.forget_values();
        self
    }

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

/// 依執行順序走訪每一段命令。
pub(in crate::permission) fn run<V: Visitor>(visitor: &mut V, items: &[Item], state: &mut State) {
    let mut before = Op::Seq;
    for (i, item) in items.iter().enumerate() {
        match item {
            Item::Command(cmd) => {
                let after = items[i + 1..].iter().find_map(|i| if let Item::Op(op) = i { Some(*op) } else { None });
                simple(visitor, cmd, state, before, after.unwrap_or(Op::Seq));
            }
            Item::Group(inner) => run(visitor, inner, &mut state.subshell()),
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

/// 去掉包裝後，指令名稱是第幾個字詞。
fn command_word(words: &[ShellWord]) -> Option<usize> {
    match unwrap(words) {
        Unwrapped::Command { args, .. } => Some(words.len() - args.len() - 1),
        Unwrapped::Opaque | Unwrapped::Nothing => None,
    }
}

/// 以 `$'…'` 寫成的部分換成實際的字元：`$'rm' -rf /` 就是 `rm -rf /`，`> $'.git/x'` 會寫入 `.git/x`。
/// `rm` 的引數不換，仍當成看不出內容的刪除目標。
fn decoded(cmd: &Simple) -> Option<Simple> {
    let written = &cmd.written;
    if !written.words.iter().chain(written.redirects.iter().map(|r| &r.target)).any(|t| t.decoded().is_some()) {
        return None;
    }
    let mut out = cmd.clone();
    for redirect in &written.redirects {
        let Some(target) = redirect.target.decoded() else { continue };
        if matches!(redirect.op, "<" | "<>") {
            out.reads.push(target.clone());
        }
        if redirect.op.contains('>') {
            out.writes.push(target);
        }
    }
    let word = |at: usize| written.words.get(at).and_then(Token::decoded);
    while let Some(at) = command_word(&out.words).filter(|at| out.words[*at].is_unknown()) {
        let Some(name) = word(at) else { break };
        out.words[at] = name;
    }
    // 指令之前的變數指定不換：整個換掉就不再是指定
    if let Some(name) = command_word(&out.words).filter(|at| !matches!(base_name(&out.words[*at].text()).as_str(), "rm" | "rmdir")) {
        for at in name + 1..out.words.len() {
            out.words[at] = word(at).unwrap_or_else(|| out.words[at].clone());
        }
    }
    Some(out)
}

fn simple<V: Visitor>(visitor: &mut V, cmd: &Simple, state: &mut State, before: Op, after: Op) {
    for sub in &cmd.subs {
        run(visitor, sub, &mut state.subshell());
    }
    let decoded = decoded(cmd);
    let cmd = decoded.as_ref().unwrap_or(cmd);
    visitor.redirects(cmd, state);
    for word in cmd.words.iter().map(ShellWord::text) {
        // `HOME=…`、`export HOME=…`、`unset HOME`、`read HOME` 之後 `~` 無法得知
        match word.split(['=', '+']).next().unwrap_or_default() {
            "HOME" => state.home = None,
            "CDPATH" => state.cdpath = true,
            _ => {}
        }
    }
    // `{rm,-rf,/}` 展開後才看得出命令；引數中的大括號由判定端展開
    let braced = command_word(&cmd.words).filter(|at| cmd.words[*at].0.iter().any(|c| c.bare && c.c == '{')).and_then(|_| expanded(&cmd.words));
    if braced.as_ref().is_some_and(|b| command_word(&b.words).is_some_and(|at| b.unknown.contains(&at))) {
        visitor.opaque(cmd);
    }
    match unwrap(braced.as_ref().map_or(&cmd.words, |b| &b.words)) {
        Unwrapped::Command { name, args, chdir, in_shell } => match name.as_str() {
            "cd" | "pushd" | "popd" if in_shell => change_dir(&name, args, state, before, after),
            _ => visitor.command(&name, args, state, chdir.as_ref()),
        },
        Unwrapped::Opaque => visitor.opaque(cmd),
        Unwrapped::Nothing => {}
    }
    let certain = before == Op::Seq && !matches!(after, Op::Pipe | Op::Background) && state.depth == 0 && !state.in_function;
    state.vars.observe(&cmd.words, certain);
}

fn change_dir(name: &str, args: &[ShellWord], state: &mut State, before: Op, after: Op) {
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
