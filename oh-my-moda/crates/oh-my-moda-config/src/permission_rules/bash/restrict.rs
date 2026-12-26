//! deny、ask 的比對（FR-153-29、32）：任一段符合就生效，盡量多比對。

use std::rc::Rc;

use super::prefix::restrict_positions;
use super::segment::{base_name, is_complete, join, readings, rough, text_from, unquoted, Reading};
use super::variants::{variants, Definitions, Scripts};
use super::Pattern;
use crate::bash_script::{Item, Redirect, Simple, Token};

/// 內層命令（`bash -c`、`find -exec`、`env -S`）最多看幾層；更深時視為看不懂。
pub(super) const MAX_DEPTH: usize = 8;

/// 一個命令要比對的所有文字；deny 與 ask 共用同一份。
#[derive(Default)]
pub(super) struct Texts {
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
}

/// 整串命令與每一段的文字。整串一定要比對：以前擋得住的命令不得因為改成逐段而放行。
pub(super) fn texts(command: &str, readings: &[Reading]) -> Texts {
    let mut texts = Texts { left: 8 * command.len() + 10_000, ..Texts::default() };
    texts.whole.push(command.to_string());
    if command.trim() != command {
        texts.whole.push(command.trim().to_string());
    }
    texts.read(command, readings);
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
        let mut broken = false;
        let outer = self.defs.clone();
        for reading in readings {
            self.defs = Definitions::collect(&reading.items, &outer);
            self.walk(&reading.items);
            broken |= reading.parsed.is_err() || !is_complete(&reading.items);
        }
        if broken {
            self.unclear = true;
            for words in rough(text) {
                self.words(&words, &[], self.depth);
            }
        }
        self.defs = outer;
    }

    /// 內層腳本；`unknown` 表示內容含變數等展開，保留原文比對，但不能確定不受限制。
    pub(super) fn script(&mut self, text: &str, unknown: bool, defs: Rc<Definitions>, depth: usize) {
        self.unclear |= unknown;
        let left = self.left.checked_sub(text.len());
        let Some(left) = left.filter(|_| depth < MAX_DEPTH) else {
            self.unclear = true;
            return;
        };
        self.left = left;
        let outer = (std::mem::replace(&mut self.defs, defs), std::mem::replace(&mut self.depth, depth + 1));
        self.read(text, &readings(text));
        (self.defs, self.depth) = outer;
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
        let positions = self.words(words, redirects, self.depth);
        let others = variants(cmd, &self.defs, Scripts::Written);
        self.unclear |= others.gave_up;
        for list in others.lists {
            let words: Vec<Token> = list.into_iter().map(|(_, token)| token).collect();
            self.words(&words, redirects, self.depth);
        }
        if cmd.written.redirects.is_empty() {
            return;
        }
        // 只有重新導向時沒有命令位置
        for at in positions.into_iter().chain(words.is_empty().then_some(0)) {
            self.parts.push(text_from(cmd, at));
        }
        // dash 沒有 `&>`：`a &>f b` 是在背景執行 `a`，再執行 `>f b`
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
        }
        if let Some(last) = found.at.last() {
            self.inner(words, *last, redirects, depth);
        }
        if let Some(command) = found.split {
            if depth < MAX_DEPTH {
                self.words(&command, redirects, depth + 1);
            } else {
                self.unclear = true;
            }
        }
        found.at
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
