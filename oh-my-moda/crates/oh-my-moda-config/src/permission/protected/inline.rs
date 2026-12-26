//! `sh -c '腳本'` 等內嵌腳本（REQ-289 f-3，D-194）：找出命令中的腳本，以相同規則走訪。
//!
//! 與做什麼判定無關：[`scripts`] 只找出腳本、引數與環境，走訪時呼叫同一個 [`Visitor`]。
//! 雙引號內的變數由外層先展開；看不出內容的部分以私人使用區的字元帶進腳本，解析後再換回來，
//! 內層才不會把它當成自己的變數，放在單引號內也看得出來。

use super::budget::Budget;
use super::command::base_name;
use super::expand::tilde;
use super::found::{Found, Tests, from_xargs};
use super::options::{parse, Spec};
use super::vars::{Choice, Environment};
use super::walk::{State, Visitor, MAX_DEPTH};
use super::wrapper::{unwrap, Unwrapped};
use super::{bash_only, later};
use crate::bash_script::{invocation, is_mark, is_shell, Ch, Invocation, Item, ShellKind, ShellWord, Simple, Source, FIRST_MARK, LAST_MARK, UNKNOWN};
use crate::permission_rules::bash::variants::Definitions;

/// 後面接著另一個命令的指令。只用來找出 shell；`xargs rm` 這類直接執行的刪除不判定（f-3）。
const CARRIERS: [(&str, Spec); 4] = [
    ("builtin", Spec { short: "", attached: "", long: &[] }),
    ("setsid", Spec { short: "", attached: "", long: &[] }),
    ("stdbuf", Spec { short: "ioe", attached: "", long: &["input", "output", "error"] }),
    ("xargs", Spec { short: "adEILnPs", attached: "eil", long: &["arg-file", "delimiter", "max-args", "max-chars", "max-procs", "process-slot-var"] }),
];

/// 一個內嵌腳本；內容尚未展開變數。
struct Script<'a> {
    /// 腳本，接著是 `$0`、`$1`…。
    words: &'a [ShellWord],
    /// 由命令名稱決定，不是目前使用的 shell。
    shell: ShellKind,
    env: &'a Environment,
    /// 外層 shell 的狀態；引數中的變數由它展開。
    outer: &'a State,
    /// 腳本開始時的狀態：目錄已套用 `env -C` 等選項。
    start: &'a State,
    /// 執行腳本的指令所在的總深度。
    depth: usize,
}

/// 外層展開變數之後，內層 shell 收到的文字。
struct Text {
    text: String,
    /// 看不出內容的部分；`text` 中以代號表示。
    marks: Vec<Ch>,
}

/// 供粗略比對的文字；看不出內容的部分以 `$` 表示。
fn plain<'a>(words: impl IntoIterator<Item = &'a ShellWord>) -> String {
    let mut out = String::new();
    for word in words {
        out.extend(word.0.iter().map(|ch| if ch.c == UNKNOWN || is_mark(ch.c) { '$' } else { ch.c }));
        out.push(' ');
    }
    out
}

/// 走訪 `cmd` 中的每一個內嵌腳本；`state` 是執行前的狀態，不會改變。
pub(super) fn run(visitor: &mut dyn Visitor, cmd: &Simple, state: &State) {
    let possible = |w: &ShellWord| is_shell(&base_name(&w.text())) || w.0.iter().any(|c| c.c == UNKNOWN || c.c == '{');
    if visitor.finished() || !cmd.words.iter().any(possible) {
        return;
    }
    match bash_only::script_words(cmd) {
        Some(words) => scripts(visitor, &words, &Environment::default(), (state, state), state.nest),
        None => unread(visitor, &bash_only::decoded_words(cmd), state),
    }
}

/// 太深而沒有走訪的命令。
pub(super) fn skip(visitor: &mut dyn Visitor, items: &[Item], state: &State) {
    fn collect(items: &[Item], out: &mut Vec<ShellWord>) {
        for item in items {
            match item {
                Item::Command(cmd) => {
                    out.extend(bash_only::decoded_words(cmd));
                    cmd.subs.iter().for_each(|sub| collect(sub, out));
                }
                Item::Group(inner) => collect(inner, out),
                Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
            }
        }
    }
    let mut words = Vec::new();
    collect(items, &mut words);
    unread(visitor, &words, state);
}

/// 沒有走訪的字詞；其中的變數先展開，刪除命令可能在外層的引數裡。
fn unread(visitor: &mut dyn Visitor, words: &[ShellWord], state: &State) {
    if visitor.finished() {
        return;
    }
    let choices = state.choices(words);
    let contents = choices.first().and_then(|choice| replace_all(state, words, choice, &state.budgets.skimmed));
    visitor.unread(&plain(words), contents.map(|words| plain(&words)).as_deref());
}

