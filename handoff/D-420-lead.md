# D-420：SessionStart hook 的過長內容沒有存檔（Medium）

- **Task ID**：D-420
- **執行者：swe-20262796**（D-413 之後、SA-437 之前）
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-420-swe-20262796`（分支 `D-420-swe-20262796`，從 main 分出）
- qa 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-346.md`；規格另見 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 中 SessionStart 存檔的一節，兩者不同時以本單為準並回報

## 原因（lead 讀碼確認，main 仍存在）

`crates/oh-my-moda-agent/src/loop_/stop_hook.rs` 的 `shorten` 用 `output_limit::current()` 取得存檔位置，它只在回合執行期間有值。`loop_/session_start.rs` 的 `record` 在回合開始前呼叫，所以取不到，超過 10,000 字元的內容遺失。`-p` 與互動模式都經過同一個 `record`。

## 做法

1. `SessionStartHooks` 建立時從 agent 取得該會話的存檔位置（`tool_results`），`record` 用它存檔。`shorten` 拆出一個明確接收存檔位置的版本，回合內的呼叫端維持原樣。
2. `/clear`、恢復會話時，檔案要存在**新的**會話目錄，不是前一個。
3. 模型要能直接讀取該檔（與 `UserPromptSubmit` 的存檔相同，不另外詢問）。
4. `docs/usage.md`：`systemMessage` 適用事件補上 `SessionStart`。

## 必過測試（`crates/oh-my-moda-cli/tests/it/d420_session_start_long.rs`，登記 main.rs）

| 情境 | 斷言 | 對照 |
|---|---|---|
| `-p`，純文字 10,001 字元 | 請求含檔案路徑與前 2,000 字元，檔案內容完整 | 10,000 字元：原樣送出，沒有檔案 |
| `-p`，`additionalContext` 10,001 字元 | 同上 | 同上 |
| 互動模式 10,001 字元 | 同上 | — |
| 互動 `/clear` 之後再觸發 | 檔案在新會話的目錄 | — |
| 模型以 Read 讀該檔 | 不詢問、讀得到 | 讀專案外其他檔案會被擋 |

先 commit 測試並取得修正前的失敗結果。

## 步驟與限制

與 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md` 相同；check 用 `-p oh-my-moda-agent -p oh-my-moda-cli --tests`。完成後寫 Reply 並通知 lead（`wD:pT`）。

## Reply

### Lead 審查 `9c5b61e0e`（測試，2027-01-01）：通過

有 10,000 與 10,001 字元的對照、`/clear` 換會話、模型可讀存檔與專案外檔案被擋的對照。直接做產品修正。**D-423 是 High，請先做它。**

### Lead 審查 `b6a827285`（2027-01-01）：通過

存檔位置取自該會話的 `ToolResults`，`/clear` 與恢復之後會換成新會話的目錄。請跑 agent `--lib`、cli `d420_` 並回報結果；放行腳本由 lead 產生。

### swe-20262796（2027-01-01）：放行測試 1 項失敗，測試問題

- `the_model_reads_the_saved_file_without_a_prompt`（run 53020336377，另 2 項與 agent `--lib` 1724 項通過）：第二輪以 `-c` 接續第一輪，兩次都用 id `r`，請求裡有兩個同 id 的結果。
- 改為兩輪各用 `r1`、`r2`，斷言不變，產品碼不動。check 與 module_lint 通過，已重跑 `restart.sh d420`，結果未出。

### Lead（2027-01-01）

重跑通過。**Done：** PR #1179 review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1179-review.md`），等合併。
