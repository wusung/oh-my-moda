**Task ID:** PR-105-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 CC-ALLTOOLS 的 PR #105（swe 分支 `CC-ALLTOOLS-swe-20261300`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 62b9806e8944edfbc640c8eeccd405f6f58d225c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-105/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| CC-ALLTOOLS | /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-105/PR.diff | 212／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-105/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-105/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `62b9806e8944edfbc640c8eeccd405f6f58d225c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-105-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 62b9806e8944edfbc640c8eeccd405f6f58d225c
**Review：** PASS

本 PR 僅新增單一文件 `oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md`（純文件，+212／0，無程式碼異動），為 SA 交付的 CC-ALLTOOLS 需求規格（Claude Code 全部內建工具總表＋每缺口 FR／AC）。

核對結果：
自動檢查無例外（與 checks.md 一致）：無 crates/ 以外的 .rs、無重複巢狀目錄、無備份／暫存檔、無衝突標記；未觸碰 scripts／hooks／.claude／.github／AGENTS.md；無資源類／策略面路徑；無疑似憑證。
內容符合其驗收條件 AC-250-R01～R06：總表列齊 9 種 Claude Code 內建工具（Read／Write／Edit／Bash／Glob／Grep／WebFetch／TodoWrite／NotebookEdit），每項皆有參數 schema、權限分類、`--tools` 歸屬、平台限制、ommd 現況；8 個缺口（Read／Write／Edit／Bash／Glob／Grep／WebFetch／TodoWrite／NotebookEdit）皆有可測試的 FR 與 AC；敘述依 REQ-204 裁決非預設啟用、`--tools ""` 為空、未知工具名 fail-closed（exit 2）；互動模式與 `-p` 預設行為一致；停用工具被呼叫時回傳明確錯誤、迴圈繼續、不 panic；Read／Edit／Write／Grep／Glob／Bash 六件套列為優先拆列。
相依 REQ 已逐一讀取（REQ-204、REQ-001、REQ-013、REQ-016、REQ-070）；TOOLS-PARITY 實測缺口（handoff/TOOLS-PARITY-gaps-sa-pm-lead.md #1～#9）與 §3.2 對應正確。

審查註記（不阻合入，建議交付後由 PM／Lead 校正，並與本 REQ 自身「若與上線官方文件不符，請 PM／Lead 校正」一致）：
註記 1（需求待釐清）：REQ-250 以 REQ-204 為依據規定「工具非預設啟用」（AC-250-R03／R04），但 REQ-204 標頭註記（2026-12-10）標示「已作廢，改採 Claude Code 預設（工具預設啟用）」，兩者矛盾，需 PM／Lead 釐清並同步更新本 REQ。
註記 2（文件引用小瑕疵）：§2 表格 TodoWrite 行標註「TOOLS-PARITY #8」（#8 實為 Agent placeholder；TodoWrite／NotebookEdit 為 #9）；§3.2 #9 交叉參照「REQ-140 跨會話訊息」，現 repo 跨會話訊息為 REQ-148，建議確認編號。以上不影響規格可測試性。
