//! 之後才計算或執行的文字（D-225）。bash 先把文字存進變數、檔案或管線，再由後面的命令計算
//! （`x='a[$(cmd)]'; ((x))`）或執行（`x='cmd'; eval "$x"`），所以不追蹤文字的去向：
//! - 有計算點時，掃描整段原文與所有字面文字中的命令替換，不看它們在哪裡。
//! - 有執行點時，另外把每個引號字串、here-doc 內文都當成命令比對。

use std::collections::HashSet;

use super::super::evaluated::{computes, has_substitution, octal_decoded};
use super::super::prefix::restrict_positions;
use super::super::segment::{assignment, base_name, join, readings, rough};
use super::super::variants::Definitions;
use super::{Hidden, Texts};
use crate::bash_script::{first_commands, heredoc_bodies, index_readings, scan, substitutions, Item, ShellKind, Token};

#[derive(Default)]
pub(super) struct Later {
    /// 有會計算變數內容的寫法或內建命令。
    pub computes: bool,
    /// 有會把變數或標準輸入的內容當成命令執行的命令。
    pub executes: bool,
    /// 已經另外解析的引數長度。
    chars: usize,
    /// 已經處理的文字；同樣的文字會出現在每一種讀法中，只需要解析一次。
    evaluated: HashSet<String>,
    ran: HashSet<String>,
    seen: HashSet<String>,
    broken: HashSet<String>,
    /// 解析 `broken` 用掉的字元數。
    broken_work: usize,
    /// 字面文字中已經找到的命令；`$(pwd)$(pwd)…` 只看一次。
    embedded: HashSet<Vec<Item>>,
    /// 每個起點都解析成功的文字；其中的片段不必再掃描。
    scanned: Vec<String>,
    /// 含命令替換寫法的字面文字。
    literals: Vec<String>,
    /// 有執行點時當成命令的文字。
    strings: Vec<String>,
    /// 一定會執行的命令。
    code: Vec<String>,
    hidden: Hidden,
}

/// 看不懂的文字最多解析多少字元。
const MAX_BROKEN: usize = 100_000;

impl Later {
    pub fn into_hidden(self) -> Hidden {
        self.hidden
    }

    /// 記下看過的文字；第一次時回 `true`。
    pub fn searched(&mut self, text: &str) -> bool {
        self.hidden.searched.insert(text.to_string())
    }

    /// 有內容沒有看完。
    pub fn gave_up(&mut self, gave_up: bool) {
        self.hidden.gave_up |= gave_up;
    }

    pub fn not_searched(&mut self, text: &str) {
        self.hidden.searched.remove(text);
    }

    /// 文字可能由 `shell` 執行。
    pub fn posix(&mut self, shell: ShellKind) {
        self.hidden.posix |= shell == ShellKind::Sh;
    }

    /// 記下一個字詞的內容；有計算點或執行點時才比對。
    pub fn remember(&mut self, token: &Token) {
        let value = assignment(&token.plain).map(|(_, value)| value);
        let quoted = token.raw != token.plain || token.plain.contains(char::is_whitespace);
        for text in [Some(token.plain.clone()), octal_decoded(&token.plain)].into_iter().flatten() {
            if has_substitution(&text) && self.seen.insert(text.clone()) {
                self.literals.push(text.clone());
            }
            if quoted && value.is_none() {
                self.strings.push(text);
            }
        }
        self.strings.extend(value.filter(|v| !v.is_empty()).map(str::to_string));
    }

    /// `echo touch x | bash`：沒有引號的引數合起來才是命令。
    pub fn printed(&mut self, words: &[Token]) {
        let Some((name, args)) = words.split_first() else { return };
        if matches!(base_name(&name.plain), "echo" | "printf" | "set") {
            let text = join(args.iter().map(|a| a.plain.as_str()).skip_while(|a| a.starts_with('-')));
            self.strings.extend(octal_decoded(&text));
            self.strings.push(text);
        }
    }

    pub fn add_code(&mut self, text: String) {
        self.code.push(text);
    }
}

impl Texts {
    /// 巢狀時同樣的內容會解析多次，限制總量；超過時視為看不懂。
    fn within_limit(&mut self, text: &str) -> bool {
        const MAX_CHARS: usize = 50_000;
        self.later.chars += text.len() * index_readings(text);
        let within = self.later.chars <= self.budget(MAX_CHARS);
        if !within {
            self.give_up();
        }
        within
    }

    /// 受保護路徑的判定對同一個命令看兩次（寫入、檔案規則）。已經知道看不完、會從嚴處理時，不再花同樣的時間。
    fn budget(&self, most: usize) -> usize {
        if self.walked && self.later.hidden.gave_up { most / 4 } else { most }
    }

    fn give_up(&mut self) {
        self.unclear = true;
        self.later.hidden.gave_up = true;
    }

    fn found(&mut self, items: Vec<Item>) {
        let defs = Definitions::collect(&items, &self.defs);
        let outer = std::mem::replace(&mut self.defs, defs);
        self.walk(&items);
        self.defs = outer;
        self.later.hidden.items.push(items);
    }

    /// 解析不了的文字：粗略切段，並從每一個可能的開頭各解析一個命令。
    pub(super) fn fragment(&mut self, text: &str) {
        if !self.later.broken.insert(text.to_string()) {
            return;
        }
        let mut left = MAX_BROKEN.saturating_sub(self.later.broken_work);
        first_commands(text, &mut left).into_iter().for_each(|items| self.found(items));
        self.later.broken_work = MAX_BROKEN - left;
        if left == 0 {
            self.give_up();
        }
        for words in rough(text) {
            self.loose_words(&words, &[], self.depth);
            let removes = |at: &usize| words.get(*at).is_some_and(|w| matches!(base_name(&w.plain), "rm" | "rmdir"));
            if restrict_positions(&words).at.iter().any(removes) {
                self.later.hidden.removal.get_or_insert_with(|| text.to_string());
            }
        }
    }

