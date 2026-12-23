//! 把變數換成可能的內容。

use std::path::Path;

use super::Vars;
use crate::bash_script::{Ch, Form, ShellWord, Source, UNKNOWN};

/// 一個字詞最多換成幾種內容。
const MAX_WORDS: usize = 256;

/// 一組一致的假設：同一個命令的字詞都以同一組內容代換。
#[derive(Clone, Copy)]
pub(in crate::permission) struct Choice<'a> {
    home: Option<&'a Path>,
    pwd: Option<&'a Path>,
    /// 可能存放目前目錄的變數，確實是目前目錄。
    printed: bool,
}

/// 沒有經過其他運算的變數名稱。
fn variable(ch: &Ch) -> Option<&str> {
    match &ch.source {
        Some(Source::Variable { name, form }) if *form != Form::Modified => Some(name),
        _ => None,
    }
}

impl Vars {
    /// 是否使用了確定設為固定文字的變數。
    pub fn has_known_value(&self, word: &ShellWord) -> bool {
        word.0.iter().filter_map(variable).any(|name| self.known(name).is_some() || !self.parameters(name).is_empty())
    }

    /// `words` 用到的變數可能的內容。`pwd` 為目前可能的目錄，`None` 表示無法得知。
    pub fn choices<'a>(&self, words: &[ShellWord], home: Option<&'a Path>, pwd: &[Option<&'a Path>]) -> Vec<Choice<'a>> {
        let uses = |wanted: &dyn Fn(&str) -> bool| words.iter().flat_map(|w| &w.0).filter_map(variable).any(wanted);
        let uncertain = |name: &str| self.maybe_reset.contains(name) && !self.reset.contains(name);
        let mut homes = vec![home];
        if uses(&|name| name == "HOME") && uncertain("HOME") {
            homes.push(None);
        }
        let mut places = if uses(&|name| name == "PWD") { pwd.to_vec() } else { vec![None] };
        if uncertain("PWD") && !places.contains(&None) {
            places.push(None);
        }
        let mut out: Vec<_> = homes.iter().flat_map(|home| places.iter().map(|pwd| Choice { home: *home, pwd: *pwd, printed: false })).collect();
        if uses(&|name| self.printed.contains(name)) {
            out.extend(out.first().map(|first| Choice { printed: true, ..*first }));
        }
        out
    }

    /// 刪除目標可能的內容。
    pub fn values(&self, word: &ShellWord, home: Option<&Path>, pwd: &[Option<&Path>]) -> Vec<ShellWord> {
        let choices = self.choices(std::slice::from_ref(word), home, pwd);
        choices.iter().flat_map(|choice| self.replace(word, choice)).collect()
    }

    /// `word` 展開後的字詞；`$@` 與未加引號的內容可能成為多個，看不出內容的部分保留原樣。
    pub fn replace(&self, word: &ShellWord, choice: &Choice) -> Vec<ShellWord> {
        let mut words: Vec<Vec<Ch>> = vec![Vec::new()];
        for ch in &word.0 {
            let options = self.contents(ch, choice);
            if let [only] = options.as_slice() {
                words.iter_mut().for_each(|w| w.extend_from_slice(only));
                continue;
            }
            // 太多時只採用第一種，其餘各自列出
            let first = if words.len() * options.len() > MAX_WORDS { 1 } else { words.len() };
            words = words[..first].iter().flat_map(|w| options.iter().map(|o| [w.as_slice(), o].concat())).collect();
        }
        words.into_iter().flat_map(split).collect()
    }

    /// 一個字元可能的內容；至少有一種。
    fn contents(&self, ch: &Ch, choice: &Choice) -> Vec<Vec<Ch>> {
        let same = || vec![vec![ch.clone()]];
        let Some(name) = variable(ch) else { return same() };
        let literal = |text: Option<&str>| text.map_or_else(same, |t| vec![t.chars().map(|c| Ch::new(c, false)).collect()]);
        if self.known(name).is_some() {
            return literal(self.known(name));
        }
        if self.printed.contains(name) && choice.printed {
            return vec![vec![Ch { source: Some(Source::Command { prints_dir: true }), ..ch.clone() }]];
        }
        if self.reset.contains(name) || self.printed.contains(name) {
            return same();
        }
        match name {
            "HOME" => return literal(choice.home.and_then(Path::to_str)),
            "PWD" => return literal(choice.pwd.and_then(Path::to_str)),
            _ => {}
        }
        // 有值的位置參數不會是空的，等同 `:?` 保護
        let given = || Ch { source: Some(Source::Variable { name: name.to_string(), form: Form::Guarded }), ..ch.clone() };
        let mut out: Vec<Vec<Ch>> = self.parameters(name).into_iter().map(|w| w.0.iter().map(|c| within(c, ch)).collect()).collect();
        match self.is_given(name) {
            Some(true) => out.push(vec![given()]),
            Some(false) => {}
            None => out.push(vec![ch.clone()]),
        }
        out
    }

    /// 位置參數可能的內容。
    fn parameters(&self, name: &str) -> Vec<&ShellWord> {
        match name {
            "@" | "*" => self.args.iter().flatten().chain(&self.extra).collect(),
            "0" => self.zero.iter().collect(),
            _ => match name.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                Some(n) if n < self.args.len() => self.args[n].iter().collect(),
                Some(_) => self.extra.iter().collect(),
                None => Vec::new(),
            },
        }
    }

    /// 除了 [`Self::parameters`] 之外，是否還有看不出的內容：`Some(true)` 確定有值，`None` 可能是空的。
    fn is_given(&self, name: &str) -> Option<bool> {
        match name {
            "@" | "*" if !self.args.is_empty() => Some(self.args.contains(&None)),
            "0" => Some(self.zero.is_none()),
            _ => match name.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                Some(n) if n < self.args.len() => Some(self.args[n].is_none()),
                _ => None,
            },
        }
    }
}

/// 引數的內容放進 `var` 的位置；變數沒有加引號時，萬用字元與空白有作用。
fn within(ch: &Ch, var: &Ch) -> Ch {
    let active = var.bare && matches!(ch.c, '*' | '?' | '[' | ' ' | '\t' | '\n' | UNKNOWN);
    Ch { bare: ch.bare || active, ..ch.clone() }
}

/// 以未加引號的空白切開；一般字詞不會含有這種空白。
fn split(chars: Vec<Ch>) -> Vec<ShellWord> {
    let blank = |c: &Ch| c.bare && matches!(c.c, ' ' | '\t' | '\n');
    if !chars.iter().any(blank) {
        return vec![ShellWord(chars)];
    }
    chars.split(blank).filter(|part| !part.is_empty()).map(|part| ShellWord(part.to_vec())).collect()
}
