# SA-329（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第一步：解析訊息中的 `@路徑` 引用（REQ-301 FR-301-01、02、08、13 的解析部分）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd`（分支 `SA-329-swe-ommd`，已建好）。

## 需求
- `@` 在開頭或空白之後才算引用；路徑到下一個空白為止，去掉結尾的標點，完整名稱存在時以完整名稱優先。
- 含空白的路徑用雙引號；支援 `~/`、相對與絕對路徑。
- `#L2`、`#L2-3` 是行範圍；無效時算檔名的一部分。
- 同一檔案與範圍只算一次；最多留前 100 個，並回傳總數。
- 不做：讀檔、權限、附上內容、接到輸入流程。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions.rs`
```
//! SA-329（REQ-301 FR-301-01、02、08、13）：找出訊息中的 `@路徑` 引用。
//! 這裡只解析文字；讀檔、權限與附上內容由呼叫端負責。

mod range;

pub use range::Lines;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// 一則訊息最多處理的引用數。
pub const MAX_MENTIONS: usize = 100;

const QUOTE: char = 34u8 as char;
/// 句子的標點，寫在路徑結尾時不算路徑。
const TRAILING: [char; 6] = [',', '.', ';', ':', '!', '?'];

/// 一個引用：絕對路徑，以及要附上的行範圍。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mention {
    pub path: PathBuf,
    pub lines: Option<Lines>,
}

/// `kept` 依出現順序，最多 `MAX_MENTIONS` 個；`total` 是去重後的總數。
#[derive(Debug)]
pub struct Mentions {
    pub kept: Vec<Mention>,
    pub total: usize,
}

/// 相對路徑與 `~/` 的起點。
pub struct Places<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
}

/// 找出 `text` 中的引用。不存在的檔案也會列出，並計入上限。
pub fn find(text: &str, places: &Places) -> Mentions {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for written in scan(text) {
        let room = kept.len() < MAX_MENTIONS;
        let Some(mention) = places.mention(&written, room) else { continue };
        if seen.insert(mention.clone()) && room {
            kept.push(mention);
        }
    }
    Mentions { kept, total: seen.len() }
}

/// 訊息中 `@` 之後的文字，不含引號。
struct Written<'a> {
    name: &'a str,
    quoted: bool,
}

/// `@` 在開頭或空白之後才算引用。
fn scan(text: &str) -> Vec<Written<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    let mut boundary = true;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if boundary && c == '@' {
            let (written, next) = take(rest);
            found.extend(written);
            rest = next;
        }
        boundary = c.is_whitespace();
    }
    found
}

/// 取出 `@` 之後的路徑，以及還沒處理的文字。引號要在同一行內結束。
fn take(after: &str) -> (Option<Written<'_>>, &str) {
    if let Some(inner) = after.strip_prefix(QUOTE) {
        return match inner.split_once(QUOTE) {
            Some((name, next)) if !name.contains(char::is_control) => (Some(Written { name, quoted: true }), next),
            _ => (None, after),
        };
    }
    let end = after.find(char::is_whitespace).unwrap_or(after.len());
    let (name, next) = after.split_at(end);
    (Some(Written { name, quoted: false }), next)
}

impl Places<'_> {
    /// 去掉結尾標點前的完整名稱存在時，以完整名稱優先。`look` 為否時不查檔案系統。
    fn mention(&self, written: &Written, look: bool) -> Option<Mention> {
        let name = written.name;
        let (path, lines) = match range::split(name) {
            (_, None) if !written.quoted && !(look && self.resolve(name).exists()) => {
                range::split(name.trim_end_matches(TRAILING))
            }
            whole => whole,
        };
        (!path.is_empty()).then(|| Mention { path: self.resolve(path), lines })
    }

    /// 轉成絕對路徑，並去掉多餘的 `./` 與結尾的 `/`；`..` 保留，因為上一層可能是連結。
    fn resolve(&self, name: &str) -> PathBuf {
        let full = match (self.home, name.strip_prefix('~')) {
            (Some(home), Some("")) => home.to_path_buf(),
            (Some(home), Some(tail)) if tail.starts_with('/') => home.join(tail.trim_start_matches('/')),
            _ => self.cwd.join(name),
        };
        full.components().collect()
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/range.rs`
```
//! 引用結尾的行範圍：`#L2` 與 `#L2-3`。

/// 行號從 1 起算，頭尾都包含。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lines {
    pub first: usize,
    pub last: usize,
}

/// 分開路徑與行範圍。範圍無效時整段都是路徑。
pub(super) fn split(name: &str) -> (&str, Option<Lines>) {
    let parts = name.rsplit_once("#L").filter(|(path, _)| !path.is_empty());
    match parts.and_then(|(path, range)| Some((path, parse(range)?))) {
        Some((path, lines)) => (path, Some(lines)),
        None => (name, None),
    }
}

fn parse(range: &str) -> Option<Lines> {
    let (first, last) = range.split_once('-').unwrap_or((range, range));
    let lines = Lines { first: number(first)?, last: number(last)? };
    (lines.first <= lines.last).then_some(lines)
}

fn number(text: &str) -> Option<usize> {
    let digits = text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|n| digits && *n > 0)
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/tests.rs`
```
use super::{Lines, MAX_MENTIONS, Mentions, Places, QUOTE, find};
use std::path::Path;

const NEWLINE: char = 10u8 as char;

fn run(text: &str) -> Mentions {
    find(text, &Places { cwd: Path::new("/work"), home: Some(Path::new("/home/me")) })
}

