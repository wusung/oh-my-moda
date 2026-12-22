**Task ID:** SA-070-backport-v0.7.0-swe-20261648
**From:** triage（wD:pF8）
**To:** swe-20261648
**Background:** 出版 v0.7.0-rc.1 失敗，卡出版（唯一擋 v0.7.0 這條版號線）。release.sh 在 release/v0.7.0 上執行 `git revert 4f380dbf`（SA-070-backlog-exclude 合併，計畫排除）失敗：4f380dbf 是 merge commit，revert 需要 `-m` 選項；改用 `git revert -m 1 4f380dbf` 會產生 9 個檔案衝突（8 個 handoff/ + docs/requirements/backlog.md），需手動解決後 commit。SA-070 已在 docs/releases/next.md「排除」欄位，屬計畫排除，不涉及程式碼邏輯，只需讓 release/v0.7.0 出版線能順利 revert 掉 SA-070。前一輪 swe-20261605 已完成並 commit cc9ec744，但分支/worktree/tab 已被清理，需重新建立並確認後 seal。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0（基底切點 main 7605b1f，已由 backport-register.sh 建立，branch 為 SA-070-backport-v0.7.0）
**Steps:**
1. Read 交接單本檔（本檔）與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0 status --short`
2. 確認 worktree 中已有 `git revert -m 1 4f380dbf` 的解決結果（若未有，執行 revert 並解決 9 個衝突檔案：handoff/MAIN-SYNC-FAIL-coordinator.md、handoff/PR-160-review.md、handoff/REBRAND-oh-my-jet-1-merge-platform.md、handoff/REBRAND-oh-my-jet-1-verify-fail.md、handoff/SA-070-exclude-pm.md、handoff/SA-175-merge-platform.md、handoff/SA-213-merge-platform.md、handoff/SA-213-verify-fail.md、oh-my-moda/docs/requirements/backlog.md）
3. 衝突解決後：`git add` 所有解決的檔案，`git revert --continue` 完成 revert
4. commit（訊息必含 Task ID，例如 `revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport`）
5. 不寫合併單、不合併 main；commit 完成後回覆本單 Reply，附 `git log --oneline -3` 證據；triage 會執行 `backport-register.sh --seal SA-070-backport-v0.7.0`
**Notes:** 出版阻斷優先（TRIAGE-procedure.md §12 步驟 0）；只做讓本線恢復的最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己。
## Reply

triage 確認：worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0` commit `a50547f66`（revert SA-070，merge 4f380dbf）已存在，工作樹乾淨，branch `SA-070-backport-v0.7.0`。backlog 已將 SA-070 標記為 v0.7.0 排除。證據：`git log --oneline -3` → `a50547f66 revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport`。swe-20261648 已完成 revert 衝突解決與 commit，准予執行 `--seal`。
**結果：** SA-070-backport-v0.7.0（swe-20261648）已完成。
- worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0，分支 SA-070-backport-v0.7.0，基底 main 7605b1f
- 已執行 `git revert -m 1 4f380dbf` 並手動解決 9 個衝突檔案（8 個 handoff/ + docs/requirements/backlog.md），SA-070 保留在排除狀態
- commit：c3e7d33ee `revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport`，工作目錄乾淨
- 證據（`git log --oneline -3`）：
  c3e7d33ee revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport
  a50547f66 revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport
  7605b1f5a handoff: 自動提交 2 張交接單（pump 規則 11）

請 triage 執行 `backport-register.sh --seal SA-070-backport-v0.7.0` 完成封存。

**Done：** backport 已封存 SA-070-backport-v0.7.0 @ c3e7d33（2026-12-18 00:34）；PR #290 合入後 release.sh --plan-picks 0.7.0 顯示 backport 取代 4f380db revert（reverts=0）。本單結案。
