**Task ID:** BATCH-20261205-2156
**From:** 推進器（pump.sh 規則 10，自動產生）
**To:** platform（wD:pZ）
**Background:** 本輪收集到 3 張合併單，一次合併、一次測試（使用者 2026-12-05：「platform 收集一段時間的版本後做測試，有問題 feedback，沒問題就再接下一輪」）。流程見 AGENTS.md Git Worktree §4。

| Task ID | 合併單 | 分支 | worktree |
|---|---|---|---|
| SA-174 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-174-merge-platform.md | SA-174-fallback-model | /home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model |
| D-018 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-018-merge-platform.md | D-018-echo-fix | /home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix |
| BOOT-4 | /home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-4-merge-platform.md | BOOT-4-selfhost | /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-4-selfhost |

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b batch-20261205-2156 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156 develop`，貼輸出。
2. 依上表順序逐一 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156 merge --no-ff --no-edit <分支>`。衝突 → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156 merge --abort`，該任務記為 FAIL（衝突檔案），跳過，繼續下一個。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156/oh-my-moda && cargo build --workspace 2>&1 | tail -20 && cargo test --workspace 2>&1 | tail -40`，貼真實輸出；再依各合併單的驗收條件逐項實測。
4. 有失敗：判斷是哪個任務造成的（看失敗測試所在 crate／檔案與各分支的 git diff --stat），對該任務 Write /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-verify-fail.md（失敗項目、真實輸出、建議修正點）；推進器會退回原 dev-N 修（不用你 prompt）。接著刪掉批次 worktree 與分支（`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove --force /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156 && git -C /home/ubuntu/Workspace/oh-my-moda branch -D batch-20261205-2156`），回到步驟 1，排除 FAIL 的任務重建一次。重建後仍失敗、或無法判斷是哪個任務：整批 FAIL，每個任務都寫 verify-fail，跳到步驟 7。
5. PASS 的任務：在批次 worktree 為每個任務 Write docs/test-reports/<TaskID>.md 與 docs/qa/<TaskID>.md（對照交接單驗收條件逐項 ✅/❌＋真實輸出），commit 到 batch-20261205-2156；`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only batch-20261205-2156`；對每個 PASS 任務 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <worktree> && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d <分支>`；`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2156`（batch-20261205-2156 分支先留著，步驟 6 要比對）。
6. 部署：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh 20261205-2156 2>&1 | tail -15`，貼真實輸出（最後一行 INTEGRATE PASS／FAIL／WAIT）。批次已完整測過，腳本不重測，直接合回 main 並部署。之後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d batch-20261205-2156`。
7. Write 批次報告 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261205-2156.md：每個任務一列 PASS／FAIL＋原因、cargo build/test 摘要、develop hash、步驟 6 的結果。
8. 有 PASS 任務時（全批 FAIL 略過）：
   a. Changelog：單純寫檔。在 /home/ubuntu/Workspace/oh-my-moda/docs/changelog.md 最上方插入 `## <YYYY-MM-DD> BATCH-20261205-2156（部署 <main hash>）`，每個 PASS 任務一行 `- <TaskID>: <使用者看得到的變化，一句話>`。不實測、不附操作步驟。
   b. 使用方式教學：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 為本版有使用者入口的功能寫教學（步驟 1、2、3…：要輸入什麼、會看到什麼），依功能主題放在對應段落；範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）跑過。純內部修正不寫。
9. commit 並通知：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/batches/20261205-2156.md docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BATCH-20261205-2156: <PASS 數>/<總數> PASS" -- docs/batches/20261205-2156.md docs/changelog.md docs/usage.md`（只提交這三個檔）。一行通知 lead（wD:pT）：`請看 /home/ubuntu/Workspace/oh-my-moda/docs/batches/20261205-2156.md`。步驟 6 部署 PASS 時，另送 coordinator（wD:p12）版本更新、**changelog 本節全文**與下載方式（tag 用 `git -C /home/ubuntu/Workspace/oh-my-moda tag --points-at <main hash> | grep ^deploy-` 查到的實際名稱）：`herdr agent prompt wD:p12 "【版本更新】ommd 部署 <main hash>（tag <deploy-tag>），BATCH-20261205-2156，任務 <PASS 的 TaskID…>。changelog：<貼上步驟 8a 寫入的本節全文>。使用方式教學：/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 的 <段落標題…>。下載／安裝：本機已更新 ~/.cargo/bin/ommd（ommd --version 確認）；其他目錄安裝此版：git -C /home/ubuntu/Workspace/oh-my-moda worktree add /tmp/ommd-<tag> <tag> && cargo install --locked --path /tmp/ommd-<tag>/oh-my-moda/crates/oh-my-moda-cli --root <安裝目錄> && git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /tmp/ommd-<tag>；退回上一版：bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback"`。兩則都貼回傳 JSON。

**Notes:** platform 不修改程式碼（測試報告、QA、批次報告除外）；develop worktree 只做 ff 合入；不要載入任何 skill；除步驟 9 的【版本更新】外不通知 coordinator。報告 commit 後本輪結束，推進器之後會開下一輪。部署由步驟 6 的 batch-done.sh 執行。