fn paths(text: &str) -> Vec<String> {
    run(text).kept.iter().map(|found| found.path.display().to_string()).collect()
}

fn lines(text: &str) -> Option<(usize, usize)> {
    run(text).kept[0].lines.map(|Lines { first, last }| (first, last))
}

#[test]
fn starts_at_the_beginning_or_after_whitespace() {
    assert_eq!(paths("@a.txt"), ["/work/a.txt"]);
    assert_eq!(paths(&format!("see{NEWLINE}@a.txt end")), ["/work/a.txt"]);
    for text in ["x@a.txt", "`@a.txt`", "(@a.txt)", "@", "a @ b", "@...", ""] {
        assert!(paths(text).is_empty(), "{text}");
    }
}

#[test]
fn accepts_every_kind_of_path() {
    assert_eq!(paths("@./a.txt @/abs/b.txt @~/c.txt @dir/"), ["/work/a.txt", "/abs/b.txt", "/home/me/c.txt", "/work/dir"]);
    assert_eq!(paths("@../out/o.txt @~ @~other/x"), ["/work/../out/o.txt", "/home/me", "/work/~other/x"]);
}

#[test]
fn quotes_allow_spaces_on_one_line() {
    assert_eq!(paths(&format!("@{QUOTE}sp ace.txt{QUOTE}, @b.txt")), ["/work/sp ace.txt", "/work/b.txt"]);
    assert_eq!(lines(&format!("@{QUOTE}sp ace.txt#L4{QUOTE}")), Some((4, 4)));
    for text in [format!("@{QUOTE}open"), format!("@{QUOTE}{QUOTE}"), format!("@{QUOTE}a{NEWLINE}b{QUOTE}")] {
        assert!(paths(&text).is_empty(), "{text}");
    }
}

#[test]
fn drops_punctuation_unless_the_file_exists() {
    assert_eq!(paths("@a.txt, and @b.txt. @c.txt?!"), ["/work/a.txt", "/work/b.txt", "/work/c.txt"]);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("odd."), "x").unwrap();
    let found = find("@odd. @odd.,", &Places { cwd: dir.path(), home: None });
    let names: Vec<_> = found.kept.iter().map(|found| found.path.clone()).collect();
    assert_eq!(names, [dir.path().join("odd."), dir.path().join("odd")]);
}

#[test]
fn line_ranges() {
    assert_eq!(lines("@a.txt#L2-3"), Some((2, 3)));
    assert_eq!(lines("@a.txt#L2,"), Some((2, 2)));
    assert_eq!(paths("@a.txt#L2-3."), ["/work/a.txt"]);
    for name in ["a.txt#L0", "a.txt#L3-2", "a.txt#L", "a.txt#L+1", "a.txt#L1-", "a.txt#2", "#L2"] {
        let text = format!("@{name}");
        assert_eq!((paths(&text), lines(&text)), (vec![format!("/work/{name}")], None));
    }
}

#[test]
fn repeated_mentions_count_once() {
    let found = run("@a.txt @./a.txt @a.txt, @a.txt#L1");
    assert_eq!((found.kept.len(), found.total), (2, 2));
}

#[test]
fn keeps_the_first_hundred() {
    let text: String = (0..120).map(|n| format!("@f{n} @f0 ")).collect();
    let found = run(&text);
    assert_eq!((found.kept.len(), found.total), (MAX_MENTIONS, 120));
    assert_eq!(found.kept[99].path, Path::new("/work/f99"));
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod live_reply;
```
新：
```
pub mod live_reply;
pub mod mentions;
```

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd commit -m 'SA-329: 解析訊息中的 @路徑 引用（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

SA-329（試跑）已完成。
commit: e2f9cd73bbd9a73fb15c3451ee6a40ba75345104

第 4 項原始輸出：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd status --short
```
（無輸出）
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd show --stat HEAD
commit e2f9cd73bbd9a73fb15c3451ee6a40ba75345104
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 17:09:58 2026 +0800

    SA-329: 解析訊息中的 @路徑 引用（試跑）

 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs      |   1 +
 oh-my-moda/crates/oh-my-moda-agent/src/mentions.rs | 112 +++++++++++++++++++++
 .../crates/oh-my-moda-agent/src/mentions/range.rs  |  28 ++++++
 .../crates/oh-my-moda-agent/src/mentions/tests.rs  |  75 ++++++++++
 4 files changed, 216 insertions(+)
```

測試：未跑測試（交接單為試跑，未執行 cargo test）。

## 退回修正 1
`tests.rs` 的無效範圍清單少了 `a.txt#2`，寫成重複的 `a.txt#L`。依序完成 M1 到 M4，指令逐字照抄。

M1 修正，用 Bash 執行：
```
perl -pi -e 's/a[.]txt#L(?=", "#L2")/a.txt#2/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/tests.rs
```
M2 核對，用 Bash 執行 `sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/tests.rs`，必須是：
```
b00c8b441da063c5523a79bb875c11a9808bf0386034cc2ed7340cf39600181b
```
不同就停下來回報，不要自行改檔，不要提交。

M3 提交，用 Bash 執行：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd commit -m 'SA-329: 補回漏掉的測試案例（試跑）' -- oh-my-moda/crates/oh-my-moda-agent/src/mentions/tests.rs
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd status --short
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-ommd log -1 --format=%H
```
SA-329 退回修正 1 已完成（試跑）。
M3 commit: d2e68b621ed8b332946f5b89603c3e3fccea6d7f
git status --short：無輸出（乾淨）。
測試：未跑測試。
