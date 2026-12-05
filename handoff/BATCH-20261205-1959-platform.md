**Task ID:** BATCH-20261205-1959
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 1 張合併單，一次合併、一次測試（使用者 2026-12-05：「platform 收集一段時間的版本後做測試，有問題 feedback，沒問題就再接下一輪」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| D-011 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-011-merge-platform.md | （找不到，FAIL：請 lead 查明） | — |

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261205-1959 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959 develop`，貼輸出。
2. 依上表順序逐一 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959 merge --abort`，該任務記為 FAIL（衝突檔案），跳過，繼續下一個。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959/oh-my-moda && cargo build --workspace 2>&1 | tail -20 && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
4. 有失敗：判斷是哪個任務造成的（看失敗測試所在 crate／檔案與各分支的 git diff --stat），對該任務 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）。接著刪掉批次 worktree 與分支（`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261205-1959`），回到步驟 1，排除 FAIL 的任務重建一次。重建後仍失敗、或無法判斷是哪個任務：整批 FAIL，每個任務都寫 verify-fail。
5. 全部 PASS（或排除 FAIL 後剩下的 PASS）：在批次 worktree 為每個 PASS 任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（對照交接單驗收條件逐項 ✅/❌＋真實輸出），commit 到 batch-20261205-1959；接著 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261205-1959`；再對每個 PASS 任務 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>`；最後 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-1959 && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261205-1959`。
6. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261205-1959.md：每個任務一列 PASS／FAIL＋原因，加上 cargo build/test 摘要、develop 合入後的 hash。接著 `git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261205-1959.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261205-1959: <PASS 數>/<總數> PASS" -- docs/batches/20261205-1959.md`。
7. 一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261205-1959.md（BATCH-20261205-1959：PASS <ID…>；FAIL <ID…>，verify-fail 已寫）`，貼回傳 JSON。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；不用通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。
