# D-257 第三版：沙箱啟動失敗時立即終止並回報原因

**Task ID:** D-257
**From:** lead　**To:** swe-ommd
**執行者：swe-ommd**
**優先度：** Medium；排在 D-230、D-347 之後
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-257-v3-swe-20262802`（`<wt>`，從 main 新開；**不沿用** `D-257-swe-20262802` 的兩個 commit）

本單取代 `D-257-lead.md` 與 `D-257-swe-20262802.md` 的做法。開工前先讀完本單。

## 問題

`pidfd_open` 失敗，或 `--info-fd` 內容不完整時，`supervise()` 回 `Process::Unknown`，但沒有終止 `bwrap`。`bwrap` 一直等 `--block-fd`，命令停到逾時才結束，也沒有原因。

監督執行緒不知道 `bwrap` 的行程編號，所以前兩版都沒有終止它。

## 絕對不可違反

**`bwrap` 還活著時，關閉 `--block-fd` 的寫入端（`gate`）等於執行命令。** 只有確認沙箱已結束，才可以讓 `gate` 被丟棄。

## 做法（只改 `tool/sandbox/` 下的檔案，呼叫端不改）

以下路徑以 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/tool/` 為根。

1. **取得行程編號。** `sandbox/bwrap.rs` `prepare` 的 `pre_exec` 裡，清除 `FD_CLOEXEC` 之後，把 `libc::getpid()` 的 4 個位元組（`to_ne_bytes`）用 `libc::write` 寫進 `info_fd`；寫入不是 4 個位元組就回錯誤。`getpid`、`write` 可在 `fork` 之後呼叫，不可配置記憶體。`systemd-run --scope` 是原地 `exec`，編號不變；請以測試確認。
2. **讀取。** `supervise` 先讀 4 個位元組得到 `outer`，再用 `read_pid` 讀 JSON。
   - 一個位元組都沒有就 EOF：命令沒有啟動，回 `Process::Gone`。
   - 收到 `outer` 之後，讀 JSON 最多等 10 秒：每次讀取前用 `poll` 等剩餘時間，逾時視為失敗。ommd 自己也持有寫入端，`bwrap` 活著時不會有 EOF，所以必須有時限。
3. **失敗時（`Err` 分支）依序：**
   1. `net` 呼叫 `release_child()`。此時 `fork` 已完成，可以安全丟棄。
   2. 對 `outer` 的行程群組送 `SIGKILL`，沿用 `bash/proc_group.rs`（約 200 行）的檢查，不送給 0 與 1。`bwrap` 帶 `--die-with-parent`，外層結束時核心會終止沙箱內的行程。
   3. 確認結束：等 `Wait` 的父端 socket 出現 `POLLHUP`，最多 5 秒。沙箱內外所有行程都結束後，子端才會全部關閉。在 `sandbox/net/setup.rs` 的 `Wait` 加 `pub fn all_exited(&self, timeout_ms) -> bool`。只看 `POLLHUP`，不看 `POLLIN`。
   4. 已結束 → `Process::Gone`。沒有確認 → `Process::Unknown`，並以 `std::mem::forget` 保留 `gate`，留到 ommd 結束。
   5. 兩種情況都設定 `refused`，例如 `沙箱啟動失敗：無法監看沙箱的行程（<錯誤>）`。結尾不要寫「命令未執行」，`finish` 會加。
4. **`gate` 的丟棄。** 現在 `Started._pipes` 在 `close` 結束時會關閉 `gate`。第 3 點的 `Unknown` 不可再放進 `_pipes`，`_pipes` 的 `gate` 改為 `Option<PipeWriter>`。
5. **`mount_check.rs` `has_exited`。** `poll` 回 `-1` 且錯誤是 `EINTR` 時，用剩餘時間重試：
   ```rust
   let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(0) as u64);
   loop {
       let left = deadline.saturating_duration_since(Instant::now()).as_millis() as libc::c_int;
       // poll(…, left)：回 1 → true；回 -1 且 EINTR → 繼續；其他 → false
   }
   ```
   第 2、3 點的 `poll` 也要同樣處理。

正常路徑的行為不變，不加啟動前探測。

## 失敗注入

`supervise` 內讀環境變數 `OMMD_TEST_SANDBOX_FAULT`，**只在 `#[cfg(debug_assertions)]` 編入**：
- `pidfd`：把 `open_pidfd` 的結果換成 `Err(EPERM)`。
- `info`：讀到 `outer` 後，把 JSON 的讀取結果換成 `Err(InvalidData)`。

## 測試（先寫；修正前必須失敗）

`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d257_sandbox_start_fail.rs`，依字母序在 `main.rs` 加一行 `mod`。用真的 `bwrap`，隔離 HOME，前綴 `d257_`。命令為 `echo ran > marker`。

| 案例 | 斷言 | 對照 |
|---|---|---|
| `pidfd`、`info` 各一，前景 | `marker` 不存在；5 秒內有結果；結果含原因與「命令未執行」 | 不設環境變數：`marker` 存在 |
| `pidfd`、`info` 各一，背景（`run_in_background`） | 同上，任務狀態為失敗 | 同上 |
| 失敗之後 | 專案目錄沒有佔位檔；沒有殘留的 `bwrap`（以隔離專案的路徑比對命令列） | — |
| 失敗後再跑一次正常命令 | 成功 | — |
| 設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時的 `pidfd` | 同第 1 列；環境沒有 `systemd-run` 時印 `SKIPPED` 並寫進 Reply | — |

單元測試（agent `--lib`，前綴 `d257_`）：`has_exited` 等待期間收到訊號仍等到行程結束；`timeout_ms` 為負數時立即返回。

## 步驟

每一步都把指令的實際輸出貼到 Reply。

1. 讀本單與 `sandbox/bwrap.rs`、`sandbox/mount_check.rs`、`sandbox/net/setup.rs`。
2. 寫測試與注入點，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-cli` 通過後 commit（`D-257: 測試`），跑 `quick_test.py test oh-my-moda-cli d257_`，記下失敗輸出。
3. 實作第 1～5 點。`check oh-my-moda-agent`、`check oh-my-moda-cli`、`python3 -I <wt>/scripts/py/module_lint.py` 都通過後 commit（`D-257: 修正`）。**沒有編譯通過不可 commit。**
4. 跑 `quick_test.py test oh-my-moda-agent --lib` 與 `quick_test.py test oh-my-moda-cli d257_`，項數要大於 0，log 沒有 `SKIPPED`（最後一列除外）。
5. 更新 `<wt>/docs/usage.md` 的 D-257 那一行（標「v0.12.0 起，尚未出版」）與 `<wt>/docs/notes/swe/D-257.md`，commit。
6. 在 Reply 對照第 1～5 點，逐點寫出檔案與行號。**停下等 lead 審查，不要開 PR。**

限制：不改 sysctl、AppArmor；不放寬既有斷言；不用 `git add -A`、`git stash`、`git reset --hard`、`--amend`。

**相鄰工作：** D-439 第 2 段的第 4 個 commit 也會改 `supervise`，後合者解衝突並重跑 `d257_`、`d439_`。

## Reply

### lead 稽核（2027-01-01）

**Done：** 已派 swe-ommd，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-257-swe-20262802.md`（worktree `D-257-swe-20262802`，領先 main 2 個 commit）。
