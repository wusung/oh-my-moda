//! gitignore 語法的路徑比對（FR-298-02）。不分大小寫（CC C12）。

use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

use super::{AccessKind, Roots};
use crate::permission_rules::RuleList;

mod exceptions;

/// 規則從哪裡算起。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Anchor {
    /// 會話起始目錄；deny、ask 另含附加目錄。
    Roots,
    /// `/路徑`：規則來源的起點（FR-298-08），不含附加目錄；由呼叫端放在 `Roots::start`。
    Source,
    /// `//路徑`。
    Filesystem,
    /// `~/路徑`。
    Home,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Char(char),
    /// `?`
    One,
    /// `*`（不跨越 `/`）
    Star,
    /// `[…]`：（是否反向, 範圍）
    Class(bool, Vec<(char, char)>),
}

#[derive(Debug, Clone, PartialEq)]
enum Segment {
    /// `**`：零或多層目錄。
    AnyDirs,
    Name(Vec<Token>),
}

#[derive(Debug, Clone)]
pub(super) struct PathPattern {
    anchor: Anchor,
    segments: Vec<Segment>,
    /// 沒有中間斜線：比對任何深度。
    any_depth: bool,
    /// 單層目錄 `src/**`：deny、ask 比對任何深度，allow 只比對起點下（CC C8）。
    single_dir: bool,
    /// 結尾是 `/`：只指目錄。
    dir_only: bool,
}

impl PathPattern {
    /// `pattern` 不含起點記號，也不含 `..`。無法解析時回 `None`。
    pub(super) fn new(anchor: Anchor, pattern: &str) -> Option<Self> {
        let names: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
        let mut segments = Vec::new();
        for name in &names {
            let segment = if *name == "**" { Segment::AnyDirs } else { Segment::Name(tokens(name)?) };
            if segment != Segment::AnyDirs || segments.last() != Some(&Segment::AnyDirs) {
                segments.push(segment);
            }
        }
        let relative = anchor == Anchor::Roots;
        if segments.is_empty() && relative {
            return None; // `.`、`./`：CC 沒有定義
        }
        Some(Self {
            anchor,
            any_depth: relative && names.len() == 1,
            single_dir: relative && names.len() == 2 && names[1] == "**",
            dir_only: pattern.ends_with('/'),
            segments,
        })
    }

    pub(super) fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// 同一段路徑改從檔案系統根目錄算起；只用於單一斜線的規則。
    pub(super) fn as_absolute(&self) -> Self {
        Self { anchor: Anchor::Filesystem, ..self.clone() }
    }

    /// 比對結果與起點無關（`//` 規則）。
    pub(super) fn ignores_roots(&self) -> bool {
        self.anchor == Anchor::Filesystem
    }

    /// 開頭不含萬用字元的部分，接在各起點之後的絕對路徑。相對規則回空清單（CC C32）。
    pub(super) fn fixed_dirs(&self, roots: &[Roots]) -> Vec<PathBuf> {
        let fixed: PathBuf = self.segments.iter().map_while(literal).collect();
        let bases = match self.anchor {
            Anchor::Roots => Vec::new(),
            Anchor::Source => roots.iter().map(|r| r.start.as_path()).collect(),
            Anchor::Filesystem => vec![Path::new("/")],
            Anchor::Home => roots.iter().filter_map(|r| r.home.as_deref()).collect(),
        };
        bases.iter().map(|b| b.join(&fixed)).collect()
    }

    /// 把 `fixed_dirs` 的部分換成 `actual`（絕對路徑），其餘不變。
    pub(super) fn moved_to(&self, actual: &Path) -> Self {
        let name = |n: Cow<str>| Segment::Name(n.chars().map(Token::Char).collect());
        let rest = self.segments.iter().skip_while(|s| literal(s).is_some()).cloned();
        let segments = names(actual).into_iter().map(name).chain(rest).collect();
        Self { anchor: Anchor::Filesystem, segments, any_depth: false, single_dir: false, dir_only: self.dir_only }
    }

    #[cfg(test)]
    fn matches(&self, path: &Path, roots: &Roots, list: RuleList, kind: AccessKind) -> bool {
        self.matches_split(&names(path), roots, list, kind)
    }

