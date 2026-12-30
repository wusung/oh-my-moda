**Task ID:** PR-1038-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-307 的 PR #1038（swe 分支 `D-307-swe-20262684`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a275a14c998d08109b75e3dc73c46316937f3536
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1038/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-307 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-307-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1038/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1038/PR.part-01.diff | 1939／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1038/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1038/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a275a14c998d08109b75e3dc73c46316937f3536`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1038-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a275a14c998d08109b75e3dc73c46316937f3536
**Review：** PASS

判定摘要：PR #1038（D-307，head a275a14c9）實作 stdio MCP 伺服器 2026-07-28 協定自動判斷新舊版，對應 REQ-261 FR-261-09 Batch 1。全部改動位於 oh-my-moda-mcp 與 oh-my-moda-cli 測試檔、docs/usage.md 與 docs/notes/swe/D-307.md；未碰 scripts／hooks／.claude／.github／AGENTS.md，亦無重複巢狀目錄、備份暫存檔、衝突標記或憑證。

CI 結果（本單所載 head a275a14c9）：oh-my-moda-mcp 整合測試 131 過 0 失（run 52716571627）、oh-my-moda-cli d307_ 2 過 0 失（run 52717125715）、oh-my-moda-cli d145_ 68 過 0 失（run 52717595169）。先前失敗的 d145_env_background::respawn_reapplies_the_current_settings 已於 a275a14c9 修正並新增 d307_servers_are_not_restarted_while_exiting 驗證。驗收條件 AC-1～AC-9 均有對應測試並通過。

未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，或會讓流程腳本讀錯的文件內容。

**備註：**
- era.rs `detect_stdio()` 判定為 `Incompatible` 並回錯時，連線物件依賴 Drop 釋放子行程，未在錯誤路徑中顯式呼叫 shutdown；未在測試中觀察到殘留行程，屬設計取捨，非阻塞缺陷。
- `listen_for_tool_changes()` 共用 `next_id` 與一般請求但不登記等待者（依設計故意），訂閱請求帶 `_meta` 三欄，與 AC-2「每個請求」相符。
- Modern 快取後的重連仍會送 `server/discover` 以取得 capabilities 與 instructions，但不再送 `initialize`，亦不套用較短探測上限；此為 AC-7 文件所述的有意行為，非缺失。
- HTTP 傳輸的新版協定與 events/* 機制明確不在本次範圍（D-333、D-098），未動。
