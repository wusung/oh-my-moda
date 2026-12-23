//! deny、ask 的比對（FR-153-29、32）：任一段符合就生效，盡量多比對。

use super::prefix::restrict_positions;
use super::evaluated::{has_substitution, operands};
use super::segment::{base_name, is_complete, join, rough, text_from, unquoted};
use super::Pattern;
use crate::bash_script::{substitutions, Item, Reading, ShellKind, ShellWord, Simple, Token, UNKNOWN};
use crate::permission::protected::expand::braces;

/// 一個命令要比對的所有文字；deny 與 ask 共用同一份。
#[derive(Default)]
pub(super) struct Texts {
    shell: ShellKind,
    /// 已經另外解析的引數長度。
    evaluated_chars: usize,
    /// 整串命令。
    whole: Vec<String>,
    /// 每一段的各種寫法。
    parts: Vec<String>,
    /// 無法完整解析：沒有命中時不能確定命令不受限制。
    pub unclear: bool,
}

/// 整串命令與每一段的文字。整串一定要比對：以前擋得住的命令不得因為改成逐段而放行。
pub(super) fn texts(command: &str, readings: &[Reading], shell: ShellKind) -> Texts {
    let mut texts = Texts { shell, ..Texts::default() };
    texts.whole.push(command.to_string());
    if command.trim() != command {
        texts.whole.push(command.trim().to_string());
    }
    for reading in readings {
        texts.walk(&reading.items);
        texts.unclear |= reading.parsed.is_err() || !is_complete(&reading.items);
    }
    if texts.unclear {
        for words in rough(command) {
            texts.words(&words, 0);
        }
    }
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
        let positions = self.words(words, 0);
        if let Some(expanded) = brace_expanded(&cmd.words) {
            self.words(&expanded, 0);
        }
        if cmd.written.redirects.is_empty() {
            return;
        }
        // 只有重新導向時沒有命令位置
        for at in positions.into_iter().chain(words.is_empty().then_some(0)) {
            self.parts.push(text_from(cmd, at));
        }
        // dash 沒有 `&>`：`a &>f b` 是在背景執行 `a`，再執行 `>f b`
        if self.shell == ShellKind::Bash {
            return;
        }
        let mut from = 0;
        for redirect in cmd.written.redirects.iter().filter(|r| r.op.starts_with("&>")) {
            self.words(&words[from..redirect.at], 0);
            from = redirect.at;
        }
        if from > 0 {
            self.words(&words[from..], 0);
        }
    }

    /// 去除各層前綴前後的文字；回傳命令位置。`depth` 是 `env -S` 的層數。
    fn words(&mut self, words: &[Token], depth: usize) -> Vec<usize> {
        const MAX_SPLITS: usize = 8;
        let found = restrict_positions(words);
        self.unclear |= found.gave_up;
        for at in &found.at {
            self.spellings(&words[*at..]);
            for operand in operands(&words[*at..]) {
                self.evaluated(&operand.plain);
            }
        }
        if let Some(command) = found.split {
            if depth < MAX_SPLITS {
                self.words(&command, depth + 1);
            } else {
                self.unclear = true;
            }
        }
        found.at
    }

    /// bash 會再計算一次的引數，其中的命令替換即使在單引號內也會執行（FR-320-09）。
    fn evaluated(&mut self, text: &str) {
        // 巢狀時同樣的內容會解析多次，限制總量
        const MAX_CHARS: usize = 50_000;
        if !has_substitution(text) {
            return;
        }
        self.evaluated_chars += text.len();
        if self.evaluated_chars > MAX_CHARS {
            self.unclear = true;
            return;
        }
        let (subs, done) = substitutions(text);
        self.unclear |= done.is_err();
        subs.iter().for_each(|sub| self.walk(sub));
    }

    /// 同一個命令的各種寫法：原文、去引號、去目錄。
    fn spellings(&mut self, words: &[Token]) {
        let Some((first, rest)) = words.split_first() else { return };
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

/// bash 展開大括號之後的字詞：`{touch,x}` 會執行 `touch x`。沒有大括號時回傳 `None`。
fn brace_expanded(words: &[ShellWord]) -> Option<Vec<Token>> {
    const MAX_WORDS: usize = 1_000;
    let has = |c: char| words.iter().any(|w| w.0.iter().any(|ch| ch.bare && ch.c == c));
    if !has('{') || !has(',') {
        return None;
    }
    let mut out = Vec::new();
    for word in words {
        // 太多時後面的字詞不再展開；命令名稱在最前面
        let expanded = if out.len() < MAX_WORDS { braces(word) } else { vec![word.clone()] };
        out.extend(expanded.iter().rev().filter(|w| !w.0.is_empty()).map(|w| {
            let text = w.text().replace(UNKNOWN, "$");
            Token { raw: text.clone(), plain: text, expansions: Vec::new() }
        }));
    }
    Some(out)
}
