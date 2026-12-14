**Task ID:** BATCH-20261206-1849
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 10 張合併單：批次合併＋build → 合入 develop → 在 develop 上 test＋逐項驗收（使用者 2026-12-05：「platform 收集一段時間的版本後做測試，有問題 feedback，沒問題就再接下一輪」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| SA-011 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-merge-platform.md | SA-011-swe-1090 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-1090 |
| SA-013 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-013-merge-platform.md | SA-013-swe-1091 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-013-swe-1091 |
| SA-016 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-016-merge-platform.md | SA-016-swe-1092 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092 |
| SA-018 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-018-merge-platform.md | SA-018-swe-1093 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-018-swe-1093 |
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | SA-200-swe-1086 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1086 |
| SA-203 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-merge-platform.md | SA-203-swe-1082 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082 |
| SA-039 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-merge-platform.md | SA-039-swe-1094 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1094 |
| SA-049 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-049-merge-platform.md | SA-049-swe-1095 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1095 |
| SA-053 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-053-merge-platform.md | SA-053-swe-1096 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-1096 |
| SA-200-swe-1088 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1088-merge-platform.md | SA-200-swe-1088 | /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1088 |

**Steps:**（使用者 2026-12-06：「platform 批次 合併→build；改為在 develop 合併後，做 test→逐項驗收。沒過才發問題給 swe-N 再改」）
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261206-1849 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849 develop`，貼輸出。
2. 合併：依上表順序逐一 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849 merge --abort`，該任務記為 FAIL（衝突檔案）並 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md，跳過，繼續下一個。
3. build（批次只 build，不跑 test）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849/oh-my-moda && cargo build --workspace 2>&1 | tail -20`，貼真實輸出。失敗 → 判斷是哪個任務造成的，Write 該任務的 verify-fail，`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261206-1849`，回到步驟 1 排除它重建；無法歸因 → 整批 FAIL（每個任務寫 verify-fail），跳到步驟 8。
4. 合入 develop：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261206-1849`，貼輸出。**此時不要移除任務 worktree／分支**（test 沒過要退回原 swe 在同一分支修）。
5. 在 develop 上 test→逐項驗收（批次 worktree 此時與 develop 同一個 commit）：Bash `cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849/oh-my-moda && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
6. 結果：
   - 沒過的任務：判斷原因（失敗測試所在 crate／檔案、各分支 git diff --stat），Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點），並寫一行分類：`**分類：** 實作缺陷`（build／test 失敗、程式不符明確的驗收條件 → 推進器直接開 dev-N 在同一分支修）或 `**分類：** 需求待釐清`（驗收條件與 REQ 矛盾、依賴其他任務、不確定該怎麼做 → 推進器先推 PM 釐清再派 dev-N）。不用你 prompt。無法歸因的失敗：Write /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-TEST-fail-<develop hash>-lead.md 交 lead。
   - 通過的任務：在批次 worktree 為每個任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（逐項 ✅/❌＋真實輸出），commit 到 batch-20261206-1849，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261206-1849`；然後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>`。
   - 沒過的任務的 worktree／分支保留。最後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1849`（batch-20261206-1849 分支先留著）。
7. 部署：全部通過 → Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261206-1849 2>&1 | tail -15`（develop 已測過，直接合回 main 並部署；最後一行 INTEGRATE PASS／FAIL／WAIT）。有任何 test／驗收沒過 → Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261206-1849 --test-fail`（記錄 develop 這版沒過，不整合、不部署，等修正的批次）。貼真實輸出；之後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261206-1849`。
8. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-1849.md：每個任務一列（合併／build／test／驗收各自 PASS／FAIL＋原因）、cargo build/test 摘要、develop hash、步驟 7 的結果。
9. 有通過的任務且有使用者入口的功能時（全批 FAIL 或純內部修正略過）：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（步驟 1、2、3…：要輸入什麼、會看到什麼），範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。**不要改 changelog**（只由 PM 寫）；批次報告每個通過的任務附一句「使用者看得到的變化」。
10. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261206-1849.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261206-1849: <通過數>/<總數> PASS" -- docs/batches/20261206-1849.md docs/usage.md`（只提交這兩個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261206-1849.md`。platform 不送 coordinator。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 7 的 batch-done.sh 執行。
