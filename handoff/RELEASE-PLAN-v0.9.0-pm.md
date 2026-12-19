**Task ID:** RELEASE-PLAN-v0.9.0
**From:** 推進器（規則 1e，2026-12-19 18:04:14）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.8.0（切點 710ece3，rc.1 尚未成功；最新 rc tag v0.7.0-rc.4）），功能凍結；之後合入 main 的新任務歸開放線 **v0.9.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.9.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.9.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.9.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.9.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.9.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.9.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** 0.9.0（預設 MINOR，已於 main docs/releases/next.md 設定，release.sh --plan-picks 0.9.0 基底 main@1c2b42233，切分支即凍結並寫切點紀錄）
**排除（保留／移除與理由）：** 無。計畫檔排除欄位為空；0.8.0 線的排除（SA-010 SA-205 SA-208 SA-209 SA-070）僅套用 0.8.0 待正式線，不自動延續到開放線 v0.9.0，v0.9.0 為新開放線，無需保留任何排除。
**略過（保留／移除與理由）：** 無。計畫檔略過欄位為空，release.sh --plan-picks 0.9.0 顯示 skipped=0（開放線 rc.1 從 main 切，計畫略過不適用）。
**本版目標任務：** BOOT-3、SA-122、SA-124（依 release.sh --plan-picks 0.9.0 輸出，基底 main@1c2b42233；本版 picks=0 reverts=0；交 lead 依優先順序派工）
**PLAN OK 輸出（有改計畫時）：** 無計畫變更（排除、略過皆為空），未執行 release-plan.sh 更新排除/略過，故無 PLAN OK 輸出。
**規劃完成：** 2026-12-19