/// 找出並走訪 `words` 執行的內嵌腳本，包含 `find -exec`、`xargs` 等執行的；`depth` 是總深度。
/// 兩個狀態依序是展開引數的外層 shell，以及執行到這裡的（目錄可能不同）。
fn scripts(visitor: &mut dyn Visitor, words: &[ShellWord], env: &Environment, (outer, state): (&State, &State), depth: usize) {
    let Unwrapped::Command { name, args, chdir, env: more, .. } = unwrap(words) else { return };
    let shell = is_shell(&name);
    let carrier = CARRIERS.iter().find(|(n, _)| *n == name);
    if visitor.finished() || (!shell && name != "find" && carrier.is_none()) {
        return;
    }
    if depth > MAX_DEPTH {
        return unread(visitor, words, outer);
    }
    let merged = (!more.is_unchanged()).then(|| env.followed_by(more));
    let env = merged.as_ref().unwrap_or(env);
    let moved = chdir.is_some().then(|| {
        let mut moved = state.clone();
        moved.dirs = state.places(chdir.as_ref());
        moved
    });
    let state = moved.as_ref().unwrap_or(state);
    if let Some((_, spec)) = carrier {
        let p = parse(args, spec, true);
        // `--process-slot-var=NAME` 會設定變數；當成可能清除，不採用原本的內容
        let slotted = p.value(&["process-slot-var"]).is_some().then(|| {
            let mut slotted = env.clone();
            slotted.clear();
            slotted
        });
        let (rest, env) = (&args[args.len() - p.rest..], slotted.as_ref().unwrap_or(env));
        if name != "xargs" {
            return scripts(visitor, rest, env, (outer, state), depth + 1);
        }
        let default = p.has("i") || p.flags.iter().any(|f| f.starts_with("replace"));
        let mark = p.value(&["I"]).map(ShellWord::text).or_else(|| default.then(|| "{}".to_string()));
        // 接在最後的引數只影響直接執行的腳本；`xargs xargs …` 由內層的處理
        let inner = matches!(unwrap(rest), Unwrapped::Command { name, .. } if name == "xargs");
        if mark.is_none() && inner {
            return scripts(visitor, rest, env, (outer, state), depth + 1);
        }
        if !outer.budgets.scripts.take(rest.iter().map(|w| w.0.len() + 1).sum()) {
            return unread(visitor, rest, outer);
        }
        return scripts(visitor, &from_xargs(rest, mark.as_deref()), env, (outer, state), depth + 1);
    }
    let texts: Vec<String> = args.iter().map(ShellWord::text).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    if !shell {
        return find(visitor, args, &texts, env, (outer, state), depth);
    }
    if let Invocation::Script(at) = invocation(&name, &texts) {
        let shell = ShellKind::of_script(&name, &texts[..at]);
        Script { words: &args[at..], shell, env, outer, start: state, depth }.run(visitor);
    }
}

/// `find … -exec 命令 ;`；`-execdir` 在找到的項目所在的目錄執行，至少可能是起點。
fn find(visitor: &mut dyn Visitor, args: &[ShellWord], texts: &[&str], env: &Environment, (outer, state): (&State, &State), depth: usize) {
    let first = texts.iter().take_while(|t| matches!(**t, "-H" | "-L" | "-P")).count();
    let starts = texts[first..].iter().take_while(|t| !t.starts_with(['-', '(', '!'])).count();
    let mut below = None;
    let mut tests = Tests::default();
    let (mut at, mut seen) = (0, first + starts);
    while at < args.len() {
        let action = texts[at];
        at += 1;
        if !matches!(action, "-exec" | "-execdir" | "-ok" | "-okdir") {
            continue;
        }
        let ends = |i: &usize| texts[*i] == ";" || (texts[*i] == "+" && texts[*i - 1] == "{}");
        let end = (at..args.len()).find(ends).unwrap_or(args.len());
        let state = if action.ends_with("dir") {
            below.get_or_insert_with(|| {
                let mut state = state.clone();
                state.also_from(&args[first..first + starts]);
                state
            })
        } else {
            state
        };
        let command = &args[at..end];
        tests.add(texts.get(seen..at - 1).unwrap_or_default());
        seen = end;
        let found = Found::new(&args[first..first + starts], &tests);
        match found.commands(command, &|len| outer.budgets.scripts.take(len)) {
            None => unread(visitor, command, outer),
            Some(commands) if commands.is_empty() => scripts(visitor, command, env, (outer, state), depth + 1),
            Some(commands) => commands.iter().for_each(|words| scripts(visitor, words, env, (outer, state), depth + 1)),
        }
        at = end;
    }
}

