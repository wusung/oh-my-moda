# SA-181-5（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第五步：apiKeyHelper 的設定來源（REQ-181 FR-181-01、OQ-4、AC-181-08）。接續 SA-181-4-swe-ommd 的 c79e6bcd8。只做來源判斷的純函式，不讀設定檔。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd`（分支 `SA-181-5-swe-ommd`，已建好）。

## 需求
- managed 與 user（含 OMD_SETTINGS_FILE）來源的值可以使用，原樣回傳。
- project、local 來源的值一律不使用（回傳 None）。
- 未設或只有空白的值視為未設。
- 提供層名稱，供 debug log 與警告使用。
- 不做：讀取設定檔、合併各層、stderr 警告的輸出、請求接線。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/source.rs`
```
//! SA-181（REQ-181 FR-181-01、OQ-4、AC-181-08）：`apiKeyHelper` 的設定來源。
//! managed 與 user（含 `OMD_SETTINGS_FILE`）的值可以執行；project 與 local 的值會被解析，但不執行（OQ-4：沒有 workspace trust）。

/// 設定檔的來源層。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Managed,
    User,
    Project,
    Local,
}

impl Layer {
    /// debug log 與警告用的層名稱。
    pub fn name(self) -> &'static str {
        match self {
            Self::Managed => "managed",
            Self::User => "user",
            Self::Project => "project",
            Self::Local => "local",
        }
    }
}

/// `value` 來自 `layer` 時可以執行的命令；project、local 來源、空白或未設都回傳 `None`。
pub fn usable(value: Option<&str>, layer: Layer) -> Option<String> {
    let command = value?;
    let trusted = matches!(layer, Layer::Managed | Layer::User);
    (trusted && !command.trim().is_empty()).then(|| command.to_string())
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/source/tests.rs`
```
use super::{Layer, usable};

#[test]
fn managed_and_user_values_are_used() {
    assert_eq!(usable(Some("echo tok-fake-123"), Layer::Managed), Some("echo tok-fake-123".to_string()));
    assert_eq!(usable(Some("echo tok-fake-123"), Layer::User), Some("echo tok-fake-123".to_string()));
}

#[test]
fn project_and_local_values_are_not_used() {
    for layer in [Layer::Project, Layer::Local] {
        assert_eq!(usable(Some("echo tok-fake-123"), layer), None, "{}", layer.name());
    }
}

#[test]
fn missing_or_blank_values_are_unset() {
    for value in [None, Some(""), Some("   ")] {
        assert_eq!(usable(value, Layer::User), None, "{value:?}");
    }
}

#[test]
fn layer_names_match_the_settings_layers() {
    assert_eq!(Layer::Managed.name(), "managed");
    assert_eq!(Layer::User.name(), "user");
    assert_eq!(Layer::Project.name(), "project");
    assert_eq!(Layer::Local.name(), "local");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod ttl;
```
新：
```
pub mod source;
pub mod ttl;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd commit -m 'SA-181: apiKeyHelper 的設定來源判斷（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-5-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-5-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
REPLY-DONE: commit 5573e2adec07ed094b80dbec03a51687f630a6ad
第 4 項輸出：
git status --short：(無輸出，乾淨)
git show --stat HEAD：
commit 5573e2adec07ed094b80dbec03a51687f630a6ad
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 23:10:31 2026 +0800

    SA-181: apiKeyHelper 的設定來源判斷（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  1 +
 .../oh-my-moda-agent/src/api_key_helper/source.rs  | 33 ++++++++++++++++++++++
 .../src/api_key_helper/source/tests.rs             | 29 +++++++++++++++++++
 3 files changed, 63 insertions(+)
測試：未跑測試
