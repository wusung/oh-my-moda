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

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792`（分支 `D-422-swe-20262792`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。
