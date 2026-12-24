# SA-181-8（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第八步：helper 執行的稽核行格式（REQ-181 FR-181-09）。接續 SA-181-7-swe-ommd 的 c85fefea3。只產生一行文字，不寫檔、不讀時鐘。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd`（分支 `SA-181-8-swe-ommd`，已建好）。

## 需求
- 格式：`apiKeyHelper audit ts=<時間戳> layer=<層> trigger=<原因> duration_ms=<n> result=<ok|fail:類別>`。
- 層名：managed、user、project、local；原因名：initial、ttl、401、403、jwt-expired。
- 失敗類別只寫名稱（spawn、exit、timeout、empty），不寫 helper 的輸出。
- 時間戳由呼叫端傳入，函式不讀時鐘。
- 不做：寫入 --debug-file、實際執行 helper、接到請求流程。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/audit.rs`
```
//! SA-181（REQ-181 FR-181-09）：`--debug-file` 的稽核行。
//! 只含時間戳、來源層、觸發原因、耗時與結果類別；不含憑證與 helper 的 stdout、stderr。

use super::Failure;
use super::source::Layer;

/// 觸發重跑 helper 的原因（FR-181-09）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Initial,
    Ttl,
    Unauthorized,
    Forbidden,
    JwtExpired,
}

impl Trigger {
    pub fn name(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Ttl => "ttl",
            Self::Unauthorized => "401",
            Self::Forbidden => "403",
            Self::JwtExpired => "jwt-expired",
        }
    }
}

/// 失敗類別的名稱。
fn class(failure: Failure) -> &'static str {
    match failure {
        Failure::Spawn => "spawn",
        Failure::Exit => "exit",
        Failure::Timeout => "timeout",
        Failure::Empty => "empty",
    }
}

/// 一行稽核紀錄。`failure` 為 `None` 表示成功。時間戳由呼叫端給定，這裡不讀時鐘。
pub fn line(timestamp: &str, layer: Layer, trigger: Trigger, duration_ms: u64, failure: Option<Failure>) -> String {
    let result = match failure {
        None => "ok".to_string(),
        Some(failure) => format!("fail:{}", class(failure)),
    };
    format!(
        "apiKeyHelper audit ts={timestamp} layer={} trigger={} duration_ms={duration_ms} result={result}",
        layer.name(),
        trigger.name()
    )
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/audit/tests.rs`
```
use super::{Trigger, line};
use crate::api_key_helper::Failure;
use crate::api_key_helper::source::Layer;

#[test]
fn a_successful_run_is_recorded_with_its_layer_and_trigger() {
    assert_eq!(
        line("2026-12-25T00:10:00Z", Layer::User, Trigger::Ttl, 12, None),
        "apiKeyHelper audit ts=2026-12-25T00:10:00Z layer=user trigger=ttl duration_ms=12 result=ok"
    );
}

#[test]
fn failures_record_only_the_class() {
    assert_eq!(
        line("t", Layer::Managed, Trigger::Unauthorized, 30000, Some(Failure::Timeout)),
        "apiKeyHelper audit ts=t layer=managed trigger=401 duration_ms=30000 result=fail:timeout"
    );
    assert_eq!(
        line("t", Layer::User, Trigger::JwtExpired, 3, Some(Failure::Exit)),
        "apiKeyHelper audit ts=t layer=user trigger=jwt-expired duration_ms=3 result=fail:exit"
    );
}

#[test]
fn trigger_names_match_the_spec() {
    let names: Vec<&str> = [Trigger::Initial, Trigger::Ttl, Trigger::Unauthorized, Trigger::Forbidden, Trigger::JwtExpired]
        .iter()
        .map(|trigger| trigger.name())
        .collect();
    assert_eq!(names, ["initial", "ttl", "401", "403", "jwt-expired"]);
}

#[test]
fn project_layer_is_named_in_the_record() {
    assert!(line("t", Layer::Project, Trigger::Initial, 0, None).contains("layer=project"));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod flight;
```
新：
```
pub mod audit;
pub mod flight;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd commit -m 'SA-181: helper 執行的稽核行格式（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-8-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-8-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
632ef88a42693ccc122c7f94b37c47477171b15a

第 4 項原始輸出：

```
commit 632ef88a42693ccc122c7f94b37c47477171b15a
Author: wusung <twkoci@gmail.com>
Date:   Fri Dec 25 00:07:15 2026 +0800

    SA-181: helper 執行的稽核行格式（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  1 +
 .../oh-my-moda-agent/src/api_key_helper/audit.rs   | 53 ++++++++++++++++++++++
 .../src/api_key_helper/audit/tests.rs              | 37 +++++++++++++
 3 files changed, 91 insertions(+)
 create mode 100644 oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/audit.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/audit/tests.rs
```

測試：未跑測試（本單規定不跑 cargo）。
