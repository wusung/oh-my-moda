**Task ID:** BATCH-20261207-0928
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 8 張合併單：從 main 切批次 worktree，合併＋build＋test＋逐項驗收，**只有通過的任務才合入 main（主幹）**；沒過的在合入前擋下、退回 dev-N。合入 main 後 batch-done.sh 觸發 release.sh 出版（2026-12-07 起 develop 退役：main 主幹＋release 分支＋rc／正式版 tag）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| SA-204 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md | SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 |
| SA-011 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-merge-platform.md | SA-011-fix-permission-prompt | /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-fix-permission-prompt |
| SA-202 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-merge-platform.md | SA-202-swe-1159 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1159 |
| SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-swe-1150-merge-platform.md | SA-204-swe-1150 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 |
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1121 |
| SA-212-swe-1168 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-swe-1168-merge-platform.md | SA-212-swe-1168 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-1168 |
| DEVELOP-REGRESS-37237a7 | /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-merge-platform.md | DEVELOP-REGRESS-37237a7-swe-1134 | /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134 |
| SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1121-merge-platform.md | SA-200-swe-1121 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1121 |

**Steps:**（main 只收通過的任務；測試在合入 main 之前做）
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261207-0928 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 main`，貼輸出。**基準**：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED$|^test result:'`，記下合併前就失敗的測試（基準失敗，不算本批任務的錯，交 triage 的單另列）。
2. 合併：依上表順序逐一處理。**先** Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh <分支>`：最後一行 GUARD FAIL → 該任務不合併，記為 FAIL（原因照抄 GUARD 輸出：未編譯的檔案、沒有程式碼改動、大量刪除既有程式碼），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（**分類：** 實作缺陷），跳過。GUARD PASS 才 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 merge --abort`，該任務記為 FAIL（衝突檔案）並 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md，跳過，繼續下一個。
3. build：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928/oh-my-moda && cargo build --workspace 2>&1 | tail -20`，貼真實輸出。
4. test＋逐項驗收（仍在批次 worktree，**尚未合入 main**）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
5. 有沒過的（build 失敗、基準以外的新失敗測試、驗收不符）→ 判斷是哪個任務造成的（失敗測試所在檔案、各分支 `git -C /home/ubuntu/Workspace/oh-my-moda diff --stat main...<分支>`），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）並寫一行分類：`**分類：** 實作缺陷`（build／test 失敗、程式不符明確的驗收條件 → 推進器直接開 dev-N 在同一分支修）或 `**分類：** 需求待釐清`（驗收條件與 REQ 矛盾、依賴其他任務 → 推進器先推 PM 釐清）。不用你 prompt。然後**重建批次、排除這些任務**：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261207-0928`，回到步驟 1 只合併其餘任務，重跑步驟 3～4。無法歸因到單一任務的新失敗：逐一排除嫌疑任務重建找出來；仍找不到 → Write /home/ubuntu/Workspace/oh-my-moda/handoff/BATCH-20261207-0928-test-fail-triage.md 交 triage，本批全部不合入 develop，跳到步驟 8。
6. 全部（剩下的任務）通過 → 在批次 worktree 為每個通過的任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（逐項 ✅/❌＋真實輸出），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 add <這些報告> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 commit -m "BATCH-20261207-0928: 測試報告與 QA" -- <這些報告>`。**不要**自己合入 main（主 tree 禁止 git merge）。
7. 合入 main 並出版（有任何任務通過就做）：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261207-0928 2>&1 | tail -15`——腳本把 main 的新文件同步進 batch-20261207-0928 後讓 main fast-forward，再執行 release.sh（定版號、切 release 分支、build＋test、部署候選版 vX.Y.Z）。最後一行 BATCH-DONE PASS／FAIL／WAIT，貼真實輸出。PASS 後：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <通過任務的 worktree> && git -C /home/ubuntu/Workspace/oh-my-moda branch -d <分支>`、`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0928 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d batch-20261207-0928`。沒過的任務 worktree／分支保留。沒有任務通過 → 略過本步，刪除批次分支。
8. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261207-0928.md：每個任務一列（合併／build／test／驗收各自 PASS／FAIL＋原因；被排除、退回的任務註明 verify-fail 路徑）、基準失敗測試、cargo build/test 摘要、main hash、步驟 7 的結果（含 release 版號）。
9. 有通過的任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（步驟 1、2、3…：要輸入什麼、會看到什麼），範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**（只由 PM 寫）；批次報告每個通過的任務附一句「使用者看得到的變化」。
10. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261207-0928.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261207-0928: <通過數>/<總數> PASS" -- docs/batches/20261207-0928.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261207-0928.md`。platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；main 只由 batch-done.sh 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 7 的 batch-done.sh 執行。
