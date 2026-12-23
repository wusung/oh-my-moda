# D-231 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-231（defect，Low）：計時測試以經過時間 1 秒為上限，高負載時偶發失敗；改成不受負載影響的比例判定。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd`（分支 `D-231-swe-ommd`，已建好）。

## 需求
- 量這個執行緒的 CPU 時間，不量經過時間。
- 比較取代 1,000 行與 5,000 行的耗時，各取 3 次的最小值；5,000 行不得超過 1,000 行的 6 倍。
- 只改測試，不改實作。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit；路徑一律用絕對路徑。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，引號前不要另外加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改步驟 1 的一個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/file_change/tests.rs`（2 處）
1. 第 5 行 `use std::time::{Duration, Instant};` 換成：
```rust
use std::time::Duration;
```
2. 檔尾從 `/// C6／NFR-307-01。` 到最後一個 `}`（第 293～304 行，整個 `replacing_five_thousand_lines_takes_less_than_a_second` 測試）換成：
```rust
/// 這個執行緒用掉的 CPU 時間；不受同時執行的其他工作影響。
fn cpu_time() -> Duration {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime 只寫入 `now`。
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) }, 0);
    Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
}

/// 取代全部 `count` 行並顯示提示的 CPU 時間；取 3 次的最小值。
fn time_to_replace(count: usize) -> Duration {
    let text = |tag: &str| (0..count).map(|i| format!("{tag} {i} some ordinary source code text on this line\n")).collect::<String>();
    let dir = Dir::with(text("old"));
    let args = json!({"path": dir.file(), "content": text("new")});
    let omitted = format!("  … {} lines ", count * 2 - 1000);
    let run = |_| {
        let start = cpu_time();
        let shown = ask("write", &args, WIDE);
        let took = cpu_time() - start;
        assert!(shown.iter().any(|l| l.starts_with(&omitted)), "{}", shown.len());
        took
    };
    (0..3).map(run).min().unwrap()
}

/// C6／NFR-307-01。取代 1,000 行就會用完比對步數的上限，之後的耗時最多與行數成正比（5 倍）。
/// 沒有步數上限時約為 25 倍。
#[test]
fn replacing_five_thousand_lines_takes_time_in_proportion() {
    let (small, large) = (time_to_replace(1000), time_to_replace(5000));
    assert!(large < small * 6, "1,000 行 {small:?}，5,000 行 {large:?}");
}
```

## 步驟 2：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd diff`。應只有 1 個檔。
2. Bash，貼原始輸出：`grep -nE 'Instant|takes_less_than' /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/file_change/tests.rs`。必須沒有輸出。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd add oh-my-moda/crates`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd commit -m 'D-231: 計時測試改為比較 CPU 時間的比例（試跑）'`。
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-ommd show --stat HEAD`。
5. 用 Edit 把本檔最後一行換成 commit hash、步驟 4 的原始輸出，以及沒有做的事（未跑測試）。只印在對話裡不算完成。

## Reply

commit hash：8e9bda48074e9b6fde73a6e221abeb13925cf8e6

步驟 4 原始輸出：
```
status-exit: 0
commit 8e9bda48074e9b6fde73a6e221abeb13925cf8e6
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 22:26:06 2026 +0800

    D-231: 計時測試改為比較 CPU 時間的比例（試跑）

 .../src/approval_prompt/file_change/tests.rs       | 39 ++++++++++++++++------
 1 file changed, 29 insertions(+), 10 deletions(-)
```
（`git status --short` 無輸出，表示工作目錄乾淨。）

未做的事：未跑測試（ handoff 規則禁止跑 cargo、執行 ommd；此為試跑，成果不進系統，不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform）。
