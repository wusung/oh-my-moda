**Task ID:** BATCH-20261206-1106
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 2 張合併單：批次合併＋build → 合入 develop → 在 develop 上 test＋逐項驗收（使用者 2026-12-05：「platform 收集一段時間的版本後做測試，有問題 feedback，沒問題就再接下一輪」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| INTEGRATE-a41b55d | handoff/INTEGRATE-a41b55d-merge-platform.md | INTEGRATE-a41b55d-swe-1081 | /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081 |
| D-023 | handoff/D-023-merge-platform.md | D-023-swe-1079 | /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-1079 |

**Steps:**（使用者 2026-12-06：「platform 批次 合併→build；改為在 develop 合併後，做 test→逐項驗收。沒過才發問題給 swe-N 再改」）
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261206-1106 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 develop`，貼輸出。
2. 合併：依上表順序逐一 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 merge --abort`，該任務記為 FAIL（衝突檔案）並 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md，跳過，繼續下一個。
3. build（批次只 build，不跑 test）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106/oh-my-moda && cargo build --workspace 2>&1 | tail -20`，貼真實輸出。失敗 → 判斷是哪個任務造成的，Write 該任務的 verify-fail，`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261206-1106`，回到步驟 1 排除它重建；無法歸因 → 整批 FAIL（每個任務寫 verify-fail），跳到步驟 8。
4. 合入 develop：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261206-1106`，貼輸出。**此時不要移除任務 worktree／分支**（test 沒過要退回原 swe 在同一分支修）。
5. 在 develop 上 test→逐項驗收（批次 worktree 此時與 develop 同一個 commit）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106/oh-my-moda && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
6. 結果：
   - 沒過的任務：判斷原因（失敗測試所在 crate／檔案、各分支 git diff --stat），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）。推進器會退回原 swe-N 在**同一分支**修，修完重交合併單、下一輪批次再驗（不用你 prompt）。無法歸因的失敗：Write /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-TEST-fail-<develop hash>-lead.md 交 lead。
   - 通過的任務：在批次 worktree 為每個任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（逐項 ✅/❌＋真實輸出），commit 到 batch-20261206-1106，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261206-1106`；然後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>`。
   - 沒過的任務的 worktree／分支保留。最後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106`（batch-20261206-1106 分支先留著）。
7. 部署：全部通過 → Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261206-1106 2>&1 | tail -15`（develop 已測過，直接合回 main 並部署；最後一行 INTEGRATE PASS／FAIL／WAIT）。有任何 test／驗收沒過 → Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261206-1106 --test-fail`（記錄 develop 這版沒過，不整合、不部署，等修正的批次）。貼真實輸出；之後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261206-1106`。
8. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-1106.md：每個任務一列（合併／build／test／驗收各自 PASS／FAIL＋原因）、cargo build/test 摘要、develop hash、步驟 7 的結果。
9. 有通過的任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（步驟 1、2、3…：要輸入什麼、會看到什麼），範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**（只由 PM 寫）；批次報告每個通過的任務附一句「使用者看得到的變化」。
10. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261206-1106.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261206-1106: <通過數>/<總數> PASS" -- docs/batches/20261206-1106.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-1106.md`。platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 7 的 batch-done.sh 執行。

**目前進度（coordinator 2026-12-06 依使用者「直接改好。新流程」改寫本單；舊版備份 handoff/backup/BATCH-20261206-1106-platform.old.md）：**
- 步驟 1、2 已完成：批次 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106` 在 519590c，已合入 INTEGRATE-a41b55d-swe-1081；D-023-swe-1079 未合入（已有 handoff/D-023-verify-fail.md，記 FAIL）。
- 先 Bash `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 status --short; git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1106 log --oneline -3`，確認乾淨後**從步驟 3（只 build）繼續**，不要重做步驟 1、2，也不要在主 tree 執行任何 merge。
