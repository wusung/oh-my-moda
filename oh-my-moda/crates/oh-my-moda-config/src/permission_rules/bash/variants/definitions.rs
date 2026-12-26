//! 同一串命令中以固定文字指定的變數（FR-153-38），以及 `hash -p` 改名的命令（FR-153-33）。
//! 不追蹤順序與範圍：同一個變數的每一個值都算。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use super::pieces::{contents, is_name, pieces, variable, Piece};
use super::MAX_COMBINATIONS;
use crate::bash_script::{Item, ShellWord, Simple, Token};
use crate::permission_rules::bash::segment::{assignment, base_name};

/// 變數互相引用的層數與長度上限；超過時視為組合過多。
const MAX_CHAIN: usize = 32;
const MAX_CHARS: usize = 4096;
/// 一次查詢最多看過幾個值；變數互相引用時，不同的路徑會成倍增加。
const MAX_STEPS: usize = 5_000;

#[derive(Debug, Default)]
pub(crate) struct Definitions {
    values: HashMap<String, Vec<Vec<Piece>>>,
    /// `hash -p 路徑 名稱`：（名稱, 路徑）。
    renamed: Vec<(String, String)>,
    /// 內嵌腳本的 `$0`、`$1`…；`None` 是看不出內容的引數。
    args: Vec<Option<String>>,
    outer: Option<Rc<Definitions>>,
}

/// 變數可能的內容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Values {
    /// 沒有以固定文字指定。
    Unknown,
    /// 每一種內容；通常只有一個欄位，`$@` 有多個。
    Known(Vec<Vec<String>>),
    TooMany,
}

/// 變數互相引用時共用的計數。
struct Lookup {
    steps: Cell<usize>,
}

impl Definitions {
    /// `items` 中的所有指定，包含函式、條件、子 shell 與命令替換內的；`outer` 是外層已知的。
    pub(crate) fn collect(items: &[Item], outer: &Rc<Definitions>) -> Rc<Definitions> {
        let mut new = Definitions::default();
        new.add_items(items);
        if new.values.is_empty() && new.renamed.is_empty() {
            return outer.clone();
        }
        new.args.clone_from(&outer.args); // 同一個 shell，位置參數相同
        new.outer = Some(outer.clone());
        Rc::new(new)
    }

    /// 內嵌腳本開始時：`before` 是寫在 shell 前面的字詞（`x=1 sh -c`、`env x=1 sh -c`），`args` 依序是 `$0`、`$1`…。
    pub(crate) fn for_script(before: &[Token], args: &[Token], outer: &Rc<Definitions>) -> Rc<Definitions> {
        let mut new = Definitions { outer: Some(outer.clone()), ..Definitions::default() };
        before.iter().for_each(|w| new.define(w));
        new.args = args.iter().map(|w| Some(contents(w)).filter(|(_, unknown)| !unknown).map(|(text, _)| text)).collect();
        Rc::new(new)
    }

    /// 同 [`Self::for_script`]，但內容已經展開；看不出內容的部分略過。
    pub(crate) fn for_expanded(before: &[ShellWord], args: &[ShellWord], outer: &Rc<Definitions>) -> Rc<Definitions> {
        let text = |w: &ShellWord| (!w.is_unknown()).then(|| w.text());
        let mut new = Definitions { args: args.iter().map(text).collect(), outer: Some(outer.clone()), ..Definitions::default() };
        for word in before.iter().filter_map(text) {
            if let Some((name, value)) = word.split_once('=').filter(|(name, _)| is_name(name)) {
                let value = Piece::Text { text: value.to_string(), quoted: true };
                new.values.entry(name.to_string()).or_default().push(vec![value]);
            }
        }
        Rc::new(new)
    }

