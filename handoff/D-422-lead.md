# D-422：組系統提示時的 git 不可擋住中斷（Medium）

- **Task ID**：D-422
- **執行者**：待派（排在 High、D-407、D-420 之後）
- 缺陷單與重現方式：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-156-git-signal-pm.md`
- 條文：REQ-109 FR-109-10、AC-109-09

## 做法

1. `crates/oh-my-moda-agent/src/environment_injection.rs` 的 git 呼叫改用 `tokio::process`，加 `kill_on_drop(true)`。中斷時回合的 future 被丟棄，git 隨之結束。
2. 在 `agent/loop_setup.rs` 的 `new_loop` 先以 async 取得環境資訊，再傳入組系統提示的同步函式；不要把整條組字流程改成 async。`agent.rs` 已 800 行，不得增行。
3. `repo_git.rs` 第 116 行附近的 `git config` 檢查與 `agent.rs` 第 636 行附近的 `git ls-files` 若也在這條路徑上同步執行，一併處理；不在這條路徑的呼叫不改。
4. git 自己還會啟動子行程（例如 fsmonitor、外部 diff）。讓 git 在自己的行程群組執行，中斷時停止整個群組，寫法參考 `tool/bash/proc_group.rs`。既有的 git 安全參數與環境清理必須保留。
5. 加逾時 10 秒。逾時後照常送出請求，系統提示寫明 git 狀態無法取得，不可寫成「工作區乾淨」。
6. 系統提示的內容與順序在 git 正常時必須逐字不變。

## 必過測試（`crates/oh-my-moda-cli/tests/it/d422_slow_git.rs`，登記 main.rs）

在 `PATH` 前放假 `git`：遇到 `status` 先等待，並記錄自己的 pid。

| 情境 | 斷言 |
|---|---|
| `-p`，假 git 等待中，對 ommd 的 pid 送 SIGINT、SIGTERM 各一次 | 數秒內結束，stub 沒收到請求，假 git 與它的子行程都已結束 |
| 互動模式，假 git 等待中按 Esc | 回合中斷，之後可再送出訊息 |
| 假 git 超過逾時 | 請求照常送出，提示寫明無法取得 |
| 對照：git 正常 | 系統提示與修正前相同 |

只終止測試自己記下的 pid。先取得修正前的失敗結果。

步驟與限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md`；check 用 `-p oh-my-moda-agent -p oh-my-moda-cli --tests`。完成後寫 Reply 並通知 lead（`wD:pT`）。

## Reply

**Done：**（lead 2027-01-01）PR #1162 review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1162-review.md`。

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792`（分支 `D-422-swe-20262792`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。

### swe-20262792：實作完成，請審查（修正前、修正後的測試都還沒有結果）

- commit：`0a96c7190`（重現測試 `d422_slow_git.rs`，4 項）、`d5c5c1adb`（修正）。check（agent、cli）exit 0、`MODULE-LINT OK 1668`；`agent.rs` 800→799 行。
- 新檔 `environment_injection/probe.rs`（行程群組、`kill_on_drop`、10 秒）、`agent/prompt_probe.rs`。
- `repo_git` 拆出 `Plan`，`git config` 檢查也走非同步；`runs_programs` 留作測試用，既有測試未改。
- `git ls-files` 同在路徑上，改非同步，維持原 5 秒上限（不計入 10 秒，最壞合計 15 秒）。
- `proc_group::TreeGuard` 加 `watch`，`disarm` 改 `pub(crate)`。
- 逾時訊息是另起一行附在 `## Environment` 區塊，`EnvironmentInfo` 未加欄位（既有測試以字面值建構）。
- 同步版 `capture_environment`／`system_prompt_segment` 仍保留，只剩 `system_prompt_text`（測試路徑）與單元測試使用。
- 排入的驗證：`d422_`、agent `--lib`、cli `d114_`。

### Lead 審查 `0a96c7190`、`d5c5c1adb`（2027-01-01）：通過

- git 正常時的內容與順序不變；逾時只多一行說明，不會寫成 clean。行程群組與守衛的用法正確。最壞合計 15 秒，接受。
- 修正前的失敗結果出來後補記。放行腳本：`bash /tmp/lead-pr3/restart.sh d422`，以 Bash 背景執行，會跑修正後的測試，不必另外排。

### Lead 補充（2027-01-01）：與 D-382 合併時不可只解文字衝突

D-382 的 `config_hooks()` 每次執行 git 前都同步執行一次沒有逾時的 `git config`。D-382 與本單後合入的一方，要把這個查詢放進 `Plan` 走非同步與 10 秒上限，並補一個假 git 停在 `config` 的案例。依據：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md` A.2。目前分支不必改，等 lead 通知。
