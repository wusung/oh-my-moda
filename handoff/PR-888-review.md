**Task ID:** PR-888-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-204 的 PR #888（swe 分支 `D-204-swe-20262513`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b51dd8a09d34ae0dc471bcf2cfacc1325064121f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-888/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-204 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-204-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-888/PR.diff | 51／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-888/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-888/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b51dd8a09d34ae0dc471bcf2cfacc1325064121f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-888-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b51dd8a09d34ae0dc471bcf2cfacc1325064121f
**Review：** FAIL
- D-204｜實作缺陷｜merge platform 承諾的變更「移除 docs/usage.md 的 `ommd /compact` 範例」未落實。docs/usage.md:2284 與 :2427 仍保留 `ommd /compact "保留與當前任務相關的關鍵資訊"` 範例；:2273、:2275、:2397 仍將 /compact 列為釋放空間的指令建議，與本任務「不再提示不存在的 /compact」目的及上述變更條目不符（file:line 已核對，PR.diff 亦無此檔的改動）。
其餘改動符合驗收條件：五處來源檔的使用者面向 /compact 提示已統一改為 /autocompact 或 /clear（並說明 /clear 不保留對話內容），測試斷言與原始碼字串一致（含 /autocompact、/clear、不含 /compact、不保留對話內容）；未刪除既有行為，未碰 scripts／hooks，無憑證、無衝突標記、無巢狀重複目錄；swe 回報的 cargo check/cargo test/module_lint 結果已在 checks.md 列出。
**備註：**
- crates/oh-my-moda-agent/src/autocompact.rs:9 模組 doc 註釋仍說「a notice asks for /compact once the window is full」，與改後的 OFF_FULL_NOTICE 不一致（文件小錯，未在本 diff 中，建議併入修正）。
- swe 記錄「docs/usage.md：已無 /compact 要求」僅成立於 oh-my-moda/docs/usage.md；repo 根目錄 docs/usage.md 仍有上述 /compact 引用，以根目錄為準，故上述 FAIL 不因該記錄改變。
