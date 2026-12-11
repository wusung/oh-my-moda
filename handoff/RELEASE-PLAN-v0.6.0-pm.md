**Task ID:** RELEASE-PLAN-v0.6.0
**From:** 推進器（規則 1e，2026-12-12 07:10:46）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.5.0（切點 7b8cfb4，rc.1 尚未成功；最新 rc tag v0.4.0-rc.1）），功能凍結；之後合入 main 的新任務歸開放線 **v0.6.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.6.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.6.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.6.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.6.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.6.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.6.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.6.0（自動 MINOR；最大既有版號 v0.5.0，不另以 release-plan.sh 指定 MAJOR；版號欄位空白即自動 MINOR）

**排除（保留／移除與理由）：** 保留 SA-205。理由：Device Code Flow（REQ-101）主 tree 內實作為模擬（device_code_flow.rs 寫死 URL／代碼、無 HTTP，見 handoff/SA-205-exclude-pm.md），backlog 已標 Redo；使用者 2026-12-08 指示登入需求改為 opencode 與 omp 交集，REQ-101 重寫已交 SA，待重寫後重派。排除非僅為上一版（自 v0.2.0 起持續，v0.5.0 計畫同樣保留）；移除會讓該模擬合併進 v0.6.0 開放線並可能出貨，目前不宜。

**略過（保留／移除與理由）：** 保留 3dfe7c3b3350（SA-011-fix-permission-prompt 合併，在 main 上）。理由：v0.3.0 起持續略過（合入後曾造成 ommd 崩潰，避免回歸）；v0.4.0 認定為已完成工作、無需重複納入；v0.5.0 亦保留。非僅為上一版。

**本版目標任務：** v0.6.0 開放線 Pending／Redo 任務，依 PM 2026-12-06 優先順序：SA-208（Pending）、CC-ALLTOOLS（Pending）、SA-201（Pending）、SA-209（Pending）、SA-211（Pending）。Done 不再列：SA-200、SA-206、SA-207、SA-212；SA-204 作廢；SA-202、SA-203、SA-210 為 v0.5.0 線 Redo 目標（已由 v0.5.0 計畫派工，不重複列入）；SA-205 Redo 但排除中（見上欄）。Pending 缺陷 D-024、D-027、D-028、D-029 歸 lead/triage 處理，不列入 v0.6.0 功能目標。

**PLAN OK 輸出（有改計畫時）：** 本輪未異動計畫（排除＝SA-205、略過＝3dfe7c3b3350、納入＝92f4befd883e@0.2.0 21bff9a30783@0.2.0 與 main 上 docs/releases/next.md 相同），故未執行 release-plan.sh。release.sh --plan-picks 輸出：PLAN-SOURCE main:docs/releases/next.md；v0.6.0 開放線目前 main 無未歸屬任務合併（無 picks）；版號自動為 v0.6.0。

**規劃完成：** 2026-12-12
