**Task ID:** D-447-handoff-gap
**From:** lead　**To:** swe-20263084
**優先度：** Highest（合併停住）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-447-handoff-gap-swe-20263084`（`<wt>`，分支 `D-447-handoff-gap-swe-20263084`，從 main 開）

## 任務

D-447 的後續修正：合併檢查通過的 PR 要真的合得進去，合不了的不得佔名額。事實與推論見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-merge-handoff-gap-coordinator.md`；D-447 原單見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-merge-stall-coordinator.md`。

1. **先驗證推論**：用 `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/patrol.log`（唯讀，很大，用 `rg`）列出 #1127 在 2027-01-02 13:07 之後的時間線，以及 `pump.sh`、`scripts/py/pr_pump.py` 從 `PR APPROVED` 到合併指令送出的路徑。推論不成立就停下，在 Reply 寫實際原因。
2. 檢查通過且仍可沿用的持有者，要在名額失效前合併：不依賴下一輪掃描，不被同一 pane 的其他訊息擠掉。合併仍只由 `pr-merge.sh` 執行，閘門一個都不放寬。
3. 持有者與 main 衝突、暫緩合併、review 或 CI FAIL、user-merge、已關閉時，立即不再持有名額。
4. 只改流程腳本與其測試，不改 `oh-my-moda/crates/`。PR 說明寫「**純設定：** 是」。

## 根因（lead，2027-01-02 唯讀診斷；第 1 步改為核對這一節）

`HOLD=1800` 從觸發時的 `at` 起算（`merge_check.py:190、246-249、118`），推進器 worker 一輪約 28 分鐘（`pr_pump.py:344-373`）。讀到通過時名額只剩幾十秒，推到 platform 已過期。#1127：13:07:42 觸發、13:09:32 CI 成功、13:36:34 判 APPROVED、14:04 才推到 platform。#1146 衝突仍持有名額（`_holder` 不看能否合併，`:124-136`）。

**修法（lead 定案；合併仍由 platform 執行，不改成 worker 直接合併）：**

1. worker 在逐支檢查之間回頭查目前持有者，一判 `APPROVED` 就立即送合併指令。驗收：檢查通過到 platform 收到指令 ≤5 分鐘。
2. 判 pass 時寫 `passed_at`，名額期限由它起算。
3. conflict、暫緩、user-merge、review 或 CI FAIL、PR 已關閉：呼叫釋放（`--status` 不寫檔）。
4. 合併指令排在同一 pane 推送清單最前面。

測試用可控時間模擬「通過後隔一整輪」與「衝突持有者」，修正前要失敗。

## Steps

1. Read `<wt>/docs/notes/swe/D-447-handoff-gap.md`（存在就讀）。
2. Read 上述兩張單與 `<wt>/scripts/py/merge_check.py`。
3. Edit／Write：在 `<wt>/scripts/py/tests/test_merge_check.py` 先寫會失敗的測試（衝突持有者讓出名額；通過的持有者在失效前送出合併），再實作。
4. Bash：在 `<wt>/scripts/py` 執行 `python3 -m unittest tests.test_merge_check tests.test_task_merge`（Python 測試可在本機跑；不得呼叫真實 `gh` 寫入），貼輸出。
5. Bash：`git commit`（訊息以 `D-447-handoff-gap:` 開頭，只加自己改的檔）。
6. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-447-handoff-gap --title "D-447-handoff-gap: 合併檢查名額與合併觸發" --body-file -`。
7. 結果寫在本單 `## Reply` 之後（`###` 標題）。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform 或 coordinator。不要載入 skill（例外：oh-my-moda-workflow）。

## Reply