    fn add_items(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Command(cmd) => {
                    cmd.subs.iter().for_each(|sub| self.add_items(sub));
                    self.add(cmd);
                }
                Item::Group(inner) => self.add_items(inner),
                Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
            }
        }
    }

    fn add(&mut self, cmd: &Simple) {
        let words = &cmd.written.words;
        let is_set = |w: &&Token| assignment(&w.raw).is_some();
        let count = words.iter().take_while(is_set).count();
        let rest = words[count..].iter().skip_while(|w| matches!(w.plain.as_str(), "command" | "builtin"));
        let mut rest = rest.skip_while(is_set);
        match rest.next().map(|w| w.plain.as_str()) {
            None => words[..count].iter().for_each(|w| self.define(w)),
            Some("export" | "declare" | "typeset" | "local" | "readonly") => rest.for_each(|w| self.define(w)),
            Some("hash") => self.renamed.extend(rename(rest.collect::<Vec<_>>().as_slice())),
            Some(_) => {}
        }
    }

    /// `NAME=value`；`value` 可以引用其他變數，含其他展開時不算固定文字。
    fn define(&mut self, word: &Token) {
        if !word.plain.contains('=') {
            return;
        }
        let mut parts = pieces(word);
        let Some(Piece::Text { text, quoted }) = parts.first_mut() else { return };
        let Some((name, value)) = text.split_once('=') else { return };
        let name = name.to_string();
        *parts.first_mut().expect("上一行已確認") = Piece::Text { text: value.to_string(), quoted: *quoted };
        let fixed = |p: &Piece| match p {
            Piece::Text { .. } => true,
            Piece::Expansion { text, .. } => variable(text).is_some_and(is_name) || crate::bash_script::ansi(text).is_some(),
        };
        if is_name(&name) && parts.iter().all(fixed) {
            self.values.entry(name).or_default().push(parts);
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.values.is_empty() && self.renamed.is_empty() && self.args.is_empty() && self.outer.as_ref().is_none_or(|o| o.is_empty())
    }

    fn levels(&self) -> impl Iterator<Item = &Definitions> {
        std::iter::successors(Some(self), |d| d.outer.as_deref())
    }

    /// `hash -p` 讓 `name` 改執行的路徑。
    pub(super) fn renamed(&self, name: &str) -> impl Iterator<Item = &str> {
        let name = name.to_string();
        self.levels().flat_map(|d| &d.renamed).filter(move |(n, _)| *n == name).map(|(_, path)| path.as_str())
    }

    /// 是否有以固定文字指定，或是知道內容的位置參數。
    pub(super) fn knows(&self, name: &str) -> bool {
        if is_name(name) {
            return self.levels().any(|d| d.values.contains_key(name));
        }
        match name {
            "@" | "*" => self.args.len() > 1,
            _ => name.parse::<usize>().ok().and_then(|n| self.args.get(n)).is_some_and(Option::is_some),
        }
    }

    pub(super) fn values(&self, name: &str) -> Values {
        if !self.knows(name) {
            return Values::Unknown;
        }
        if matches!(name, "@" | "*") {
            // 看不出內容的引數以原本的寫法表示不出來，略過
            return Values::Known(vec![self.args[1..].iter().flatten().cloned().collect()]);
        }
        if let Ok(n) = name.parse::<usize>() {
            return Values::Known(self.args[n].iter().map(|text| vec![text.clone()]).collect());
        }
        match self.texts(name, &mut Vec::new(), &Lookup { steps: Cell::new(0) }) {
            Some(texts) if texts.is_empty() => Values::Unknown,
            Some(texts) => Values::Known(texts.into_iter().map(|t| vec![t]).collect()),
            None => Values::TooMany,
        }
    }

    /// `name` 的每一種內容；`None` 表示太多。`path` 是正在查的變數，互相引用時略過。
    fn texts<'a>(&'a self, name: &'a str, path: &mut Vec<&'a str>, lookup: &Lookup) -> Option<Vec<String>> {
        if path.contains(&name) {
            return Some(Vec::new());
        }
        if path.len() >= MAX_CHAIN {
            return None;
        }
        path.push(name);
        let mut out: Vec<String> = Vec::new();
        for parts in self.levels().filter_map(|d| d.values.get(name)).flatten() {
            lookup.steps.set(lookup.steps.get() + 1);
            if lookup.steps.get() > MAX_STEPS {
                return None;
            }
            for text in self.joined(parts, path, lookup)? {
                if !out.contains(&text) {
                    out.push(text);
                }
            }
            if out.len() > MAX_COMBINATIONS {
                return None;
            }
        }
        path.pop();
        Some(out)
    }

    fn joined<'a>(&'a self, parts: &'a [Piece], path: &mut Vec<&'a str>, lookup: &Lookup) -> Option<Vec<String>> {
        let mut out = vec![String::new()];
        for part in parts {
            let options = match part {
                Piece::Text { text, .. } => vec![text.clone()],
                Piece::Expansion { text, .. } => match variable(text) {
                    Some(name) => self.texts(name, path, lookup)?,
                    None => crate::bash_script::ansi(text).into_iter().collect(),
                },
            };
            if out.len() * options.len() > MAX_COMBINATIONS {
                return None;
            }
            out = out.iter().flat_map(|before| options.iter().map(move |o| format!("{before}{o}"))).collect();
            if out.iter().any(|text| text.len() > MAX_CHARS) {
                return None;
            }
        }
        Some(out)
    }
}

/// `hash -p 路徑 名稱…` 的（名稱, 路徑）。
pub(in crate::permission_rules::bash) fn rename(args: &[&Token]) -> Vec<(String, String)> {
    let mut path = None;
    let mut at = 0;
    while let Some(option) = args.get(at).map(|w| w.plain.as_str()).filter(|o| o.starts_with('-') && *o != "-") {
        at += 1;
        if option == "--" {
            break;
        }
        if let Some(p) = option.find('p') {
            path = Some(option[p + 1..].to_string()).filter(|attached| !attached.is_empty()).or_else(|| {
                at += 1;
                args.get(at - 1).map(|w| w.plain.clone())
            });
        }
    }
    let Some(path) = path else { return Vec::new() };
    args[at.min(args.len())..].iter().map(|w| (base_name(&w.plain).to_string(), path.clone())).collect()
}
