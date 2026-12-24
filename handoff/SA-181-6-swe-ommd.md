# SA-181-6（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第六步：project、local 來源的 apiKeyHelper 被忽略時的提示文字（REQ-181 FR-181-07、AC-181-08）。接續 SA-181-5-swe-ommd 的 5573e2ade。只產生文字，不寫 stderr 與 debug log。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd`（分支 `SA-181-6-swe-ommd`，已建好）。

## 需求
- project 與 local 來源：回傳固定的一行提示 `apiKeyHelper ignored (project-scoped source requires trust)`。
- managed 與 user 來源：不回傳提示。
- 文字是常數，測試比對完整字串。
- 不做：寫到 stderr、寫 debug log、請求接線。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/notice.rs`
```
//! SA-181（REQ-181 FR-181-07、AC-181-08）：project、local 來源的 `apiKeyHelper` 被忽略時的提示文字。
//! 只回傳文字；寫到 stderr 與 debug log 由呼叫端負責。

use super::source::Layer;

/// stderr 的一行提示（FR-181-07）。
pub const IGNORED: &str = "apiKeyHelper ignored (project-scoped source requires trust)";

/// `layer` 的值被忽略時回傳提示；managed、user 來源被採用，不需要提示。
pub fn ignored(layer: Layer) -> Option<&'static str> {
    match layer {
        Layer::Project | Layer::Local => Some(IGNORED),
        Layer::Managed | Layer::User => None,
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/notice/tests.rs`
```
use super::{IGNORED, ignored};
use crate::api_key_helper::source::Layer;

#[test]
fn project_and_local_sources_get_the_one_line_notice() {
    assert_eq!(ignored(Layer::Project), Some(IGNORED));
    assert_eq!(ignored(Layer::Local), Some(IGNORED));
    assert_eq!(IGNORED, "apiKeyHelper ignored (project-scoped source requires trust)");
}

#[test]
fn managed_and_user_sources_get_no_notice() {
    assert_eq!(ignored(Layer::Managed), None);
    assert_eq!(ignored(Layer::User), None);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod source;
```
新：
```
pub mod notice;
pub mod source;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd commit -m 'SA-181: apiKeyHelper 被忽略時的提示文字（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-6-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-6-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 64d18824f6cfaf67ac915603ebd7078ae0c4903a

`git status --short`（原始輸出）：
 M oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs
?? oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/notice.rs
?? oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/notice/

`git show --stat HEAD`（原始輸出）：
commit 64d18824f6cfaf67ac915603ebd7078ae0c4903a
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 23:32:53 2026 +0800

    SA-181: apiKeyHelper 被忽略時的提示文字（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs      |  1 +
 .../oh-my-moda-agent/src/api_key_helper/notice.rs      | 18 ++++++++++++++++++
 .../src/api_key_helper/notice/tests.rs                 | 15 +++++++++++++++
 3 files changed, 34 insertions(+)

測試：未跑測試（交接單說明不跑 cargo）