    /// 路徑（正規化的絕對路徑，`names` 為其各層名稱）或它的任一上層目錄符合規則。
    pub(super) fn matches_split(&self, names: &[Cow<str>], roots: &Roots, list: RuleList, kind: AccessKind) -> bool {
        let strict = list != RuleList::Allow;
        if self.segments.is_empty() && !strict {
            return false; // allow `Edit(/)`、`Edit(~)`：沒有指明任何東西
        }
        // 目錄本身：搜尋的目標算在內；allow 的寫入、讀取則不把 `src/**` 當成可動 `src` 這個檔。
        let include_dir = strict || kind == AccessKind::Search;
        let floating = self.any_depth || (self.single_dir && strict);
        let under = |root: &Path| below(names, root, strict).is_some_and(|rest| self.matches_names(rest, floating, include_dir));
        match self.anchor {
            Anchor::Filesystem => self.matches_names(names, false, include_dir),
            Anchor::Home => roots.home.as_deref().is_some_and(under),
            Anchor::Source => under(&roots.start),
            Anchor::Roots => under(&roots.start) || (strict && roots.extra.iter().any(|r| under(r))),
        }
    }

    /// deny、ask 規則是否可能符合 `dir`（各層名稱）之下任一深度的檔案（D-172）；寧可多算。
    pub(super) fn may_reach_below(&self, dir: &[Cow<str>], roots: &Roots) -> bool {
        let floating = self.any_depth || self.single_dir;
        let from = |root: &Path| {
            let root: Vec<_> = normal(root).collect();
            if !root.iter().zip(dir).all(|(a, b)| fold(a) == fold(b)) {
                return false;
            }
            // 起點在 `dir` 之下，或規則比對起點下的任何深度
            if floating || dir.len() <= root.len() {
                return true;
            }
            for (i, name) in dir[root.len()..].iter().enumerate() {
                match self.segments.get(i) {
                    Some(Segment::Name(tokens)) if name_matches(tokens, name) => {}
                    Some(Segment::Name(_)) => return false,
                    // 規則已涵蓋整個目錄，或之後可以是任何深度
                    Some(Segment::AnyDirs) | None => return true,
                }
            }
            true
        };
        match self.anchor {
            Anchor::Filesystem => from(Path::new("/")),
            Anchor::Home => roots.home.as_deref().is_some_and(from),
            Anchor::Source => from(&roots.start),
            Anchor::Roots => from(&roots.start) || roots.extra.iter().any(|r| from(r)),
        }
    }

    /// `names` 是相對於起點的各層名稱（規則檔的 `paths`，REQ-182）。
    pub(super) fn matches_relative(&self, names: &[Cow<str>], is_dir: bool) -> bool {
        self.matches_names(names, self.any_depth, is_dir)
    }

    fn matches_names(&self, names: &[Cow<str>], floating: bool, include_dir: bool) -> bool {
        let n = names.len();
        let Some(at) = self.reach(names, floating) else { return false };
        // 停在最後一層＝就是該路徑；停在更早＝路徑在符合的目錄之下。
        // 結尾 `**` 時，最後一層也要扣掉「零層」的情況，改看更早的位置。
        let dir_form = self.dir_only || self.segments.last() == Some(&Segment::AnyDirs);
        at[..n].contains(&true) || (at[n] && (include_dir || !dir_form))
    }

    /// 逐段推進，回傳整條規則可停在哪幾層（`at[j]` 為第 j 層）；都不行時回 `None`。
    fn reach(&self, names: &[Cow<str>], floating: bool) -> Option<Vec<bool>> {
        let n = names.len();
        // 固定起點的規則多半在第一層就不符合，不必配置
        if let (false, Some(Segment::Name(first))) = (floating, self.segments.first()) {
            if !names.first().is_some_and(|n| name_matches(first, n)) {
                return None;
            }
        }
        let mut at = vec![floating; n + 1];
        at[0] = true;
        for segment in &self.segments {
            let mut next = vec![false; n + 1];
            match segment {
                Segment::AnyDirs => {
                    let first = at.iter().position(|a| *a).unwrap_or(n + 1);
                    next.iter_mut().skip(first).for_each(|a| *a = true);
                }
                Segment::Name(tokens) => {
                    for j in 0..n {
                        next[j + 1] = at[j] && name_matches(tokens, &names[j]);
                    }
                }
            }
            if !next.contains(&true) {
                return None;
            }
            at = next;
        }
        Some(at)
    }
}

/// 路徑在 `root` 之下時，扣掉 `root` 後剩下的各層；`any_case` 為不分大小寫。
fn below<'a, 'b>(names: &'a [Cow<'b, str>], root: &Path, any_case: bool) -> Option<&'a [Cow<'b, str>]> {
    let mut rest = names;
    for name in normal(root) {
        match rest.split_first() {
            Some((first, tail)) if name == *first || (any_case && fold(&name) == fold(first)) => rest = tail,
            _ => return None,
        }
    }
    Some(rest)
}