impl Script<'_> {
    fn run(&self, visitor: &mut dyn Visitor) {
        let outer = self.outer;
        let words: Vec<_> = self.words.iter().map(|w| tilde(w, outer.home.as_deref())).collect();
        let mut choices = outer.choices(&words);
        // `$PWD` 由外層展開，不受 `env -C` 影響；從嚴，兩個目錄都判定
        for choice in if std::ptr::eq(outer, self.start) { Vec::new() } else { self.start.choices(&words) } {
            if !choices.contains(&choice) {
                choices.push(choice);
            }
        }
        for choice in choices {
            if visitor.finished() {
                return;
            }
            let Some(expanded) = self.expand(&words, &choice) else {
                // 判斷是否含刪除時也要看引數：腳本可能只有 `$1`
                let contents = replace_all(outer, &words, &choice, &outer.budgets.skimmed);
                visitor.unread(&plain(self.words), contents.map(|words| plain(&words)).as_deref());
                continue;
            };
            // 外層展開之後，第一個字詞才是腳本
            let mut expanded = expanded.into_iter().map(outside);
            let Some(script) = expanded.next() else { continue };
            let args: Vec<ShellWord> = expanded.collect();
            let contents = || plain(std::iter::once(&script).chain(&args));
            let text = Text::new(&script);
            let defs = Definitions::for_expanded(&self.env.assigned, &args, &outer.defs);
            let state = self.start.inner_shell(outer.vars.inherited(self.env, args.clone()), defs, self.depth + 1);
            let unread = later::visit_from(visitor, &text.text, self.shell, &state, &|items| text.restore(items));
            if unread.removal.is_some() {
                visitor.unread(&plain([&script]), None);
            } else if unread.command {
                visitor.unread(&plain([&script]), Some(&contents()));
            }
        }
    }

    /// 外層展開後的腳本與引數；總深度或總長度（含環境變數）超過上限時回 `None`。
    fn expand(&self, words: &[ShellWord], choice: &Choice) -> Option<Vec<ShellWord>> {
        let outer = self.outer;
        let budget = &outer.budgets.scripts;
        // 每個腳本另計固定的成本；展開時只計多出來的長度
        let len = 100 + words.iter().map(|w| w.0.len()).sum::<usize>();
        let fits = self.depth < MAX_DEPTH && budget.take(len) && budget.take(outer.vars.inherited_len(self.env));
        fits.then(|| replace_all(outer, words, choice, budget)).flatten()
    }
}

/// 展開每一個字詞；`budget` 不夠時回 `None`。
fn replace_all(state: &State, words: &[ShellWord], choice: &Choice, budget: &Budget) -> Option<Vec<ShellWord>> {
    let mut out = Vec::with_capacity(words.len());
    for word in words {
        out.extend(state.vars.replace(word, choice, budget)?);
    }
    Some(out)
}

/// 外層的變數不能當成內層的同名變數。
fn outside(word: ShellWord) -> ShellWord {
    let rename = |mut ch: Ch| {
        if let Some(Source::Variable { name, .. }) = &mut ch.source {
            name.clear();
        }
        ch
    };
    ShellWord(word.0.into_iter().map(rename).collect())
}

impl Text {
    fn new(script: &ShellWord) -> Self {
        let mut new = Text { text: String::new(), marks: Vec::new() };
        for ch in &script.0 {
            if ch.c != UNKNOWN {
                new.text.push(ch.c);
                continue;
            }
            let next = FIRST_MARK + new.marks.len() as u32;
            // 太多時解析後仍是看不出內容的字元
            new.text.push(char::from_u32(next).filter(|_| next <= LAST_MARK).unwrap_or(UNKNOWN));
            new.marks.push(ch.clone());
        }
        new
    }

    fn mark(&self, c: char) -> Option<&Ch> {
        self.marks.get((c as u32).checked_sub(FIRST_MARK)? as usize)
    }

    /// 把解析結果中的代號換回看不出內容的展開。
    fn restore(&self, items: &mut [Item]) {
        if self.marks.is_empty() {
            return;
        }
        for item in items {
            match item {
                Item::Command(cmd) => {
                    for ch in cmd.words.iter_mut().chain(&mut cmd.reads).chain(&mut cmd.writes).flat_map(|w| &mut w.0) {
                        if let Some(mark) = self.mark(ch.c) {
                            (ch.c, ch.source) = (UNKNOWN, mark.source.clone());
                        }
                    }
                    cmd.subs.iter_mut().for_each(|sub| self.restore(sub));
                }
                Item::Group(inner) => self.restore(inner),
                Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
            }
        }
    }
}
