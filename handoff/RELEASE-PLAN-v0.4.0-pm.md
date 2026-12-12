**Task ID:** RELEASE-PLAN-v0.4.0
**From:** 推進器（規則 1e，2026-12-09 14:10:09）
**To:** pm（wD:pW）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：v0.3.0-rc.1），功能凍結；之後合入 main 的新任務歸開放線 **v0.4.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.4.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.4.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.4.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.4.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.4.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.4.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.4.0
**排除（保留／移除與理由）：** 移除 SA-200 - 此為互動模式工具呼叫結果呈現的關鍵實作缺陷（工具摘要渲染未正確截斷僅第一行），嚴重影響除錯和開發體驗，應納入 v0.4.0 修復
**略過（保留／移除與理由）：** 保留 3dfe7c3b3350 - 此為 SA-011 權限提示修復的合併，相關功能（--allowed-tools/--disallowed-tools）已驗證為預期行為（未實作但正確處理），屬於已完成工作，無需重複納入 v0.4.0 範疇
**本版目標任務：** SA-010, SA-200, SA-202, SA-203, SA-204, SA-206, SA-210, SA-212 (依優先順序：先處理 High 優先級 Redo 任務，確保核心功能穩定性和 Claude Code 對齊)
**PLAN OK 輸出（有改計畫時）：**
PLAN OK 自動版號 排除 無 a1f264ef
**規劃完成：** 2026-12-09 14:22:17
