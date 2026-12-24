**Task ID:** PR-709-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-184 的 PR #709（swe 分支 `D-184-swe-20262316`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ed1cbd04e91493921771a59d85e1eaf0a752abec
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-709/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-184 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-184-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-709/PR.diff | 1121／92 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-709/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-709/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ed1cbd04e91493921771a59d85e1eaf0a752abec`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-709-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ed1cbd04e91493921771a59d85e1eaf0a752abec
**Review：** PASS

摘要：已讀完整份 diff，並對照 REQ-307 與分支上的相關原始碼。只讀審查，未執行測試；測試結果以 CI 為準。

符合需求：`write` 新檔顯示全文、既有檔顯示差異；`edit` 顯示前後各 3 行的差異；算不出差異時依 FR-307-04 顯示全文。空內容、內容相同、只差結尾換行或 CR 都有明確顯示。過長時沿用既有的省略與警告。拒絕訊息、stderr 仍用 `tool_description`，不含檔案內容（FR-307-12）。

正確性：`edit` 的執行與提示共用 `plan()`，BOM、CRLF 與錯誤訊息的行為和修改前相同。Myers 差異的對角線索引、回溯與步數上限正確。`fold_rows()` 的 ASCII 快速路徑與原折行條件等價。提示與執行使用同一套路徑解析。讀檔先檢查類型並加 `O_NONBLOCK`，不會卡在 FIFO。

範圍：`crates/` 外只改 `docs/usage.md` 與 `docs/notes/swe/D-184.md`，都與任務相關；未改 scripts、hooks，無憑證或暫存檔。

已知限制（不影響判定）：提示顯示後檔案若被其他程式修改，`edit` 會套用在修改後的內容上，已寫入 `docs/usage.md`。
