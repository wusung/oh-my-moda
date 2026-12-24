# SA-182-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第二步：規則檔 `paths` 的解析與比對（REQ-182 FR-182-05、06）。接續 SA-182-swe-ommd 的 aa0378dc2。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd`（分支 `SA-182-2-swe-ommd`，已建好）。

## 需求
- `paths` 可以是清單或逗號分隔的字串；支援 `**`、`*`、`?`、`[abc]`、`[!a]`、反斜線跳脫與大括號展開。
- 沒有 `/` 的樣式比對任意深度；開頭的 `/` 從基準目錄算起。
- `[` 沒有結尾的樣式不比對任何檔案，其他樣式照常。
- 大括號展開共用 1000 個與 4 MiB 上限，超過的樣式保留原樣。
- 不做：讀寫檔案時載入規則、`cat` 等指令的判定。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 指令沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rule_paths.rs`
```
//! SA-182（REQ-182 FR-182-05、06）：規則檔 `paths` 的解析與比對。
//! 只看相對於基準目錄的路徑；尚未接到讀寫檔案的工具。

mod braces;
mod name;

use name::Token;
use serde_yaml::Value;
use std::path::{Component, Path};

enum Segment {
    /// `**`：任意層數，包括零層。
    Deep,
    Name(Vec<Token>),
}

/// 一個規則檔的 `paths`。
pub struct RulePaths(Vec<Vec<Segment>>);

impl RulePaths {
    /// `paths` 可以是清單，或以逗號分隔的字串。看不懂的樣式不會比對到任何檔案，其他樣式照常。
    pub fn new(paths: &Value) -> Self {
        let listed: Vec<&str> = match paths {
            Value::String(text) => braces::split_list(text),
            Value::Sequence(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        let patterns = listed.into_iter().map(str::trim).filter(|pattern| !pattern.is_empty());
        Self(braces::expand_all(patterns).iter().filter_map(|pattern| parse(pattern)).collect())
    }

    /// `relative` 是檔案相對於基準目錄的路徑。
    pub fn matches(&self, relative: &Path) -> bool {
        let mut names: Vec<Vec<char>> = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(name) => names.push(name.to_string_lossy().chars().collect()),
                Component::CurDir => {}
                _ => return false,
            }
        }
        !names.is_empty() && self.0.iter().any(|segments| reaches(segments, &names))
    }
}

/// 沒有 `/` 的樣式比對任意深度；開頭的 `/` 表示從基準目錄算起。
fn parse(pattern: &str) -> Option<Vec<Segment>> {
    let mut segments = Vec::new();
    if !pattern.contains('/') {
        segments.push(Segment::Deep);
    }
    for part in pattern.strip_prefix('/').unwrap_or(pattern).split('/') {
        segments.push(if part == "**" { Segment::Deep } else { Segment::Name(name::parse(part)?) });
    }
    Some(segments)
}

