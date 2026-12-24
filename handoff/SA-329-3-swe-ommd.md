# SA-329-3（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第三步：`@路徑` 引用的讀取權限，以及一則訊息要附上的全部內容（REQ-301 FR-301-05、06、08）。接續 SA-329-2-swe-ommd 的 b29faa45c。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd`（分支 `SA-329-3-swe-ommd`，已建好）。

## 需求
- 引用不詢問；命中 deny 或 ask 規則、在工作目錄圍欄之外、路徑無法解析時不附。
- 連結以實際指向的檔案判斷；開檔用判斷過的同一個路徑。
- 目錄清單不列出被 deny 的名稱。
- 權限不允許的原因固定一句，不透露檔案是否存在。
- 同一檔案的不同寫法只附一次。
- 不做：接到輸入流程、總量上限、記憶檔。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/access.rs`
```
//! SA-329（REQ-301 FR-301-06）：引用的讀取權限。
//! 引用視同使用者要求的 Read：不詢問，但 deny 規則與工作目錄圍欄照常適用；ask 規則視為不附。

use super::Places;
use oh_my_moda_config::block::Fence;
use oh_my_moda_config::path_rules::normalize::absolute;
use oh_my_moda_config::path_rules::{self, AccessKind, FileAccess, HiddenPaths, Roots};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::PermissionsSettings;
use std::path::{Path, PathBuf};

/// 一則訊息共用的權限判斷。
pub struct Access<'a> {
    permissions: &'a PermissionsSettings,
    cwd: &'a Path,
    roots: Roots,
    hidden: HiddenPaths,
    fence: Option<Fence>,
}

impl<'a> Access<'a> {
    /// `fence` 來自 `block::read_fence`；沒有限制時為 `None`。
    pub fn new(permissions: &'a PermissionsSettings, places: &Places<'a>, fence: Option<Fence>) -> Self {
        let roots = Roots::current(places.cwd, places.home);
        let hidden = HiddenPaths::new(permissions, &roots);
        Self { permissions, cwd: places.cwd, roots, hidden, fence }
    }

    /// 可以讀取時回傳要開啟的路徑。開檔必須用這個路徑，才會與判斷的是同一個檔案。
    pub fn readable(&self, path: &Path) -> Option<PathBuf> {
        let path = absolute(path.to_str()?, self.cwd, None);
        let open = path_rules::unresolvable(&path).is_none() && self.inside(&path) && !self.restricted(&path);
        open.then_some(path)
    }

    /// 目錄清單中可以出現的項目。
    pub fn visible(&self, path: &Path) -> bool {
        self.inside(path) && !self.hidden.hides(path)
    }

    fn inside(&self, path: &Path) -> bool {
        self.fence.as_ref().is_none_or(|fence| fence.allows(path))
    }

    /// 舊規則比對文字，所以絕對路徑與相對於目前目錄的寫法都要判斷。
    fn restricted(&self, path: &Path) -> bool {
        let relative = path.strip_prefix(self.cwd).ok();
        let mut texts = std::iter::once(path).chain(relative).map(Path::to_string_lossy);
        texts.any(|raw| {
            let access = FileAccess { kind: AccessKind::Read, raw: &raw, path };
            let decision = path_rules::evaluate(self.permissions, "Read", &access, &self.roots);
            matches!(decision, RuleDecision::Deny(_) | RuleDecision::Ask(_))
        })
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/collect.rs`
```
//! SA-329（REQ-301 FR-301-05、06、08）：一則訊息要附上的全部內容，以及沒有附上的引用。

use super::access::Access;
use super::content::attach;
use super::{Places, find};
use std::collections::HashSet;
use std::path::PathBuf;

/// 權限不允許時的原因。檔案不存在時也相同，不透露檔案是否存在。
pub const BLOCKED: &str = "not allowed by permission settings";

#[derive(Debug)]
pub struct Collected {
    /// 要附上的文字，依引用的順序。
    pub attached: Vec<String>,
    /// 沒有附上的路徑與原因。
    pub skipped: Vec<(PathBuf, String)>,
    /// 訊息中的引用總數；大於 `MAX_MENTIONS` 時，超出的部分沒有處理。
    pub total: usize,
}

/// 讀取 `text` 引用的檔案與目錄。`text` 本身不變，由呼叫端照原樣送出。
pub fn collect(text: &str, places: &Places, access: &Access, max_tokens: u64) -> Collected {
    let found = find(text, places);
    let mut out = Collected { attached: Vec::new(), skipped: Vec::new(), total: found.total };
    let mut seen = HashSet::new();
    for mut mention in found.kept {
        let Some(path) = access.readable(&mention.path) else {
            out.skipped.push((mention.path, BLOCKED.to_string()));
            continue;
        };
        mention.path = path;
        // 不同寫法可能是同一個檔案，例如 `sub/../a.txt` 與 `a.txt`。
        if !seen.insert(mention.clone()) {
            continue;
        }
        match attach(&mention, max_tokens, &|path| access.visible(path)) {
            Ok(text) => out.attached.push(text),
            Err(reason) => out.skipped.push((mention.path, reason)),
        }
    }
    out
}

#[cfg(all(test, unix))]
mod tests;
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/collect/tests.rs`
```
use super::super::access::Access;
use super::super::{MAX_MENTIONS, Places};
use super::{BLOCKED, Collected, collect};
use oh_my_moda_config::settings::PermissionsSettings;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// `a.txt`、`sec.txt`、指向 `sec.txt` 的 `link`，以及空目錄 `sub`。
fn project() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "plain body").unwrap();
    fs::write(dir.path().join("sec.txt"), "hidden body").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("sec.txt"), dir.path().join("link")).unwrap();
    dir
}