/// 不含萬用字元的一層名稱。
fn literal(segment: &Segment) -> Option<String> {
    let Segment::Name(tokens) = segment else { return None };
    tokens.iter().map(|t| if let Token::Char(c) = t { Some(*c) } else { None }).collect()
}

/// 絕對路徑的各層名稱。
pub(super) fn names(path: &Path) -> Vec<Cow<'_, str>> {
    normal(path).collect()
}

fn normal(path: &Path) -> impl Iterator<Item = Cow<'_, str>> {
    path.components().filter_map(|c| match c {
        Component::Normal(s) => Some(s.to_string_lossy()),
        _ => None,
    })
}

/// `path` 是 `dir` 或在其下；大小寫的處理與規則中的固定名稱相同。
pub(super) fn is_under(path: &Path, dir: &Path) -> bool {
    let same = |a: &str, b: &str| {
        let (mut a, mut b) = (a.chars(), b.chars());
        loop {
            match (a.next(), b.next()) {
                (None, None) => return true,
                (Some(a), Some(b)) if same_char(a, b) => {}
                _ => return false,
            }
        }
    };
    let (path, dir) = (names(path), names(dir));
    path.len() >= dir.len() && dir.iter().zip(&path).all(|(a, b)| same(a, b))
}

fn fold(s: &str) -> String {
    s.to_lowercase()
}

fn tokens(name: &str) -> Option<Vec<Token>> {
    let mut out = Vec::new();
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => Token::Char(chars.next()?),
            '?' => Token::One,
            '*' => {
                while chars.next_if_eq(&'*').is_some() {}
                Token::Star
            }
            '[' => {
                let negated = chars.next_if(|c| matches!(c, '!' | '^')).is_some();
                let mut ranges = Vec::new();
                loop {
                    let mut low = chars.next()?;
                    if low == ']' && !ranges.is_empty() {
                        break;
                    }
                    if low == '\\' {
                        low = chars.next()?;
                    }
                    let mut high = low;
                    let mut ahead = chars.clone();
                    if ahead.next() == Some('-') && ahead.peek().is_some_and(|c| *c != ']') {
                        chars.next();
                        high = chars.next()?;
                        if high == '\\' {
                            high = chars.next()?;
                        }
                    }
                    if low > high {
                        return None;
                    }
                    ranges.push((low, high));
                }
                Token::Class(negated, ranges)
            }
            c => Token::Char(c),
        });
    }
    Some(out)
}

fn same_char(a: char, b: char) -> bool {
    if a.is_ascii() && b.is_ascii() {
        return a.eq_ignore_ascii_case(&b);
    }
    a.to_lowercase().eq(b.to_lowercase())
}

fn token_matches(token: &Token, c: char) -> bool {
    match token {
        Token::Char(p) => same_char(*p, c),
        Token::One => true,
        Token::Star => false,
        Token::Class(negated, ranges) => {
            let has = |c: char| ranges.iter().any(|(low, high)| (*low..=*high).contains(&c));
            (has(c) || c.to_lowercase().any(has) || c.to_uppercase().any(has)) != *negated
        }
    }
}

/// 單一名稱的萬用字元比對。
fn name_matches(tokens: &[Token], name: &str) -> bool {
    // `*` 之前逐字對應，不需要配置
    let fixed = tokens.iter().position(|t| *t == Token::Star).unwrap_or(tokens.len());
    let mut chars = name.chars();
    if !tokens[..fixed].iter().all(|t| chars.next().is_some_and(|c| token_matches(t, c))) {
        return false;
    }
    let tokens = &tokens[fixed..];
    if tokens.is_empty() {
        return chars.next().is_none();
    }
    let name: Vec<char> = chars.collect();
    let (mut t, mut i) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while i < name.len() {
        if tokens.get(t) == Some(&Token::Star) {
            star = Some((t, i));
            t += 1;
        } else if tokens.get(t).is_some_and(|k| token_matches(k, name[i])) {
            t += 1;
            i += 1;
        } else if let Some((st, si)) = star {
            star = Some((st, si + 1));
            t = st + 1;
            i = si + 1;
        } else {
            return false;
        }
    }
    tokens[t..].iter().all(|k| *k == Token::Star)
}

#[cfg(test)]
mod tests;
