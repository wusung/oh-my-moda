**Task ID:** SA-070-backport-v0.7.0-swe-20261605
**From:** triage（wD:pF8）
**To:** swe-20261605
**Background:** 出版 v0.7.0-rc.1 失敗，卡出版（唯一擋 v0.7.0 這條版號線）。release.sh 在 release/v0.7.0 上執行 `git revert 4f380dbf`（SA-070-backlog-exclude 合併，計畫排除）失敗：4f380dbf 是 merge commit，revert 需要 `-m` 選項；改用 `git revert -m 1 4f380dbf` 會產生 9 個檔案衝突（8 個 handoff/ + docs/requirements/backlog.md），需手動解決後 commit。SA-070 已在 docs/releases/next.md「排除」欄位，屬計畫排除，不涉及程式碼邏輯，只需讓 release/v0.7.0 出版線能順利 revert 掉 SA-070。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0（基底切點 main 7605b1f，已由 backport-register.sh 建立，branch 為 SA-070-backport-v0.7.0）
**Steps:**
1. Read 交接單本檔（本檔）與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0 status --short`
2. 在 worktree 內執行：`git revert -m 1 4f380dbf`（預期會產生衝突，見下文）
3. 解決以下 9 個衝突檔案（以 Edit 工具逐一處理，old_string 從 Read 取得）：
   - handoff/MAIN-SYNC-FAIL-coordinator.md（內容衝突）
   - handoff/PR-160-review.md（modify/delete：parent 刪除，HEAD 修改；保留 HEAD 版本或按上下文判斷）
   - handoff/REBRAND-oh-my-jet-1-merge-platform.md（內容衝突）
   - handoff/REBRAND-oh-my-jet-1-verify-fail.md（內容衝突）
   - handoff/SA-070-exclude-pm.md（modify/delete）
   - handoff/SA-175-merge-platform.md（modify/delete）
   - handoff/SA-213-merge-platform.md（內容衝突）
   - handoff/SA-213-verify-fail.md（內容衝突）
   - oh-my-moda/docs/requirements/backlog.md（內容衝突：確保 SA-070 保留在排除狀態）
4. 衝突解決後：`git add` 所有解決的檔案，`git revert --continue` 完成 revert
5. commit（訊息必含 Task ID，例如 `revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport`）
6. 不寫合併單、不合併 main；commit 完成後回覆本單 Reply，附 `git log --oneline -3` 證據；triage 會執行 `backport-register.sh --seal SA-070-backport-v0.7.0`
**Notes:** 出版阻斷優先（TRIAGE-procedure.md §12 步驟 0）；只做讓本線恢復的最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己。
## Reply
**結果：** SA-070-backport-v0.7.0（swe-20261605）已完成。
- worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0，分支 SA-070-backport-v0.7.0，基底 main 7605b1f
- 已執行 `git revert -m 1 4f380dbf` 並手動解決 9 個衝突檔案（8 個 handoff/ + docs/requirements/backlog.md），SA-070 保留在排除狀態
- commit：cc9ec744 `revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport`，工作目錄乾淨
- 證據（`git log --oneline -3`）：
  cc9ec744 revert SA-070 (merge 4f380dbf) on release/v0.7.0 backport
  7605b1f5 handoff: 自動提交 2 張交接單（pump 規則 11）
  4dbd22b3 OMMD-WATCH: SA-123 運行中，pane 卡 SA-118 提示未執行 SA-123，零 commit 超過 5 小時

請 triage 執行 `backport-register.sh --seal SA-070-backport-v0.7.0` 完成封存。（已完成：BACKPORT OK SA-070-backport-v0.7.0 cc9ec7443097，triage 已執行 seal。）

**後續清理（2026-12-17）：**
- `herdr tab close wD:t1JQ` → `{"id":"cli:tab:close","result":{"type":"ok"}}`，swe-20261605 tab 已關閉，釋放 swe 名額
- `git worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0` → worktree 已移除
- `git branch -D SA-070-backport-v0.7.0` → Deleted branch SA-070-backport-v0.7.0 (was cc9ec7443)，branch 已刪除

**Done：** backport 已封存 SA-070-backport-v0.7.0 @ c3e7d33（2026-12-18 00:34）；PR #290 合入後 release.sh --plan-picks 0.7.0 顯示 backport 取代 4f380db revert（reverts=0）。本單結案。
