//! deny、ask 的比對（FR-153-29、32）：任一段符合就生效，盡量多比對。

mod later;

use std::collections::HashSet;
use std::rc::Rc;

use later::Later;

use super::evaluated::{code, computes, deferred, names_special, operands, reevaluates};
use super::prefix::restrict_positions;
use super::segment::{base_name, is_complete, join, readings, rough, text_from, unquoted};
use super::variants::{variants, Definitions, Scripts};
use super::Pattern;
use crate::bash_script::{is_shell, Heading, Item, Reading, Redirect, ShellKind, Simple, Token, UNKNOWN};
use crate::permission::protected::expand;

/// 內層命令（`bash -c`、`find -exec`、`env -S`）最多看幾層；更深時視為看不懂。
pub(super) const MAX_DEPTH: usize = 8;

/// 一個命令要比對的所有文字；deny 與 ask 共用同一份。
#[derive(Default)]
pub(super) struct Texts {
    pub(super) shell: ShellKind,
    /// 之後才計算或執行的文字。
    later: Later,
    /// 整串命令。
    whole: Vec<String>,
    /// 每一段的各種寫法。
    parts: Vec<String>,
    /// 無法完整解析：沒有命中時不能確定命令不受限制。
    pub unclear: bool,
    /// 目前這一層已知的變數。
    pub(super) defs: Rc<Definitions>,
    /// 內層腳本還可以解析的總長度；每一層都可能重複解析同樣的內容。
    left: usize,
    /// 目前在第幾層腳本。
    depth: usize,
    /// 目前的字詞是拆開或粗略切段的結果；受保護路徑的判定不會走訪其中的 `-c` 腳本。
    pub(super) loose: bool,
    /// `-c` 腳本由呼叫端逐一走訪，不在這裡往下看；否則每一層都重複一次，巢狀時成倍增加。
    pub(super) shallow: bool,
    /// 供受保護路徑等判定使用：`-c` 腳本中的變數由呼叫端以實際內容代換，不必當成可能執行任何文字；也不需要規則比對用的文字。
    walked: bool,
}

/// 之後才計算或執行的文字中找到的命令；不在 [`Reading`] 內，受保護路徑等判定需要另外檢查。
#[derive(Debug, Default)]
pub(crate) struct Hidden {
    pub items: Vec<Vec<Item>>,
    /// 解析不了、但看得出可能執行 `rm`、`rmdir` 的文字。
    pub removal: Option<String>,
    /// 內容太多，沒有檢查完。
    pub gave_up: bool,
    /// 可能由 bash 以外的 shell 執行。
    pub posix: bool,
    /// 已經看過的腳本與文字；內容相同的 `-c` 腳本不必再看一次。
    pub searched: HashSet<String>,
}

/// `command` 之後才計算或執行的命令。`script` 表示 `command` 本身是 `-c` 腳本：最外層已經看過每一層的文字，
/// 這裡只看這一層。
pub(crate) fn hidden(command: &str, readings: &[Reading], shell: ShellKind, script: bool) -> Hidden {
    collected(command, readings, Texts { shell, shallow: script, walked: true, ..Texts::default() }).later.into_hidden()
}

/// 這一個命令本身是否會計算或執行其他地方的文字；不含其中的命令替換。
pub(crate) fn runs_text(cmd: &Simple) -> bool {
    let words = &cmd.written.words;
    // `((…))` 沒有字詞
    (words.is_empty() && cmd.written.redirects.is_empty())
        || words.iter().any(|w| computes(&w.raw))
        || restrict_positions(words).at.iter().any(|at| {
            let (words, code) = (&words[*at..], code(&words[*at..], &Definitions::default()));
            code.anything || code.text.is_some() || reevaluates(words) || !deferred(words).is_empty()
        })
}

/// 整串命令與每一段的文字。整串一定要比對：以前擋得住的命令不得因為改成逐段而放行。
pub(super) fn texts(command: &str, readings: &[Reading], shell: ShellKind) -> Texts {
    collected(command, readings, Texts { shell, ..Texts::default() })
}

