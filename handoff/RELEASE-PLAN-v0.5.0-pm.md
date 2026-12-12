**Task ID:** RELEASE-PLAN-v0.5.0
**From:** 推進器（規則 1e，2026-12-09 22:18:49）
**To:** pm（wD:pW）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：v0.4.0-rc.1），功能凍結；之後合入 main 的新任務歸開放線 **v0.5.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.5.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.5.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.5.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.5.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.5.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.5.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.5.0（自動 MINOR，由 release-plan.sh 依最大既有版號決定）
**排除（保留／移除與理由）：** SA-200（移除，已 Done，不再列於 v0.5.0 排除）；SA-205（保留，Redo，不納入 v0.5.0）
**略過（保留／移除與理由）：** 3dfe7c3b3350（保留，為先前批次合併，無需變更）
**本版目標任務（Pending／Redo，依 backlog 優先順序）：** SA-210（Redo）、SA-202（Redo）、SA-203（Redo）、SA-206-swe-ommd-task-mismatch-defect（Pending）；SA-204 已作廢（使用者 2026-12-10 改採 Claude Code 預設），不納入 v0.5.0。
**PLAN OK 輸出（有改計畫時）：** PLAN OK 自動版號 排除 SA-205 f10d64dc
**規劃完成：** 2026-12-12