    /// bash 會再計算一次的引數，其中的命令替換即使在單引號內也會執行（FR-320-09）。
    pub(super) fn evaluated(&mut self, text: &str) {
        if !has_substitution(text) || !self.later.evaluated.insert(text.to_string()) || !self.within_limit(text) {
            return;
        }
        let (subs, done) = substitutions(text);
        self.unclear |= done.is_err();
        subs.into_iter().for_each(|sub| self.found(sub));
        if done.is_err() {
            self.fragment(text);
        }
    }

    /// 之後才執行的命令（`trap`、`mapfile -C`）；內容整個來自變數時無法得知。
    pub(super) fn deferred(&mut self, code: &str) {
        self.unclear |= code.trim_start().starts_with('$');
        self.unclear |= !self.run(code);
    }

    /// 當成整段命令比對；回傳是否看得懂。
    fn run(&mut self, code: &str) -> bool {
        if !self.later.ran.insert(code.to_string()) || !self.within_limit(code) {
            return true;
        }
        self.later.searched(code);
        let mut parsed = true;
        for reading in readings(code, self.shell) {
            parsed &= reading.parsed.is_ok();
            self.found(reading.items);
        }
        if !parsed {
            self.fragment(code);
        }
        parsed
    }

    /// 找出之後才計算或執行的命令。`whole` 是整串命令，包含沒有另外記下的 here-doc 內文。
    /// 找到的命令可能含有新的計算點與文字，所以重複到沒有新的內容為止。
    pub(super) fn search_later(&mut self, whole: &[String]) {
        const MAX_WORK: usize = 200_000;
        let mut work = self.budget(if self.walked { MAX_WORK / 2 } else { MAX_WORK });
        if self.later.hidden.posix {
            self.shell = ShellKind::Sh; // 兩種解讀都要算
        }
        self.later.computes |= whole.iter().any(|text| computes(text));
        let (mut scanned, mut listed) = (false, false);
        loop {
            // 文字不一定是命令，看不懂時只粗略切段
            while let Some(code) = self.later.code.pop() {
                self.run(&code);
            }
            if self.later.executes && !std::mem::replace(&mut listed, true) {
                for body in whole.iter().flat_map(|text| heredoc_bodies(text, &mut work)).collect::<Vec<_>>() {
                    self.run(&body);
                }
                if work == 0 {
                    self.give_up();
                }
            }
            if (self.later.computes || self.later.executes) && !std::mem::replace(&mut scanned, true) {
                whole.iter().for_each(|text| self.literal(text, &mut work));
            }
            if self.later.executes {
                if let Some(text) = self.later.strings.pop() {
                    self.run(&text);
                    continue;
                }
            }
            if self.later.computes || self.later.executes {
                if let Some(text) = self.later.literals.pop() {
                    if self.within_limit(&text) {
                        self.literal(&text, &mut work);
                    }
                    continue;
                }
            }
            if self.later.code.is_empty() {
                return;
            }
        }
    }

    /// 字面文字中的命令；此時變數與 shell 都相同，內容相同時結果也相同。
    fn embedded(&mut self, items: Vec<Item>) {
        if !self.later.embedded.contains(&items) {
            self.later.embedded.insert(items.clone());
            self.found(items);
        }
    }

    /// 字面文字中的命令替換。文字不一定是 shell 語法，解析不了時改用粗略切段，不視為看不懂。
    fn literal(&mut self, text: &str, work: &mut usize) {
        if is_closed(text) && self.later.scanned.iter().any(|whole| whole.contains(text)) {
            return;
        }
        let found = scan(text, work);
        let complete = !found.gave_up && found.broken.is_empty();
        if complete {
            self.later.scanned.push(text.to_string());
        }
        if found.gave_up {
            self.give_up();
        }
        found.subs.into_iter().for_each(|sub| self.embedded(sub));
        found.broken.iter().for_each(|text| self.fragment(text));
        if !has_substitution(text) || (complete && is_covered(text)) {
            return;
        }
        let (subs, done) = substitutions(text);
        subs.into_iter().for_each(|sub| self.embedded(sub));
        let from = ["$(", "`", "${"].iter().filter_map(|start| text.find(start)).min();
        if let Some(from) = from.filter(|_| done.is_err()) {
            self.fragment(&text[from..]);
        }
    }
}

/// [`scan`] 全部成功時，[`substitutions`] 是否找不到更多命令，也不會失敗。前者不從 `${x`、`$[` 開始，
/// 去掉反斜線的方式與反引號的結尾也不同。
fn is_covered(text: &str) -> bool {
    let ends = |rest: &str| rest.chars().find(|c| "}{'\"$()<>".contains(*c)) == Some('}');
    !text.contains(['\\', '`']) && !text.contains("$[") && text.split("${").skip(1).all(ends)
}

/// 其中的命令替換是否都在 `text` 之內結束，與後面接什麼無關。只接受 `$(pwd)` 這類單純的寫法。
fn is_closed(text: &str) -> bool {
    let mut depth = 0i64;
    let nested = text.chars().all(|c| {
        depth += i64::from(c == '(') - i64::from(c == ')');
        depth >= 0 && (c.is_ascii_alphanumeric() || " $()/._-:=,".contains(c))
    });
    nested && depth == 0 && !text.contains("case")
}

#[cfg(test)]
mod tests;
