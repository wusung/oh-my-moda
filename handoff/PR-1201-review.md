**Task ID:** PR-1201-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-394 的 PR #1201（swe 分支 `D-394-swe-20262844`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8cee3ea996f3145cc595bbac738a95a3b4140f43
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1201/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-394 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-394-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1201/PR.diff | 111／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1201/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1201/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8cee3ea996f3145cc595bbac738a95a3b4140f43`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1201-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8cee3ea996f3145cc595bbac738a95a3b4140f43
**Review：** PASS

摘要：PR #1201（D-394-swe-20262844）僅異動三檔，與 files.txt／checks.md 範圍一致：docs/notes/swe/D-394.md 新增（任務修正筆記）、oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs（+11/−1，加 `mod tests;` 與 `**/` 前綴邏輯）、glob/tests.rs 新增 61 行（兩個測試）。無 scripts／hooks／.claude／.github／AGENTS.md 變更、無巢狀重複目錄、無備份暫存檔、無合併衝突標記、無憑證。

glob.rs：無 `path` 且 pattern 不含 `/` 時自動前綴 `**/`，使 `*.txt` 等同 `**/*.txt`，遞迴列出任何深度的檔名（含隱藏檔）、不列目錄；含目錄部分的樣式（`sub/*.txt`）只比該層；有 `path` 時樣式不加前綴、以 path 為搜尋根。未新增 path／sort／limit（D-392／D-393 另處），未刪除既有行為。對齊 REQ-250 FR-250-05-05 與 AC-250-05-04（docs/requirements/sa/REQ-250-cc-all-tools.md:156、161）。

glob/tests.rs：glob_star_txt_matches_any_depth（頂層、子目錄、深層、隱藏檔皆列出，e.md 不列）與 glob_sub_star_txt_only_one_layer（sub/*.txt 不列 sub/deep/c.txt），直接對應 AC-250-05-04。docs/notes/swe/D-394.md 補 2027-01-01 swe-20262928 修正筆記（將 main 合入分支解決與 main 衝突、根因、教訓），未列未實作項目。

判定：程式碼層面未發現可重現的缺陷，驗收條件與 REQ 對應正確。合併單所列 CI（cargo check QUICK PASS run 53113054463；cargo test glob:: 8 passed run 53113305947；module_lint baseline 不變）僅以單上之宣稱，此審查只讀未獨立建置，故不以測試結果列為 FAIL 理由。

**備註：**
- 本審查未獨立執行 cargo check / cargo test，採合併單列出的 GitHub run PASS 宣稱。
