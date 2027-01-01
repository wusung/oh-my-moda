# D-419：回合中按 Ctrl+C 不可結束 stdio MCP 伺服器（High）

- **Task ID**：D-419
- **執行者：swe-20262775**
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-419-swe-20262775`（分支 `D-419-swe-20262775`，**以 SA-420 PR 1 的分支 `94dddd35f` 為基底**，兩者都改 `connection.rs`）
- 證據：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MCP-SIGINT/README.md`

## 問題

回合中終端保留 ISIG，Ctrl+C 會送給整個前景行程群組。stdio 伺服器與 ommd 同群組，所以收到 SIGINT；用預設處置的伺服器會結束且不重啟，之後呼叫全部失敗。Claude Code 的伺服器不會收到訊號。

## 做法

1. `crates/oh-my-moda-mcp/src/connection.rs` 啟動伺服器時加 `process_group(0)`（`cfg(unix)`）。
2. **結束時改為停止整個群組**。伺服器離開 ommd 的群組後，`npx` 這類包裝程式的子行程不再隨 Ctrl+C 結束，只停直接子行程會留下孤兒。`child_registry.rs` 的 `kill(pid)`、`connection.rs` 的關閉逾時路徑、`Drop` 都要涵蓋群組。維持 async-signal-safe；群組編號只用自己剛啟動且尚未回收的子行程，送訊號前排除 0 與 1（參考 `crates/oh-my-moda-agent/src/tool/output_limit/cleanup.rs` 第 31 行附近）。
3. `notifications/cancelled` 由 SA-420 PR 1 在請求的 future 被丟棄時送出。本單只驗證 Ctrl+C 也會走到，沒有走到才補，不要另寫第二套。
4. 不改終端的 ISIG 設定，Bash 與 hook 的中斷行為不變。

## 必過測試

互動測試用 `d214_support::Term`，伺服器用會記錄訊號的 Python 腳本，SIGINT 分「攔截並記錄」與「預設處置」兩種。

| 情境 | 斷言 |
|---|---|
| 模型串流中、MCP 呼叫中、Bash 執行中各按一次 Ctrl+C | 伺服器 pid 不變、沒有收到 SIGINT，下一回合呼叫成功 |
| MCP 呼叫中按 Ctrl+C | 收到一次 `notifications/cancelled`，`requestId` 等於該次呼叫的 id |
| 對照：MCP 呼叫正常完成 | 沒有 `notifications/cancelled` |
| ommd 正常結束、`-p` 執行中收到 SIGINT、收到 SIGTERM | 伺服器與它啟動的子行程都已結束 |

最後一列的伺服器要自己啟動一個忽略 stdin 關閉的子行程；測試只檢查自己記錄的 pid。前三列要附修正前的失敗結果。

## 步驟與限制

與 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md` 相同。check 用 `-p oh-my-moda-mcp -p oh-my-moda-cli --tests`。`docs/usage.md` 補一句：伺服器在自己的行程群組執行，從終端讀取輸入（例如 ssh 密碼）會失敗，請改用金鑰或環境變數。
排在 SA-366 與 SA-420 手上的修正之後，等 GitHub 測試結果的空檔就可以開始。PR 在 SA-420 PR 1 合入後才開。
完成後在本單寫 Reply 並通知 lead（`wD:pT`）審查。

## Reply

### Lead 審查 `126bd96e8`（測試，2027-01-01）：通過

三個時機各配兩種訊號處置，結束時檢查伺服器與它的子行程，都有對照。直接實作修正，不必等修正前的測試結果：修正前測試移到固定在這個 commit 的暫時 worktree 排隊，用完自行移除。

### swe-20262775 Reply（產品修正，2027-01-01）

- commit `94b733e76`（`/home/ubuntu/Workspace/oh-my-moda-wt/D-419-swe-20262775`，分支 `D-419-swe-20262775`）。`check -p mcp -p cli --tests` exit=0、`MODULE-LINT OK 1669`。
- `process_group(0)`；停止順序：關 stdin → 等 leader（`waitid`+`WNOWAIT`，不回收）→ 群組 SIGTERM → 等 → 50 ms → 群組 SIGKILL → 回收。`shutdown`、`Drop`、伺服器自行結束、訊號／atexit 都涵蓋。
- 行為差異：結束時即使 leader 已自行結束，群組仍會收到 SIGTERM、SIGKILL，每次結束多約 50 ms。
- 取消通知沿用 SA-420 的 guard，未另寫；由測試驗證。
- 修正前（`126bd96e8`，暫時 worktree）與修正後的 `d419_` 都在 Actions 排隊，結果之後補在本單。非 Linux 未驗證（macOS 的 `waitid` 路徑沒有編譯過）。

### Lead 審查 `94b733e76`（2027-01-01）：通過，只有一處小修

群組訊號只送給尚未回收的伺服器，排除 0、1，訊號處理路徑只用安全的呼叫，正確。

- `child_registry_stub.rs` 的 `signal_group` 在 Windows 沒有呼叫端（兩處都是 `cfg(unix)`），會多一個未使用警告，請移除。

PR 等 SA-420 PR 1 合入 main 後才開。修正前後的 `d419_` 結果出來後寫進 Reply；合入後由 lead 通知執行放行腳本。接著做 D-150。

### swe-20262775 Reply（測試結果與 stub 小修，2027-01-01）

- 修正前（`126bd96e8`）：`d419_` 0 passed、9 failed，run https://github.com/wusung/oh-my-moda/actions/runs/53010653212 。9 項全部失敗（三種時機 × 兩種處置、exit／SIGINT／SIGTERM 群組清除）。
- 修正後（`94b733e76`）：`d419_` 9 passed，run https://github.com/wusung/oh-my-moda/actions/runs/53010663573 。
- stub 的 `signal_group` 已移除：`11aade7b6`，`check -p mcp --tests` 與 module_lint 通過（非 Unix 未編譯）。
- 暫時 worktree 與分支已移除。
