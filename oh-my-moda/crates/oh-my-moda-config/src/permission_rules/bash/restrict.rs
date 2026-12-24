//! deny、ask 的比對（FR-153-29、32）：任一段符合就生效，盡量多比對。

mod later;

use later::Later;

use super::evaluated::{code, computes, deferred, names_special, operands, reevaluates};
use super::prefix::restrict_positions;
use super::segment::{base_name, is_complete, join, rough, text_from, unquoted};
use super::Pattern;
use crate::bash_script::{Heading, Item, Reading, ShellKind, Simple, Token, UNKNOWN};
use crate::permission::protected::expand;

/// 一個命令要比對的所有文字；deny 與 ask 共用同一份。
#[derive(Default)]
pub(super) struct Texts {
    shell: ShellKind,
    /// 之後才計算或執行的文字。
    later: Later,
    /// 整串命令。
    whole: Vec<String>,
    /// 每一段的各種寫法。
    parts: Vec<String>,
    /// 無法完整解析：沒有命中時不能確定命令不受限制。
    pub unclear: bool,
}

/// 之後才計算或執行的文字中找到的命令；不在 [`Reading`] 內，受保護路徑等判定需要另外檢查。
#[derive(Debug, Default)]
pub(crate) struct Hidden {
    pub items: Vec<Vec<Item>>,
    /// 解析不了、但看得出可能執行 `rm`、`rmdir` 的文字。
    pub removal: Option<String>,
    /// 內容太多，沒有檢查完。
    pub gave_up: bool,
}

/// `command` 之後才計算或執行的命令。
pub(crate) fn hidden(command: &str, readings: &[Reading], shell: ShellKind) -> Hidden {
    texts(command, readings, shell).later.into_hidden()
}

/// 這一個命令本身是否會計算或執行其他地方的文字；不含其中的命令替換。
pub(crate) fn runs_text(cmd: &Simple) -> bool {
    let words = &cmd.written.words;
    // `((…))` 沒有字詞
    (words.is_empty() && cmd.written.redirects.is_empty())
        || words.iter().any(|w| computes(&w.raw))
        || restrict_positions(words).at.iter().any(|at| {
            let (words, code) = (&words[*at..], code(&words[*at..]));
            code.anything || code.text.is_some() || reevaluates(words) || !deferred(words).is_empty()
        })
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
    if readings.iter().any(|r| r.parsed.is_err()) {
        texts.fragment(command);
    } else if texts.unclear {
        for words in rough(command) {
            texts.words(&words, 0);
        }
    }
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
        let heading = match &cmd.written.heading {
            Some(Heading::For(words) | Heading::Select(words) | Heading::Case(words)) => words.as_slice(),
            None | Some(Heading::Condition | Heading::Heredoc) => &[],
        };
        for token in words.iter().chain(heading).chain(cmd.written.redirects.iter().map(|r| &r.target)) {
            self.later.computes |= names_special(&token.plain);
            self.later.remember(token);
        }
        let positions = self.words(words, 0);
        if let Some(expanded) = expand::expanded(&cmd.words) {
            let token = |text: String| Token { raw: text.clone(), plain: text, expansions: Vec::new() };
            let tokens: Vec<Token> = expanded.words.iter().map(|w| token(w.text().replace(UNKNOWN, "$"))).collect();
            // 不知道會執行哪個命令；只是引數時不影響
            self.unclear |= self.words(&tokens, 0).iter().any(|at| expanded.unknown.contains(at));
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
            self.later.computes |= reevaluates(&words[*at..]);
            for code in deferred(&words[*at..]) {
                self.deferred(code);
            }
            let code = code(&words[*at..]);
            self.later.executes |= code.anything;
            code.text.into_iter().for_each(|text| self.later.add_code(text));
            self.later.printed(&words[*at..]);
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