/// 規則以 `//` 開頭表示絕對路徑，不受會話起始目錄影響。
fn rule(dir: &Path, name: &str) -> String {
    format!("Read(/{}/{name})", dir.display())
}

fn run(dir: &Path, permissions: &PermissionsSettings, text: &str) -> Collected {
    let places = Places { cwd: dir, home: None };
    collect(text, &places, &Access::new(permissions, &places, None), 1000)
}

#[test]
fn denied_files_are_not_read() {
    let dir = project();
    let deny = vec![rule(dir.path(), "sec.txt"), rule(dir.path(), "gone.txt")];
    let permissions = PermissionsSettings { deny, ..Default::default() };
    let found = run(dir.path(), &permissions, "@a.txt @sec.txt @./sec.txt @sub/../sec.txt @link @gone.txt @none.txt");
    assert_eq!(found.attached.len(), 1);
    assert!(found.attached[0].contains("plain body"));
    let blocked: Vec<_> = found.skipped.iter().filter(|(_, reason)| reason == BLOCKED).collect();
    // 被擋的檔案不論存在與否，原因都相同；沒有規則的 `none.txt` 是另一種原因。
    assert_eq!((blocked.len(), found.skipped.len()), (4, 5), "{found:?}");
    assert!(found.skipped[4].0.ends_with("none.txt") && found.skipped[4].1 != BLOCKED);
}

#[test]
fn ask_rules_do_not_attach() {
    let dir = project();
    let permissions = PermissionsSettings { ask: vec![rule(dir.path(), "a.txt")], ..Default::default() };
    let found = run(dir.path(), &permissions, "@a.txt");
    assert!(found.attached.is_empty() && found.skipped[0].1 == BLOCKED, "{found:?}");
}

#[test]
fn a_directory_hides_denied_names() {
    let dir = project();
    let permissions = PermissionsSettings { deny: vec![rule(dir.path(), "sec.txt")], ..Default::default() };
    let found = run(dir.path(), &permissions, "@./");
    let names: Vec<_> = found.attached[0].lines().skip(1).collect();
    assert_eq!(names, ["a.txt", "sub/"]);
}

#[test]
fn the_same_file_is_attached_once() {
    let dir = project();
    let found = run(dir.path(), &PermissionsSettings::default(), "@a.txt @sub/../a.txt @a.txt#L1");
    assert_eq!((found.attached.len(), found.skipped.len()), (2, 0));
}

#[test]
fn missing_files_count_towards_the_limit() {
    let dir = project();
    let missing: String = (0..MAX_MENTIONS).map(|n| format!("@none{n} ")).collect();
    let found = run(dir.path(), &PermissionsSettings::default(), &format!("{missing} @a.txt"));
    assert_eq!((found.attached.len(), found.skipped.len(), found.total), (0, 100, 101));
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions.rs`（1 處，用 Edit）

1. 舊：
```
pub mod content;
```
新：
```
pub mod access;
pub mod collect;
pub mod content;
```

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd commit -m 'SA-329: 判斷 @路徑 引用的讀取權限並彙整附件（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-3-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-3-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 95d9c2197412868d6c1a55b6a1ebf7b64e78747e
未跑測試

第 4 項原始輸出：
=== STATUS ===
=== SHOW --STAT ===
commit 95d9c2197412868d6c1a55b6a1ebf7b64e78747e
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 17:46:55 2026 +0800

    SA-329: 判斷 @路徑 引用的讀取權限並彙整附件（試跑）

 oh-my-moda/crates/oh-my-moda-agent/src/mentions.rs |  2 +
 .../crates/oh-my-moda-agent/src/mentions/access.rs | 55 ++++++++++++++++
 .../oh-my-moda-agent/src/mentions/collect.rs       | 46 ++++++++++++++++
 .../oh-my-moda-agent/src/mentions/collect/tests.rs | 73 ++++++++++++++++++++++
 4 files changed, 176 insertions(+)
