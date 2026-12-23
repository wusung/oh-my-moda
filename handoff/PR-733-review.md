**Task ID:** PR-733-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-215 的 PR #733（swe 分支 `D-215-swe-20262339`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0e9ce95d618eaf024f5a497b46a53844275d0961
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-733/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-215 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-215-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-733/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-733/PR.part-01.diff | 1285／444 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-733/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-733/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0e9ce95d618eaf024f5a497b46a53844275d0961`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-733-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0e9ce95d618eaf024f5a497b46a53844275d0961
**Review：** PASS

審查方式：讀完兩份 diff，對照 REQ-315（FR-315-01、08、09，AC-315-13）、REQ-200 FR-200-01／02 與 worktree 原始碼。只做靜態審查，沒有執行測試；PR 說明中的測試數字未重驗。

符合需求：標頭粗體、`Update`、相對／絕對路徑（含符號連結）、`  ⎿  ` 與五格縮排、Write 新檔行數與前 3 行、Edit／覆寫的增刪行數與差異、單複數、無內部 JSON、`NO_COLOR` 與 16 色降級都有實作與測試。送給模型的 `result_string` 產生方式未改，並有測試比對。

正確性：差異使用生效參數，在執行前讀取原內容，讀檔失敗不影響工具。檔案內容與工具輸出先移除控制字元再折行，續列的行號欄留白。標記重畫前檢查輸出次數、提示、縮放與 Ctrl+Z；PreToolUse hook 的 stderr 警告在標頭之前印出，不會使重畫位置錯誤。未發現使用者輸入可觸發的 panic。

範圍：`crates/` 外的 `docs/usage.md` 與 `tests/acceptance/tool_render_lib.py` 都與本任務相關；`tool_render.rs` 的大量刪除是搬到 `tool_render/` 各檔。

不阻擋的觀察：`marker.rs` 的 `after_tool` 只由 `render_assistant_text` 清除，最終回覆由 CLI 的 `render.rs` 印出，不會清除。因此前一回合用過工具時，下一回合若直接以工具開始，第一個標頭前會多一列空白。只影響外觀，可在後續修改時一併處理。

合併提醒：合併單註明暫緩合併（與 #661、#715 衝突，等兩張合入後併入 main 重推）。本判定只對上列 Head 有效，重推後需重新審查。
