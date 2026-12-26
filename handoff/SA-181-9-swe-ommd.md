# SA-181-9（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第九步：請求回 401 或 403 時是否重跑 helper（REQ-181 FR-181-04(a)）。接續 SA-181-8-swe-ommd 的 632ef88a4。只做判斷函式，不接請求。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd`（分支 `SA-181-9-swe-ommd`，已建好）。

## 需求
- 狀態 401 或 403，且憑證來自 helper、未設 ANTHROPIC_AUTH_TOKEN：回傳對應原因（Unauthorized 或 Forbidden，沿用稽核行的 Trigger）。
- 其他狀態（200、400、429、500、503 等）回傳 None。
- 憑證不是來自 helper，或設了 ANTHROPIC_AUTH_TOKEN：回傳 None。
- 不做：實際重送請求、重跑 helper、JWT 判定的接線、CLAUDE_CODE_SKIP_*_AUTH。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/retry.rs`
```
//! SA-181（REQ-181 FR-181-04(a)）：請求回 401 或 403 時，是否重跑 helper。
//! 只有憑證來自 helper，且沒有設定 `ANTHROPIC_AUTH_TOKEN` 時才重跑；其他情況照常回傳錯誤。

use super::audit::Trigger;

/// `status` 為 401 或 403 且憑證來自 helper、未設 `ANTHROPIC_AUTH_TOKEN` 時，回傳重跑的原因。
pub fn on_status(status: u16, from_helper: bool, auth_token_set: bool) -> Option<Trigger> {
    if !from_helper || auth_token_set {
        return None;
    }
    match status {
        401 => Some(Trigger::Unauthorized),
        403 => Some(Trigger::Forbidden),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/retry/tests.rs`
```
use super::on_status;
use crate::api_key_helper::audit::Trigger;

#[test]
fn helper_credentials_are_retried_on_401_and_403() {
    assert_eq!(on_status(401, true, false), Some(Trigger::Unauthorized));
    assert_eq!(on_status(403, true, false), Some(Trigger::Forbidden));
}

#[test]
fn other_statuses_are_not_retried() {
    for status in [200, 400, 429, 500, 503] {
        assert_eq!(on_status(status, true, false), None, "{status}");
    }
}

#[test]
fn a_credential_that_is_not_from_the_helper_is_not_retried() {
    assert_eq!(on_status(401, false, false), None);
    assert_eq!(on_status(403, false, false), None);
}

#[test]
fn an_auth_token_setting_disables_the_retry() {
    assert_eq!(on_status(401, true, true), None);
    assert_eq!(on_status(403, true, true), None);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod settings;
```
新：
```
pub mod retry;
pub mod settings;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd commit -m 'SA-181: 請求回 401／403 時是否重跑 helper（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-9-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-9-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 02ab492283fc2c1354852c3219e5adc1872b347d

git status --short：（無輸出）
git show --stat HEAD：
commit 02ab492283fc2c1354852c3219e5adc1872b347d
Author: wusung <twkoci@gmail.com>
Date:   Fri Dec 25 00:28:30 2026 +0800

    SA-181: 請求回 401／403 時是否重跑 helper（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  1 +
 .../oh-my-moda-agent/src/api_key_helper/retry.rs   | 19 +++++++++++++++
 .../src/api_key_helper/retry/tests.rs              | 27 ++++++++++++++++++++++
 3 files changed, 47 insertions(+)

測試：未跑測試
