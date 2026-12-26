# SA-181-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第二步：helper 輸出的記憶體 TTL 快取（REQ-181 FR-181-03）。接續 SA-181-swe-ommd 的 2632afecc。只做 TTL 解析與快取的純函式，不接請求與重跑。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd`（分支 `SA-181-2-swe-ommd`，已建好）。

## 需求
- TTL 來自 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS`：整數毫秒，接受科學記號與底線分隔；未設、無法解析或負數用預設 5 分鐘。
- 快取只存在記憶體，過期判定以呼叫端傳入的時間為準。
- 存入新值會覆蓋舊值與時間；TTL 為 0 時不回傳任何值。
- 不做：接到請求、401／403 重跑、JWT 過期判定、單次飛行。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/ttl.rs`
```
//! SA-181（REQ-181 FR-181-03）：helper 輸出的記憶體快取與 TTL。
//! 只保存在記憶體，不寫入磁碟（FR-181-02）。過期判定以呼叫端傳入的時間為準，方便測試。

use std::time::{Duration, Instant};

/// 預設 TTL：5 分鐘（FR-181-03）。
pub const DEFAULT_TTL: Duration = Duration::from_secs(300);

/// 解析 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS`：整數毫秒，接受科學記號與底線分隔（對齊 CC）。
/// 未設、無法解析或為負數時用預設值。
pub fn parse_ttl(value: Option<&str>) -> Duration {
    let cleaned: String = value.unwrap_or_default().trim().chars().filter(|c| *c != '_').collect();
    match cleaned.parse::<f64>() {
        Ok(millis) if millis.is_finite() && millis >= 0.0 => Duration::from_millis(millis as u64),
        _ => DEFAULT_TTL,
    }
}

/// 一個憑證值與取得的時間。
#[derive(Debug)]
pub struct Cache {
    ttl: Duration,
    entry: Option<(String, Instant)>,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self { ttl, entry: None }
    }

    /// `now` 時仍在 TTL 內的值；過期或沒有時為 `None`。
    pub fn get(&self, now: Instant) -> Option<&str> {
        let (value, at) = self.entry.as_ref()?;
        (now.saturating_duration_since(*at) < self.ttl).then_some(value.as_str())
    }

    /// 以 `now` 為取得時間保存新值，覆蓋舊值。
    pub fn store(&mut self, value: String, now: Instant) {
        self.entry = Some((value, now));
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/ttl/tests.rs`
```
use super::{Cache, DEFAULT_TTL, parse_ttl};
use std::time::{Duration, Instant};

const ONE_SECOND: Duration = Duration::from_secs(1);

#[test]
fn ttl_defaults_and_accepts_milliseconds_in_several_spellings() {
    assert_eq!(parse_ttl(None), DEFAULT_TTL);
    assert_eq!(parse_ttl(Some("1000")), ONE_SECOND);
    assert_eq!(parse_ttl(Some("1e3")), ONE_SECOND);
    assert_eq!(parse_ttl(Some("1_000")), ONE_SECOND);
    assert_eq!(parse_ttl(Some(" 1000 ")), ONE_SECOND);
    assert_eq!(parse_ttl(Some("0")), Duration::ZERO);
}

#[test]
fn bad_ttl_values_use_the_default() {
    for value in ["", "abc", "-5", "inf", "NaN"] {
        assert_eq!(parse_ttl(Some(value)), DEFAULT_TTL, "{value}");
    }
}

#[test]
fn a_stored_value_is_returned_until_the_ttl_passes() {
    let start = Instant::now();
    let mut cache = Cache::new(ONE_SECOND);
    assert_eq!(cache.get(start), None);
    cache.store("tok-fake-1".to_string(), start);
    assert_eq!(cache.get(start + Duration::from_millis(999)), Some("tok-fake-1"));
    assert_eq!(cache.get(start + ONE_SECOND), None);
}

#[test]
fn storing_again_replaces_the_value_and_its_time() {
    let start = Instant::now();
    let mut cache = Cache::new(ONE_SECOND);
    cache.store("old".to_string(), start);
    let later = start + Duration::from_millis(900);
    cache.store("new".to_string(), later);
    assert_eq!(cache.get(later + Duration::from_millis(500)), Some("new"));
}

#[test]
fn zero_ttl_never_returns_a_value() {
    let start = Instant::now();
    let mut cache = Cache::new(Duration::ZERO);
    cache.store("x".to_string(), start);
    assert_eq!(cache.get(start), None);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
mod tests;
```
新：
```
pub mod ttl;
mod tests;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd commit -m 'SA-181: helper 輸出的記憶體 TTL 快取（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-2-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit: 5dcb2e9e95e96a102f291f5d6764f2d49ad3a477

第 4 項原始輸出：
```
---STATUS---
---SHOW STAT---
commit 5dcb2e9e95e96a102f291f5d6764f2d49ad3a477
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 21:35:15 2026 +0800

    SA-181: helper 輸出的記憶體 TTL 快取（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  2 +
 .../oh-my-moda-agent/src/api_key_helper/ttl.rs     | 44 +++++++++++++++++++
 .../src/api_key_helper/ttl/tests.rs                | 49 ++++++++++++++++++++++

 3 files changed, 95 insertions(+)
```

測試：未跑測試。
