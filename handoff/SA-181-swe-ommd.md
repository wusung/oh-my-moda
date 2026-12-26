# SA-181（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第一步：執行 apiKeyHelper 命令並取得憑證（REQ-181 FR-181-02、05；OQ-1 裁決：逾時 30 秒、三次、固定 100ms 間隔）。只做執行與失敗類別的純函式，不接設定、快取、重跑與請求。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd`（分支 `SA-181-swe-ommd`，已建好）。

## 需求
- 以 /bin/sh -c 執行，stdout 去除尾端換行作為憑證；stderr 不納入。
- 逾時 30 秒，超時即殺掉子行程，計為一次失敗（類別 timeout）。
- 非零退出、空輸出、無法啟動各為一種失敗類別。
- 最多三次，嘗試之間固定 100 毫秒，不退避。
- 錯誤訊息只含失敗類別與「apiKeyHelper」字樣，不含 stdout 或 stderr。
- 不做：設定鍵讀取、TTL 快取、401／403 重跑、請求端接線、來源限制（OQ-4）。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`
```
//! SA-181（REQ-181 FR-181-02、04、05）：執行 `apiKeyHelper` 命令、取得憑證，失敗時重試。
//! 只負責執行與結果；設定讀取、快取、重跑時機與請求端的接線由呼叫端負責。

use std::fmt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// 最多嘗試次數（FR-181-05）。
pub const ATTEMPTS: u32 = 3;
/// 單次逾時（OQ-1 裁決）。
pub const TIMEOUT: Duration = Duration::from_secs(30);
/// 嘗試之間的固定間隔（OQ-1 裁決，不指數退避）。
pub const RETRY_INTERVAL: Duration = Duration::from_millis(100);

const NEWLINE: char = 10u8 as char;
const CARRIAGE_RETURN: char = 13u8 as char;
const POLL: Duration = Duration::from_millis(10);

/// 失敗類別。錯誤訊息只含類別，不含 stdout 或 stderr。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// 無法啟動 `/bin/sh`。
    Spawn,
    /// 非零退出。
    Exit,
    /// 超過逾時。
    Timeout,
    /// 輸出為空（去除尾端換行後）。
    Empty,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Spawn => "spawn",
            Self::Exit => "exit",
            Self::Timeout => "timeout",
            Self::Empty => "empty",
        };
        write!(f, "apiKeyHelper failed ({kind}) after {ATTEMPTS} attempts")
    }
}

/// 以預設的次數、逾時與間隔執行 `command`。
pub fn fetch(command: &str) -> Result<String, Failure> {
    fetch_with(command, ATTEMPTS, TIMEOUT, RETRY_INTERVAL)
}

/// 最多 `attempts` 次執行 `command`；成功回傳去除尾端換行後的 stdout，失敗回傳最後一次的類別。
pub fn fetch_with(command: &str, attempts: u32, timeout: Duration, interval: Duration) -> Result<String, Failure> {
    let mut last = Failure::Exit;
    for attempt in 0..attempts.max(1) {
        if attempt > 0 {
            thread::sleep(interval);
        }
        match run_once(command, timeout) {
            Ok(value) => return Ok(value),
            Err(failure) => last = failure,
        }
    }
    Err(last)
}

fn run_once(command: &str, timeout: Duration) -> Result<String, Failure> {
    let mut child = Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Failure::Spawn)?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return Err(Failure::Exit);
                }
                break;
            }
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Failure::Timeout);
            }
            Ok(None) => thread::sleep(POLL),
            Err(_) => return Err(Failure::Exit),
        }
    }
    let output = child.wait_with_output().map_err(|_| Failure::Exit)?;
    let text = String::from_utf8_lossy(&output.stdout);
    let value = text.trim_end_matches([NEWLINE, CARRIAGE_RETURN]);
    if value.is_empty() { Err(Failure::Empty) } else { Ok(value.to_string()) }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/tests.rs`
```
use super::{Failure, fetch_with};
use std::fs;
use std::time::{Duration, Instant};

const NEWLINE: char = 10u8 as char;
const ONE: u32 = 1;
const SHORT: Duration = Duration::from_millis(200);
const NONE: Duration = Duration::from_millis(0);

#[test]
fn stdout_is_the_credential_without_the_trailing_newline() {
    assert_eq!(fetch_with("echo tok-fake-123", ONE, SHORT, NONE), Ok("tok-fake-123".to_string()));
    assert_eq!(fetch_with("echo a; echo b", ONE, SHORT, NONE), Ok(format!("a{NEWLINE}b")));
}

#[test]
fn empty_output_fails() {
    assert_eq!(fetch_with("true", ONE, SHORT, NONE), Err(Failure::Empty));
}

#[test]
fn non_zero_exit_is_retried_three_times() {
    let dir = tempfile::tempdir().unwrap();
    let count = dir.path().join("count");
    let command = format!("echo x >> {}; exit 1", count.display());
    assert_eq!(fetch_with(&command, 3, SHORT, NONE), Err(Failure::Exit));
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 3);
}

#[test]
fn a_slow_helper_is_killed_at_the_timeout() {
    let started = Instant::now();
    assert_eq!(fetch_with("sleep 5", ONE, Duration::from_millis(200), NONE), Err(Failure::Timeout));
    assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
}

#[test]
fn errors_never_contain_the_output() {
    let failure = fetch_with("echo SECRET-VALUE; echo ERR-TEXT >&2; exit 1", ONE, SHORT, NONE).unwrap_err();
    let text = failure.to_string();
    assert!(text.contains("apiKeyHelper") && text.contains("exit"), "{text}");
    assert!(!text.contains("SECRET-VALUE") && !text.contains("ERR-TEXT"), "{text}");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod api_error;
```
新：
```
pub mod api_error;
pub mod api_key_helper;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd commit -m 'SA-181: 執行 apiKeyHelper 命令並取得憑證（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
2632afecc
git status --short：(無輸出，乾淨)
git show --stat HEAD：commit 2632afecc753c791ed30ae3ce4e11df5b1108ad9
3 files changed, 143 insertions(+)
  .../crates/oh-my-moda-agent/src/api_key_helper.rs  | 99 ++++++++++++++++++++++
  .../oh-my-moda-agent/src/api_key_helper/tests.rs   | 43 +++++++++++
  oh-my-moda/crates/oh-my-moda-agent/src/lib.rs      | 1 +
未跑測試
