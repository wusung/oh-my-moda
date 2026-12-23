**Task ID:** PR-642-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-252 的 PR #642（swe 分支 `SA-252-swe-20262252`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 355146bb88825c9fad67de122aeee3711c2a085e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-642/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-252 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-642/PR.diff | 321／154 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-642/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-642/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `355146bb88825c9fad67de122aeee3711c2a085e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-642-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 355146bb88825c9fad67de122aeee3711c2a085e
**Review：** PASS

摘要（靜態審查，未執行測試）：已讀完整份 diff、REQ-242、驗收腳本與既有測試。命名偵測涵蓋 JS／TS `function` 與類別方法、Python `def`；以驗收腳本的 P2（2 空格 snake_case）、P4（4 空格 camelCase）、PN（類別方法為主的 2 空格）夾具逐行推演，結果皆符合 AC-242-01／1n／02。AC-242-03 相關行為未被改動。分歧或無證據時回 `unclear`，符合 FR-242-03。既有測試的期望值與新邏輯相容；未見對使用者輸入的 panic、範圍外改動、憑證或暫存檔。

不阻擋合併的已知限制：箭頭函式與 Go、Java 等語言的函式沒有專用命名規則，這類專案可能顯示 `unclear`（PR 說明已列為未做）；只有單一小寫單字函式的專案由 snake_case 改為 `unclear`（PR 說明已揭露，屬合理的證據不足處理）。
