**Task ID:** BATCH-20261207-0033
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 5 張合併單：在批次 worktree 合併＋build＋test＋逐項驗收，**只有通過的任務才合入 develop**；沒過的在合入前擋下、退回 dev-N，其餘照常部署（使用者 2026-12-06：「把成功的部份 deploy。失敗的退回。沒有一定要全部成功才布署」「應該是合併前就擋下來。而不是合完後才去拆」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| SA-011 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-merge-platform.md | SA-011-swe-1090 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-1090 |
| SA-062-swe-1131 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-062-swe-1131-merge-platform.md | SA-062-swe-1131 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-swe-1131 |
| SA-204 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md | SA-204-swe-1098 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1098 |
| SA-203 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-merge-platform.md | SA-203-swe-1082 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082 |
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1121 |

**Steps:**（develop 只收通過的任務；測試在合入 develop 之前做）
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261207-0033 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033 develop`，貼輸出。**基準**：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033/oh-my-moda && cargo test --workspace 2>&1 | grep -E '^test .* FAILED$|^test result:'`，記下合併前就失敗的測試（基準失敗，不算本批任務的錯，交 triage 的單另列）。
2. 合併：依上表順序逐一處理。**先** Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh <分支>`：最後一行 GUARD FAIL → 該任務不合併，記為 FAIL（原因照抄 GUARD 輸出：未編譯的檔案、沒有程式碼改動、大量刪除既有程式碼），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（**分類：** 實作缺陷），跳過。GUARD PASS 才 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033 merge --abort`，該任務記為 FAIL（衝突檔案）並 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md，跳過，繼續下一個。
3. build：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033/oh-my-moda && cargo build --workspace 2>&1 | tail -20`，貼真實輸出。
4. test＋逐項驗收（仍在批次 worktree，**尚未合入 develop**）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033/oh-my-moda && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
5. 有沒過的（build 失敗、基準以外的新失敗測試、驗收不符）→ 判斷是哪個任務造成的（失敗測試所在檔案、各分支 `git -C /home/ubuntu/Workspace/oh-my-moda diff --stat develop...<分支>`），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）並寫一行分類：`**分類：** 實作缺陷`（build／test 失敗、程式不符明確的驗收條件 → 推進器直接開 dev-N 在同一分支修）或 `**分類：** 需求待釐清`（驗收條件與 REQ 矛盾、依賴其他任務 → 推進器先推 PM 釐清）。不用你 prompt。然後**重建批次、排除這些任務**：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261207-0033`，回到步驟 1 只合併其餘任務，重跑步驟 3～4。無法歸因到單一任務的新失敗：逐一排除嫌疑任務重建找出來；仍找不到 → Write /home/ubuntu/Workspace/oh-my-moda/handoff/BATCH-20261207-0033-test-fail-triage.md 交 triage，本批全部不合入 develop，跳到步驟 8。
6. 全部（剩下的任務）通過 → 在批次 worktree 為每個通過的任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（逐項 ✅/❌＋真實輸出），commit 到 batch-20261207-0033，**這時才合入 develop**：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261207-0033`，貼輸出；再 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>` 移除通過任務的 worktree／分支，最後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0033`。沒過的任務 worktree／分支保留（dev-N 要在原分支修）。
7. 部署（有任何任務合入 develop 就做，不必全部任務都通過）：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261207-0033 2>&1 | tail -15`（integrate.sh 部署前重跑 build＋test；最後一行 INTEGRATE PASS／FAIL／WAIT）。貼真實輸出；之後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261207-0033`。沒有任務通過 → 略過本步。
8. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261207-0033.md：每個任務一列（合併／build／test／驗收各自 PASS／FAIL＋原因；被排除、退回的任務註明 verify-fail 路徑）、基準失敗測試、cargo build/test 摘要、develop hash、步驟 7 的結果。
9. 有通過的任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（步驟 1、2、3…：要輸入什麼、會看到什麼），範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**（只由 PM 寫）；批次報告每個通過的任務附一句「使用者看得到的變化」。
10. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261207-0033.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261207-0033: <通過數>/<總數> PASS" -- docs/batches/20261207-0033.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261207-0033.md`。platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 7 的 batch-done.sh 執行。


## 作廢（coordinator 2026-12-07 01:05）
使用者：「為了出 0.1.3，全都你做到好…不要交給其他 agent 做」。本輪 5 個任務都不能合入：SA-011／SA-062／SA-204 實作寫在未編譯的 oh-my-moda/main.rs（merge-guard FAIL）；SA-203、SA-200 與新 develop 61c9340 在 loop_.rs 衝突。各任務已寫 verify-fail（暫停），v0.1.3 之後再處理。
