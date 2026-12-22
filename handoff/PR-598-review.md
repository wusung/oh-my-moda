**Task ID:** PR-598-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-210 的 PR #598（swe 分支 `SA-210-swe-20262200`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bccba4db5bf8a990db1e56db7379006daa7328ec
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/PR.part-02.diff | 2403／113 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-598/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bccba4db5bf8a990db1e56db7379006daa7328ec`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-598-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bccba4db5bf8a990db1e56db7379006daa7328ec
**Review：** PASS

摘要：讀完三份 diff，並對照 worktree 原始碼與 REQ-207（FR-207-05／11／14、AC-207-11／14）。這是靜態審查，沒有執行測試；測試結果取自 PR 說明，build／test／clippy／Windows 編譯以 CI 為準。

前次退回的三項已修正。預打與工作中的多行先存入 pending，再逐行、同序提交；閒置時一次到達的多行與 bracketed paste 維持一次提交。中斷時會持續通知提示放棄讀取，直到監看執行緒結束，不必按 Enter；y/n 提示的呼叫端把取消視為拒絕，不會重問，也不會執行工具。main 已併入。另查過 stdin、底部區、statusline 與 stdout 的取鎖順序，沒有發現互鎖。`scripts/module-baseline.json` 只下修一個數值（230→225）；`sa210_pty.py` 與 `d018_input_echo.rs` 的修正與本任務驗收有關。

不擋合併，請 PM／lead 後續處理：輸出 token 未滿 1000 時，進度列顯示 `0.0k tokens`、`0.6k tokens`（`bottom_bar/progress.rs` 的 `format_line`，單元測試也固定此寫法）。REQ-207 於 2026-12-22 修訂後要求未滿 1000 顯示整數，AC-207-05 的過渡條款又把「token 數寫法」列為 PR #598 所在版本的驗項；但 FR-207-05 的過渡條款視現行格式為符合，main 的 `tests/acceptance/SA-210.sh` 第 5 項只接受帶 `k` 的寫法，派工單 swe-20262220 也限定只修三項、新格式留待下一輪。因此不列為本 PR 缺陷。下一輪改格式時，程式、單元測試與驗收腳本要一起改；部署後若照 AC-207-05 逐字驗收，這一點會不符。
