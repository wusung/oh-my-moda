# SA-181-4（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第四步：single-flight，同一時間只執行一次 helper（REQ-181 FR-181-10）。接續 SA-181-3-swe-ommd 的 3312d5cb9。只做同步原語與測試，不接請求。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd`（分支 `SA-181-4-swe-ommd`，已建好）。

## 需求
- `SingleFlight::run`：沒有執行中的呼叫時執行 producer 並回傳結果；有執行中的呼叫時等待並回傳同一次的結果，不再執行。
- 執行完後到達的呼叫會開始新的一次執行（不做快取，快取由 TTL 負責）。
- 不做：接到 api_key_helper 的 fetch、與快取的整合、錯誤傳播的特別處理。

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

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/flight.rs`
```
//! SA-181（REQ-181 FR-181-10）：single-flight。同一時間只執行一次 helper；其餘同時到達的呼叫等待該次結果。
//! 等待中到達的呼叫不會再執行；執行完後才到達的呼叫會開始新的一次執行。

use std::sync::{Condvar, Mutex};

/// 同時只執行一個 producer；等待中的呼叫取得它的結果。
#[derive(Debug)]
pub struct SingleFlight<T: Clone> {
    state: Mutex<State<T>>,
    done: Condvar,
}

#[derive(Debug)]
struct State<T> {
    running: bool,
    last: Option<T>,
}

impl<T: Clone> SingleFlight<T> {
    pub fn new() -> Self {
        Self { state: Mutex::new(State { running: false, last: None }), done: Condvar::new() }
    }

    /// 若沒有執行中的呼叫，執行 `produce` 並回傳其結果；否則等待執行中的那次並回傳它的結果。
    pub fn run(&self, produce: impl FnOnce() -> T) -> T {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.running {
            while state.running {
                state = self.done.wait(state).unwrap_or_else(|e| e.into_inner());
            }
            return state.last.clone().expect("a finished run leaves its result");
        }
        state.running = true;
        drop(state);
        let value = produce();
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.running = false;
        state.last = Some(value.clone());
        self.done.notify_all();
        value
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/flight/tests.rs`
```
use super::SingleFlight;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

#[test]
fn concurrent_callers_share_one_run() {
    let flight = Arc::new(SingleFlight::new());
    let runs = Arc::new(AtomicUsize::new(0));
    let callers = 6;
    let start = Arc::new(Barrier::new(callers));
    let handles: Vec<_> = (0..callers)
        .map(|_| {
            let (flight, runs, start) = (Arc::clone(&flight), Arc::clone(&runs), Arc::clone(&start));
            thread::spawn(move || {
                start.wait();
                flight.run(|| {
                    runs.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(300));
                    "tok-fake-1".to_string()
                })
            })
        })
        .collect();
    let values: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert!(values.iter().all(|v| v == "tok-fake-1"), "{values:?}");
}

#[test]
fn a_later_call_runs_again() {
    let flight = SingleFlight::new();
    let runs = AtomicUsize::new(0);
    let produce = || runs.fetch_add(1, Ordering::SeqCst) + 1;
    assert_eq!(flight.run(produce), 1);
    assert_eq!(flight.run(produce), 2);
    assert_eq!(runs.load(Ordering::SeqCst), 2);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod jwt;
```
新：
```
pub mod flight;
pub mod jwt;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd commit -m 'SA-181: single-flight，同時只執行一次 helper（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-4-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-4-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit: c79e6bcd860b5aec343eb451d8a499a9f0ed32b0
status --short：(無輸出，乾淨)
show --stat HEAD：
commit c79e6bcd860b5aec343eb451d8a499a9f0ed32b0
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 22:24:33 2026 +0800

    SA-181: single-flight，同時只執行一次 helper（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  1 +
 .../oh-my-moda-agent/src/api_key_helper/flight.rs  | 45 ++++++++++++++++++++++
 .../src/api_key_helper/flight/tests.rs             | 39 +++++++++++++++++++
 3 files changed, 85 insertions(+)
未跑測試
