**Task ID:** BATCH-20261208-0835
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 26 張合併單：從 main 切批次 worktree，合併＋build＋test＋逐項驗收，**只有通過的任務才合入 main（主幹）**；沒過的在合入前擋下、退回 dev-N。合入 main 後 batch-done.sh 觸發 release.sh 出版（2026-12-07 起 develop 退役：main 主幹＋release 分支＋rc／正式版 tag）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| DEVELOP-REGRESS-37237a7 | /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-merge-platform.md | DEVELOP-REGRESS-37237a7-mainfix | /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-mainfix |
| SA-018 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-018-merge-platform.md | SA-018-swe-1204 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-018-swe-1204 |
| SA-212-swe-1168 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-swe-1168-merge-platform.md | SA-212-swe-1168 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-1168 |
| SA-053 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-053-merge-platform.md | SA-053-swe-1156 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-1156 |
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | SA-210-swe-1198 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1198 |
| SA-207-swe-1199 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-207-swe-1199-merge-platform.md | SA-207-swe-1199 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-207-swe-1199 |
| SA-207 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-207-merge-platform.md | SA-207-swe-1199 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-207-swe-1199 |
| SA-001 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-001-merge-platform.md | SA-001-swe-1087 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-001-swe-1087 |
| SA-011 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-merge-platform.md | SA-011-fix-permission-prompt | /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-fix-permission-prompt |
| SA-212 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-merge-platform.md | SA-212-swe-1168 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-1168 |
| INTEGRATE-a41b55d | /home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-a41b55d-merge-platform.md | INTEGRATE-a41b55d-swe-1081 | /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081 |
| SEMVER | /home/ubuntu/Workspace/oh-my-moda/handoff/SEMVER-merge-platform.md | SEMVER-coordinator | /home/ubuntu/Workspace/oh-my-moda-wt/SEMVER-coordinator |
| SA-212-swe-1230 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-swe-1230-merge-platform.md | SA-212-swe-1230 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-1230 |
| SA-202 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-merge-platform.md | SA-202-swe-1159 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1159 |
| SA-203 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-merge-platform.md | SA-203-swe-1171 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171 |
| DEVELOP-REGRESS-37237a7-mainfix | /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-mainfix-merge-platform.md | DEVELOP-REGRESS-37237a7-mainfix | /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-mainfix |
| SA-204 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md | SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 |
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | SA-200-swe-1086 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1086 |
| SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1121-merge-platform.md | SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1121 |
| SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-swe-1150-merge-platform.md | SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 |
| SA-062 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-062-merge-platform.md | SA-062-swe-1229 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-swe-1229 |
| SA-016 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-016-merge-platform.md | SA-016-swe-1092 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092 |
| SA-206-swe-1197 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-1197-merge-platform.md | SA-206-swe-1197 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 |
| SA-206 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-merge-platform.md | SA-206-swe-1197 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 |
| SA-010 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-merge-platform.md | SA-010-swe-1081 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081 |
| SA-061 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-061-merge-platform.md | SA-061-swe-1129 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-1129 |

