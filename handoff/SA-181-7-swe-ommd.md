# SA-181-7（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第七步：從設定物件讀取 apiKeyHelper 鍵（REQ-181 FR-181-01）。接續 SA-181-6-swe-ommd 的 64d18824f。只取出字串，不讀設定檔、不合併各層。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd`（分支 `SA-181-7-swe-ommd`，已建好）。

## 需求
- 鍵 `apiKeyHelper` 的值為字串時回傳該字串（原樣，不去空白）。
- 鍵不存在、值不是字串（數字、null、布林、物件、陣列）時回傳 None。
- 不做：讀取設定檔、合併各層、空白判斷（由 source 處理）、請求接線。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/settings.rs`
```
//! SA-181（REQ-181 FR-181-01）：從一個設定物件讀取 `apiKeyHelper` 鍵。
//! 只取出字串；來源是否可用由 `source` 決定，空白與未設由 `source::usable` 判斷。

use serde_json::Value;

const KEY: &str = "apiKeyHelper";

/// 設定物件中 `apiKeyHelper` 的字串值；鍵不存在或不是字串時為 `None`。
pub fn read(settings: &Value) -> Option<&str> {
    settings.get(KEY)?.as_str()
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/settings/tests.rs`
```
use super::read;
use serde_json::json;

#[test]
fn a_string_value_is_read() {
    let settings = json!({"apiKeyHelper": "echo tok-fake-123", "model": "moda"});
    assert_eq!(read(&settings), Some("echo tok-fake-123"));
}

#[test]
fn a_missing_key_is_none() {
    assert_eq!(read(&json!({"model": "moda"})), None);
    assert_eq!(read(&json!({})), None);
}

#[test]
fn a_value_that_is_not_a_string_is_none() {
    for value in [json!(7), json!(null), json!(true), json!({"command": "x"}), json!(["x"])] {
        assert_eq!(read(&json!({"apiKeyHelper": value})), None, "{value}");
    }
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod source;
```
新：
```
pub mod settings;
pub mod source;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd commit -m 'SA-181: 從設定物件讀取 apiKeyHelper 鍵（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-7-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-7-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit c85fefea3828565129c2fe7526a8aeb0fc184f07
git status --short：無輸出
git show --stat HEAD：
commit c85fefea3828565129c2fe7526a8aeb0fc184f07
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 23:56:23 2026 +0800

    SA-181: 從設定物件讀取 apiKeyHelper 鍵（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs   |  1 +
 .../oh-my-moda-agent/src/api_key_helper/settings.rs | 14 ++++++++++++++
 .../src/api_key_helper/settings/tests.rs            | 21 +++++++++++++++++++++
 3 files changed, 36 insertions(+)
未跑測試
