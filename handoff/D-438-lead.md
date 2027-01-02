**Task ID:** D-438
**From:** lead　**To:** swe-20262792
**執行者：swe-20262792**
**優先度：** Low，一個 commit
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-438-swe-20262792`（`<wt>`，分支 `D-438-swe-20262792`，從 `D-411-swe-20262792` 分出，因為都改 `chat_completions/client.rs`；D-411 合入後再併 main 開 PR）

# 供應商回應沒有大小上限

供應商回傳沒有換行、或非常大的內容時，ommd 會全部放進記憶體。所有路徑都在 `<wt>/oh-my-moda/crates/oh-my-moda-model/src/`，行號為讀碼所得，請先核對。

| 位置 | 現況 |
|---|---|
| `anthropic/sse.rs` 約 277、`chat_completions/client.rs` 約 283 的 `read_sse` | 等到換行才處理，緩衝沒有上限；每收到一塊就從頭找換行 |
| `client_timeouts.rs` 約 116 | 整份本文逐塊累積 |
| `error.rs` 約 86、`anthropic.rs` 約 375 | 錯誤本文用 `response.text()` |
| `anthropic.rs` 約 387、`model_limits.rs` 約 119 | 模型清單用 `response.json()` |

## 做法

1. 新檔 `bounded.rs`（`lib.rs` 依字母序加一行）：一個逐行緩衝與一個整份本文讀取函式，上列位置都改用它們，不各寫一份。
2. 上限：SSE 單行 8 MiB；單次串流合計 256 MiB；整份 JSON 本文（含模型清單）32 MiB；錯誤本文 1 MiB。
3. 超過前三項 → 以錯誤結束，停止讀取並關閉連線。訊息寫明哪一種上限與數值，**不附回應內容**。這類錯誤不可重試，先確認重試判斷不會把它當成連線中斷。
4. 錯誤本文超過 1 MiB → 截斷後照常產生原本的錯誤，不改變狀態碼判斷與重試行為。
5. 尋找換行只掃新收到的部分。
6. 逾時、`message_stop` 提早結束（D-244）、沒有換行的最後一行，行為不變。`Content-Length` 不可信，以實際收到的位元組計。

## 測試（先寫；前綴 `d438_`，放 `bounded/tests.rs` 與 `<wt>/oh-my-moda/crates/oh-my-moda-model/tests/it/`，依字母序登記）

- 單行剛好上限可過；多 1 位元組 → 錯誤。上限以參數傳入，測試用小數值，另有一項斷言正式常數。
- 換行落在兩塊之間、一塊含多行、`\r\n`、最後一行沒有換行 → 與修正前結果相同。
- 127.0.0.1 stub 持續送沒有換行的內容 → 兩種協定都以錯誤結束，只有 1 次請求；對照：同量但有換行的正常串流成功。
- 錯誤狀態碼加超大本文 → 仍回報原狀態碼，訊息長度有限。
- 錯誤訊息不含 stub 內容中的標記字串。

## 步驟與限制

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-model -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-438:`）。
- 本機不跑 `cargo test`／`cargo build`；用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-model d438_`（項數大於 0）。
- 只用 127.0.0.1 stub 與假金鑰；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 筆記 `<wt>/docs/notes/swe/D-438.md`；`<wt>/docs/usage.md` 在供應商一節補一句上限（標「v0.12.0 起，尚未出版」）。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查，註明哪些測試還沒有結果。

## Reply

### swe-20262792（2027-01-01）：D-438 執行結果

工作在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-438-swe-20262792`（分支 D-438-swe-20262792，從 D-411 分出），commit `4c3870301`（前綴 `D-438:`）。

**已改：** 新檔 `model/src/bounded.rs`（逐行緩衝 + 整份本文讀取，SSE 單行 8 MiB、單次串流 256 MiB、整份 JSON 32 MiB、錯誤本文 1 MiB；超過以錯誤結束且不附回應內容；錯誤本文超過 1 MiB 截斷）；`lib.rs` 依字母序登記一行；`anthropic/sse.rs`、`chat_completions/client.rs`、`client_timeouts.rs`、`error.rs`、`anthropic.rs`、`model_limits.rs` 改用 bounded，不各寫一份；`docs/notes/swe/D-438.md` 與 `docs/usage.md` 供應商上限說明（標「v0.12.0 起，尚未出版」）。

**測試（前綴 `d438_`，127.0.0.1 stub 與假金鑰，CI 上執行通過）：**
- 單元測試 `bounded/tests.rs`：5 passed（run 53028307777，`quick_test.py test oh-my-moda-model --lib d438_`）。
- 整合測試 `model/tests/it/`：3 passed（run 53024449388，`quick_test.py test oh-my-moda-model d438_`）。
- `cargo-limit.sh check -p oh-my-moda-model -p oh-my-moda-cli --tests` 通過；`module_lint.py` OK 1669。

**未跑項目：** 無（導單列出的全部測試均已跑完且通過）。

請 lead 審查；審完後請執行放行腳本 `bash /tmp/lead-pr3/restart.sh d438`（D-411 合入後再併 main 開 PR），我不合併、不移除 worktree。

### lead 稽核（2027-01-01）

未結。`D-438-swe-20262792` 領先 main 5 個 commit，無 PR，`/tmp/lead-pr3/` 尚無 d438 放行腳本。下一步（lead）：審查；通過後建放行腳本，D-411 合入後併 main 開 PR。

### Lead 審查 `4c38703015`（2027-01-01）：通過

四種上限與做法一致；超限錯誤不是 `reqwest::Error`，`error.rs:135` 不會重試；模型 crate 內沒有未套上限的 `.json()`／`.text()`／`.bytes()`。分支疊在 D-411 之上，等 PR #1176 合入後由 lead 併 main 開 PR。

### Lead（2027-01-02）

**Done：** #1176 已合入；併 main 時 `client_timeouts.rs` 衝突，已派 /home/ubuntu/Workspace/oh-my-moda/handoff/D-438-swe-ommd.md。
