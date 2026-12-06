**Task ID:** BATCH-20261206-0919
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 6 張合併單，一次合併、一次測試（使用者 2026-12-05：「platform 收集一段時間的版本後做測試，有問題 feedback，沒問題就再接下一輪」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| SA-204 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md | SA-204-swe-1082 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082 |
| SA-010 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-merge-platform.md | SA-010-swe-1081 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081 |
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | SA-200-swe-1083 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083 |
| INTEGRATE-a41b55d | /home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-a41b55d-merge-platform.md | INTEGRATE-a41b55d-swe-1081 | /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081 |
| D-023 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-023-merge-platform.md | D-023-swe-1079 | /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-1079 |
| SA-204b | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204b-merge-platform.md | SA-204-swe-1082 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082 |

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261206-0919 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919 develop`，貼輸出。
2. 依上表順序逐一 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919 merge --abort`，該任務記為 FAIL（衝突檔案），跳過，繼續下一個。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919/oh-my-moda && cargo build --workspace 2>&1 | tail -20 && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
4. 有失敗：判斷是哪個任務造成的（看失敗測試所在 crate／檔案與各分支的 git diff --stat），對該任務 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）；推進器會退回原 dev-N 修（不用你 prompt）。接著刪掉批次 worktree 與分支（`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261206-0919`），回到步驟 1，排除 FAIL 的任務重建一次。重建後仍失敗、或無法判斷是哪個任務：整批 FAIL，每個任務都寫 verify-fail，跳到步驟 7。
5. PASS 的任務：在批次 worktree 為每個任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（對照交接單驗收條件逐項 ✅/❌＋真實輸出），commit 到 batch-20261206-0919；`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261206-0919`；對每個 PASS 任務 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>`；`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-0919`（batch-20261206-0919 分支先留著，步驟 6 要比對）。
6. 部署：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261206-0919 2>&1 | tail -15`，貼真實輸出（最後一行 INTEGRATE PASS／FAIL／WAIT）。批次已完整測過，腳本不重測，直接合回 main 並部署。之後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261206-0919`。
7. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-0919.md：每個任務一列 PASS／FAIL＋原因、cargo build/test 摘要、develop hash、步驟 6 的結果。
8. 有 PASS 任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：使用方式教學，在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 為本版功能寫教學（步驟 1、2、3…：要輸入什麼、會看到什麼），依功能主題放在對應段落；範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**：changelog 只由 PM 在 main 寫（使用者 2026-12-06），批次報告的每個 PASS 任務請附一句「使用者看得到的變化」供 PM 採用。
9. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261206-0919.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261206-0919: <PASS 數>/<總數> PASS" -- docs/batches/20261206-0919.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-0919.md`。部署 PASS 後的 changelog 與【版本更新】由 PM 負責（推進器規則 14 會推 PM），platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 6 的 batch-done.sh 執行。