/// `reached[i]`：目前為止的樣式可以剛好用完前 `i` 層。工作量是層數乘以樣式段數，不會回溯。
fn reaches(segments: &[Segment], names: &[Vec<char>]) -> bool {
    let mut reached = vec![false; names.len() + 1];
    reached[0] = true;
    for segment in segments {
        match segment {
            Segment::Deep => {
                let first = reached.iter().position(|&at| at).unwrap_or(reached.len());
                reached[first..].fill(true);
            }
            Segment::Name(tokens) => {
                for at in (0..names.len()).rev() {
                    reached[at + 1] = reached[at] && name::matches(tokens, &names[at]);
                }
                reached[0] = false;
            }
        }
    }
    reached[names.len()]
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rule_paths/name.rs`
```
//! 路徑中一層名稱的樣式：`*`、`?`、`[abc]`、`[a-z]`、`[!a]`，反斜線讓下一個字元照字面比對。

/// 反斜線。
pub(super) const ESCAPE: char = 92u8 as char;

pub(super) enum Token {
    Any,
    One,
    Set { negated: bool, ranges: Vec<(char, char)> },
    Char(char),
}

impl Token {
    fn accepts(&self, c: char) -> bool {
        match self {
            Token::Any => false,
            Token::One => true,
            Token::Set { negated, ranges } => ranges.iter().any(|&(from, to)| (from..=to).contains(&c)) != *negated,
            Token::Char(expected) => *expected == c,
        }
    }
}

/// `[` 沒有結尾，或反斜線後面沒有字元時為 `None`。
pub(super) fn parse(text: &str) -> Option<Vec<Token>> {
    let mut chars = text.chars();
    let mut tokens = Vec::new();
    while let Some(c) = chars.next() {
        tokens.push(match c {
            '*' => Token::Any,
            '?' => Token::One,
            '[' => set(&mut chars)?,
            ESCAPE => Token::Char(chars.next()?),
            other => Token::Char(other),
        });
    }
    Some(tokens)
}

/// 讀到 `]` 為止；緊接在開頭的 `]` 是一般字元。
fn set(chars: &mut std::str::Chars) -> Option<Token> {
    let mut next = chars.next()?;
    let negated = matches!(next, '!' | '^');
    if negated {
        next = chars.next()?;
    }
    let mut ranges = Vec::new();
    loop {
        let from = if next == ESCAPE { chars.next()? } else { next };
        let mut rest = chars.clone();
        let to = match (rest.next(), rest.next()) {
            (Some('-'), Some(to)) if to != ']' => {
                *chars = rest;
                if to == ESCAPE { chars.next()? } else { to }
            }
            _ => from,
        };
        ranges.push((from, to));
        next = chars.next()?;
        if next == ']' {
            return Some(Token::Set { negated, ranges });
        }
    }
}

/// 只需記住最後一個 `*`，所以最多是兩邊長度相乘。
pub(super) fn matches(tokens: &[Token], name: &[char]) -> bool {
    let (mut token, mut at) = (0, 0);
    let mut star = None;
    while at < name.len() {
        match tokens.get(token) {
            Some(Token::Any) => {
                star = Some((token, at));
                token += 1;
            }
            Some(other) if other.accepts(name[at]) => {
                token += 1;
                at += 1;
            }
            _ => {
                let Some((from, used)) = star else { return false };
                star = Some((from, used + 1));
                token = from + 1;
                at = used + 1;
            }
        }
    }
    tokens[token..].iter().all(|token| matches!(token, Token::Any))
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rule_paths/braces.rs`
```
//! 大括號展開：`*.{ts,tsx}` 等於 `*.ts` 與 `*.tsx`，可以巢狀，多組會相乘。

use super::name::ESCAPE;

/// 一個規則檔展開後的樣式數與位元組數上限，由所有含大括號的樣式共用。
const MAX_PATTERNS: usize = 1000;
const MAX_BYTES: usize = 4 * 1024 * 1024;

/// 展開清單。超過上限的樣式保留原樣，大括號照字面比對。
pub(super) fn expand_all<'a>(patterns: impl Iterator<Item = &'a str>) -> Vec<String> {
    let (mut count, mut bytes) = (MAX_PATTERNS, MAX_BYTES);
    let mut all = Vec::new();
    for pattern in patterns {
        match group(pattern).and_then(|_| expand(pattern, count, bytes)) {
            Some(expanded) => {
                count -= expanded.len();
                bytes -= expanded.iter().map(String::len).sum::<usize>();
                all.extend(expanded);
            }
            None => all.push(pattern.to_string()),
        }
    }
    all
}

/// 超過 `count` 個或 `bytes` 位元組時為 `None`。
fn expand(pattern: &str, count: usize, bytes: usize) -> Option<Vec<String>> {
    let (mut waiting, mut done) = (vec![pattern.to_string()], Vec::new());
    let mut size = pattern.len();
    while let Some(next) = waiting.pop() {
        let Some(cuts) = group(&next) else {
            done.push(next);
            continue;
        };
        let (before, after) = (&next[..cuts[0]], &next[cuts[cuts.len() - 1] + 1..]);
        size -= next.len();
        for pair in cuts.windows(2).rev() {
            let one = [before, &next[pair[0] + 1..pair[1]], after].concat();
            size += one.len();
            waiting.push(one);
            if size > bytes || waiting.len() + done.len() > count {
                return None;
            }
        }
    }
    Some(done)
}

/// 最前面、最外層且含逗號的一組大括號：`{`、各個逗號、`}` 的位置。
fn group(pattern: &str) -> Option<Vec<usize>> {
    let mut open: Vec<Vec<usize>> = Vec::new();
    let mut found: Option<Vec<usize>> = None;
    let mut chars = pattern.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            ESCAPE => {
                chars.next();
            }
            '{' => open.push(vec![at]),
            ',' => {
                if let Some(cuts) = open.last_mut() {
                    cuts.push(at);
                }
            }
            '}' => {
                let Some(mut cuts) = open.pop() else { continue };
                cuts.push(at);
                if cuts.len() > 2 && found.as_ref().is_none_or(|found| cuts[0] < found[0]) {
                    found = Some(cuts);
                }
            }
            _ => {}
        }
    }
    found
}