**Steps:**（main 只收通過的任務；測試在合入 main 之前做）
1. 基準：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-merge.sh 20261208-0835 --empty`（把批次 worktree 設為 main，最後一行 BATCH-MERGE OK），再 `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED$|^test result:'`，記下合併前就失敗的測試（基準失敗，不算本批任務的錯，交 triage 的單另列）。
2. 合併（**只用腳本，不要自己 git merge／解衝突／改合併訊息**）：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-merge.sh 20261208-0835 2>&1 | tail -30`，貼真實輸出。腳本依上表順序（修正分支先）逐一跑 merge-guard 並以標準訊息 `git merge --no-ff --no-edit` 合併；merge-guard FAIL 或衝突的任務自動 merge --abort、寫／追加 /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md、跳過。每行 MERGED／FAIL／SKIP，最後一行 `BATCH-MERGE OK 20261208-0835 merged=… failed=…`；有 WARN（基準後 main 變動）就重跑步驟 1；最後一行不是 OK 就停下交 triage（Write /home/ubuntu/Workspace/oh-my-moda/handoff/BATCH-20261208-0835-merge-fail-triage.md 附輸出）。批次分支的 git hook 會擋：非腳本的合併、改程式碼的 commit。
3. build：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835/oh-my-moda && cargo build --workspace 2>&1 | tail -20`，貼真實輸出。
4. test＋逐項驗收（仍在批次 worktree，**尚未合入 main**）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
5. 有沒過的（build 失敗、基準以外的新失敗測試、驗收不符）→ 判斷是哪個任務造成的（失敗測試所在檔案、各分支 `git -C /home/ubuntu/Workspace/oh-my-moda diff --stat main...<分支>`），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）並寫一行分類：`**分類：** 實作缺陷`（build／test 失敗、程式不符明確的驗收條件 → 推進器直接開 dev-N 在同一分支修）或 `**分類：** 需求待釐清`（驗收條件與 REQ 矛盾、依賴其他任務 → 推進器先推 PM 釐清）。不用你 prompt。然後**重建批次、排除這些任務**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-merge.sh 20261208-0835 --exclude <TaskID…> 2>&1 | tail -30`（重設回 main、保留編譯快取，只合併其餘任務），重跑步驟 3～4。無法歸因到單一任務的新失敗：逐一排除嫌疑任務重建找出來；仍找不到 → Write /home/ubuntu/Workspace/oh-my-moda/handoff/BATCH-20261208-0835-test-fail-triage.md 交 triage，本批全部不合入 main，跳到步驟 8。
6. 全部（剩下的任務）通過 → 在批次 worktree 為每個通過的任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（逐項 ✅/❌＋真實輸出），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835 add <這些報告> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835 commit -m "BATCH-20261208-0835: 測試報告與 QA" -- <這些報告>`。**不要**自己合入 main（主 tree 禁止 git merge）。
7. 合入 main 並出版（有任何任務通過就做）：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261208-0835 2>&1 | tail -15`——腳本把 main 的新文件同步進 batch-20261208-0835、開 GitHub PR **等 review**；通過後合併、本機 main fast-forward，再執行 release.sh。最後一行 BATCH-DONE PASS／FAIL／WAIT，貼真實輸出。**WAIT（等 review）或 review 不通過：本輪停在這裡，不做 8～10**；review 由推進器開的 review tab 審查，通過後推進器會請你重跑本步驟，不通過時退回的任務由推進器交 swe-N／PM 處理並自動撤下批次。PASS 後：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <通過任務的 worktree> && git -C /home/ubuntu/Workspace/oh-my-moda branch -d <分支>`、`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d batch-20261208-0835`。沒過的任務 worktree／分支保留。沒有任務通過 → 略過本步（不開 PR、不要自己刪分支）；步驟 8 照寫報告，報告 commit 後巡邏會清掉批次分支與 worktree。
8. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261208-0835.md：每個任務一列（合併／build／test／驗收各自 PASS／FAIL＋原因；被排除、退回的任務註明 verify-fail 路徑）、基準失敗測試、cargo build/test 摘要、main hash、步驟 7 的結果（含 release 版號）。
9. 有通過的任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（步驟 1、2、3…：要輸入什麼、會看到什麼），範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**（只由 PM 寫）；批次報告每個通過的任務附一句「使用者看得到的變化」。
10. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261208-0835.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261208-0835: <通過數>/<總數> PASS" -- docs/batches/20261208-0835.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261208-0835.md`。platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外），不自己 git merge、不解衝突（一律 batch-merge.sh）；批次自開始超過 3 小時仍未開 PR，推進器會中斷並交 triage；main 只由 batch-done.sh 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 7 的 batch-done.sh 執行。