fn collected(command: &str, readings: &[Reading], mut texts: Texts) -> Texts {
    // 沒有往下看的腳本，走訪端會自己看
    texts.left = if texts.walked { command.len() } else { 8 * command.len() } + 10_000;
    texts.whole.push(command.to_string());
    if command.trim() != command {
        texts.whole.push(command.trim().to_string());
    }
    // 之後才執行的文字可能用到任何一種讀法中的變數
    let all = readings.iter().fold(texts.defs.clone(), |defs, reading| Definitions::collect(&reading.items, &defs));
    if let [only] = readings {
        // 只有一種讀法時，變數與上面收集的相同
        texts.read_items(command, std::slice::from_ref(only), Some(&all));
    } else {
        texts.read(command, readings);
    }
    texts.defs = all;
    // 反斜線加換行會先被去掉（同 `readings`）
    let joined = command.contains("\\\n").then(|| command.replace("\\\n", ""));
    let whole: Vec<String> = [Some(command.to_string()), joined].into_iter().flatten().collect();
    texts.search_later(&whole);
    texts
}

impl Texts {
    /// 第一條命中的規則，以及命中的那一段（整串命令時沒有）。
    pub fn first_hit<'r>(&self, patterns: &[Pattern<'r>]) -> Option<(&'r str, Option<&str>)> {
        patterns.iter().find_map(|p| {
            if p.text.is_none() {
                return Some((p.rule, None));
            }
            // 先找段，說明才指得出是哪一段
            let part = self.parts.iter().find(|text| p.matches(text));
            let hit = part.is_some() || self.whole.iter().any(|text| p.matches(text));
            hit.then(|| (p.rule, part.map(String::as_str)))
        })
    }

    /// 比對 `text` 的每一種解讀。
    fn read(&mut self, text: &str, readings: &[Reading]) {
        self.read_items(text, readings, None);
    }

    /// `defs` 是已經收集好的變數；沒有時每一種讀法各自收集。
    fn read_items(&mut self, text: &str, readings: &[Reading], defs: Option<&Rc<Definitions>>) {
        let (mut unparsed, mut broken) = (false, false);
        let outer = self.defs.clone();
        for reading in readings {
            self.defs = defs.cloned().unwrap_or_else(|| Definitions::collect(&reading.items, &outer));
            self.walk(&reading.items);
            unparsed |= reading.parsed.is_err();
            broken |= !is_complete(&reading.items);
        }
        self.unclear |= unparsed || broken;
        if unparsed {
            self.fragment(text);
        } else if broken {
            self.rough(text);
        }
        self.defs = outer;
    }

    fn rough(&mut self, text: &str) {
        rough(text).for_each(|words| self.loose_words(&words, &[], self.depth));
    }

    /// 不是原本就分好的字詞，例如 `env -S` 拆開後或粗略切段的結果。
    fn loose_words(&mut self, words: &[Token], redirects: &[Redirect], depth: usize) {
        let outer = std::mem::replace(&mut self.loose, true);
        self.words(words, redirects, depth);
        self.loose = outer;
    }

    /// 由 `shell` 執行的內層腳本；`unknown` 表示內容含變數等展開，保留原文比對，但不能確定不受限制。
    pub(super) fn script(&mut self, text: &str, unknown: bool, defs: Rc<Definitions>, depth: usize, shell: ShellKind) {
        self.unclear |= unknown;
        // 同一個命令的每一種寫法都會走到這裡，腳本多半相同
        if !self.later.searched(text) && self.walked {
            return;
        }
        let left = self.left.checked_sub(text.len());
        let Some(left) = left.filter(|_| depth < MAX_DEPTH) else {
            self.later.not_searched(text); // 留給走訪端看
            self.unclear = true;
            return;
        };
        self.left = left;
        self.later.posix(shell);
        let outer = (std::mem::replace(&mut self.defs, defs), std::mem::replace(&mut self.depth, depth + 1), std::mem::replace(&mut self.shell, shell));
        self.read(text, &readings(text, shell));
        (self.defs, self.depth, self.shell) = outer;
    }

    /// 只有名稱的命令。
    pub(super) fn path(&mut self, path: &str) {
        self.spellings(&[Token { raw: path.to_string(), plain: path.to_string(), expansions: Vec::new() }]);
    }

    fn walk(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Command(cmd) => {
                    cmd.subs.iter().for_each(|sub| self.walk(sub));
                    self.command(cmd);
                }
                Item::Group(inner) => self.walk(inner),
                Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
            }
        }
    }

    fn command(&mut self, cmd: &Simple) {
        let words = &cmd.written.words;
        let redirects = &cmd.written.redirects;
        let heading = match &cmd.written.heading {
            Some(Heading::For(words) | Heading::Select(words) | Heading::Case(words)) => words.as_slice(),
            None | Some(Heading::Condition | Heading::Heredoc) => &[],
        };
        for token in words.iter().chain(heading).chain(redirects.iter().map(|r| &r.target)) {
            self.later.computes |= names_special(&token.plain);
            self.later.remember(token);
        }
        let positions = self.words(words, redirects, self.depth);
        if let Some(expanded) = expand::expanded(&cmd.words) {
            let token = |text: String| Token { raw: text.clone(), plain: text, expansions: Vec::new() };
            let tokens: Vec<Token> = expanded.words.iter().map(|w| token(w.text().replace(UNKNOWN, "$"))).collect();
            // 不知道會執行哪個命令；只是引數時不影響
            self.unclear |= self.words(&tokens, &[], self.depth).iter().any(|at| expanded.unknown.contains(at));
        }
        let others = variants(cmd, &self.defs, if self.walked { Scripts::Searched } else { Scripts::Written });
        self.unclear |= others.gave_up;
        self.later.gave_up(others.gave_up);
        for list in others.lists {
            let words: Vec<Token> = list.into_iter().map(|(_, token)| token).collect();
            self.words(&words, redirects, self.depth);
        }
        if cmd.written.redirects.is_empty() {
            return;
        }
        // 只有重新導向時沒有命令位置
        for at in positions.into_iter().chain(words.is_empty().then_some(0)).filter(|_| !self.walked) {
            self.parts.push(text_from(cmd, at));
        }
        // dash 沒有 `&>`：`a &>f b` 是在背景執行 `a`，再執行 `>f b`
        if self.shell == ShellKind::Bash {
            return;
        }
        let mut from = 0;
        for redirect in cmd.written.redirects.iter().filter(|r| r.op.starts_with("&>")) {
            self.words(&words[from..redirect.at], &[], self.depth);
            from = redirect.at;
        }
        if from > 0 {
            self.words(&words[from..], &[], self.depth);
        }
    }

    /// 去除各層前綴前後的文字，以及其中執行的命令；回傳命令位置。`depth` 是內層命令的層數。
    pub(super) fn words(&mut self, words: &[Token], redirects: &[Redirect], depth: usize) -> Vec<usize> {
        let found = restrict_positions(words);
        self.unclear |= found.gave_up;
        for at in &found.at {
            self.spellings(&words[*at..]);
            for operand in operands(&words[*at..]) {
                self.evaluated(&operand.plain);
            }
            self.later.computes |= reevaluates(&words[*at..]);
            for code in deferred(&words[*at..]) {
                self.deferred(code);
            }
            // 走訪端要找的是命令本身，`eval "$x"` 一律視為無法得知
            let code = if self.walked { code(&words[*at..], &Definitions::default()) } else { code(&words[*at..], &self.defs) };
            let own_script = code.text.is_some() && self.walked && !self.loose && words.get(*at).is_some_and(|w| is_shell(base_name(&w.plain)));
            self.later.executes |= code.anything && !own_script;
            let shell = words.get(*at).map(|w| base_name(&w.plain)).filter(|name| is_shell(name));
            if code.anything && shell.is_some_and(|name| name != "bash") {
                self.later.posix(ShellKind::Sh);
            }
            // `-c` 腳本由 `inner` 比對，受保護路徑的判定也會以實際的引數與目錄走訪（D-194）
            code.text.filter(|_| shell.is_none() || self.loose).into_iter().for_each(|text| self.later.add_code(text));
            self.later.printed(&words[*at..]);
        }
        if let Some(last) = found.at.last() {
            self.inner(words, *last, redirects, depth);
        }
        if let Some(command) = found.split {
            if depth < MAX_DEPTH {
                self.loose_words(&command, redirects, depth + 1);
            } else {
                self.unclear = true;
            }
        }
        found.at
    }

    /// 同一個命令的各種寫法：原文、去引號、去目錄。
    fn spellings(&mut self, words: &[Token]) {
        let Some((first, rest)) = words.split_first().filter(|_| !self.walked) else { return };
        let raw = join(words.iter().map(|w| w.raw.as_str()));
        let base = base_name(&first.plain);
        if base == first.raw && words.iter().all(|w| w.raw == w.plain) {
            self.parts.push(raw);
            return;
        }
        let rests = [join(rest.iter().map(|w| w.raw.as_str())), join(rest.iter().map(|w| w.plain.as_str()))];
        let mut found = vec![raw.clone()];
        for head in [first.plain.as_str(), base] {
            for rest in &rests {
                found.push(if words.len() == 1 { head.to_string() } else { format!("{head} {rest}") });
            }
        }
        // 反引號內的 `\"` 會再去除一層；全部去除最寬
        let bare = unquoted(&raw);
        let name = bare.split(' ').next().unwrap_or_default();
        found.push(format!("{}{}", base_name(name), &bare[name.len()..]));
        found.sort();
        found.dedup();
        self.parts.append(&mut found);
    }
}