/// 以逗號切開；大括號內的逗號不算。
pub(super) fn split_list(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut parts) = (0usize, 0, Vec::new());
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            ESCAPE => {
                chars.next();
            }
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&text[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rule_paths/tests.rs`
```
use super::name::ESCAPE;
use super::*;

/// `pattern` 比對到 `yes` 的每一個，且比對不到 `no` 的任何一個。
#[track_caller]
fn check(pattern: &str, yes: &[&str], no: &[&str]) {
    let paths = RulePaths::new(&Value::Sequence(vec![pattern.into()]));
    for path in yes {
        assert!(paths.matches(Path::new(path)), "{pattern} 應比對到 {path}");
    }
    for path in no {
        assert!(!paths.matches(Path::new(path)), "{pattern} 不應比對到 {path}");
    }
}

#[test]
fn depth_follows_the_slashes() {
    check("**/*.ts", &["a.ts", "x/y/a.ts"], &["a.tsx"]);
    check("src/**/*", &["src/a", "src/x/y"], &["a", "lib/src/a", "src"]);
    check("src/**", &["src/a", "src/x/y"], &["lib/a"]);
    check("*.md", &["a.md", "x/y/a.md"], &["a.mdx"]);
    check("/*.md", &["a.md"], &["x/a.md"]);
    check("src/components/*.tsx", &["src/components/a.tsx"], &["src/components/x/a.tsx", "x/src/components/a.tsx"]);
    check("a/**/b/**/c", &["a/b/c", "a/x/b/y/z/c"], &["a/c", "a/b"]);
    check("*", &["a", "x/a"], &["../a", "/a", ""]);
}

#[test]
fn names_use_wildcards_and_sets() {
    check("/a*b*c", &["abc", "axbxbc"], &["ab", "abcd"]);
    check("/a?c", &["abc", "a說c"], &["ac"]);
    check("/[a-cx]1", &["b1", "x1"], &["d1", "-1"]);
    check("/[!a-c]", &["d"], &["a"]);
    check("/[]a-]", &["]", "a", "-"], &["b"]);
}

#[test]
fn a_bad_bracket_only_disables_its_own_pattern() {
    let paths = RulePaths::new(&Value::Sequence(vec!["photos [2024/**".into(), "*.md".into()]));
    assert!(!paths.matches(Path::new("photos [2024/a.jpg")) && paths.matches(Path::new("photos [2024/a.md")));
    check(&format!("photos {ESCAPE}[2024/**"), &["photos [2024/a.jpg"], &["photos 2/a.jpg"]);
    check(&format!("a{ESCAPE}"), &[], &["a"]);
}

#[test]
fn braces_multiply_and_nest() {
    check("/{a,b}/{c,d}/*.{ts,tsx}", &["a/c/x.ts", "b/d/x.tsx", "a/d/x.ts"], &["a/b/x.ts", "a/c/x.js"]);
    check("/{a,b{1,2}}", &["a", "b1", "b2"], &["b", "a1"]);
    check("/{a}{", &["{a}{"], &["a"]);
    let text = RulePaths::new(&"src/**/*.{ts,tsx}, docs/*.md".into());
    assert!(["src/a.tsx", "docs/a.md"].iter().all(|path| text.matches(Path::new(path))));
    assert!(!RulePaths::new(&Value::Null).matches(Path::new("a")));
}

#[test]
fn patterns_over_the_limit_stay_unexpanded() {
    // 2 的 9 次方是 512 個，第二個樣式加起來就超過 1000。
    let many = "{a,b}".repeat(9);
    let paths = RulePaths::new(&Value::Sequence(vec![many.as_str().into(), format!("{many}x").into(), "*.md".into()]));
    let name = "a".repeat(9);
    assert!(paths.matches(Path::new(&name)) && paths.matches(Path::new("x.md")));
    assert!(!paths.matches(Path::new(&format!("{name}x"))));
    assert!(paths.matches(Path::new(&format!("{many}x"))));
    check(&"{a,b}".repeat(5000), &[], &["a"]);
}

#[test]
fn many_wildcards_stay_fast() {
    let start = std::time::Instant::now();
    check(&format!("/{}b", "*a".repeat(200)), &[], &["a".repeat(2000).as_str()]);
    check(&format!("{}b", "**/a/".repeat(200)), &[], &["a/".repeat(2000).as_str()]);
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md.rs`（1 處，用 Edit）

1. 舊：
```
mod rules;
```
新：
```
pub mod rule_paths;
mod rules;
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd commit -m 'SA-182: 新增規則 paths 的解析與比對（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-2-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 6fe3eedd0de3d17a4b3ddea515975ae0558b9c9f
第 4 項輸出：
git status --short：無輸出（工作樹乾淨）
git show --stat HEAD：
commit 6fe3eedd0de3d17a4b3ddea515975ae0558b9c9f
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 15:34:56 2026 +0800

    SA-182: 新增規則 paths 的解析與比對（試跑）

 .../crates/oh-my-moda-agent/src/claude_md.rs       |  1 +
 .../oh-my-moda-agent/src/claude_md/rule_paths.rs   | 80 ++++++++++++++++++
 .../src/claude_md/rule_paths/braces.rs             | 98 ++++++++++++++++++++++
 .../src/claude_md/rule_paths/name.rs               | 89 ++++++++++++++++++++
 .../src/claude_md/rule_paths/tests.rs              | 73 ++++++++++++++++
 5 files changed, 341 insertions(+)
測試：未跑測試
