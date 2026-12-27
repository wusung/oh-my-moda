**Task ID:** PR-907-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-107 的 PR #907（swe 分支 `D-107-swe-20262540`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a638745420a77956f51a79ab9dc92aaf7518f1a4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-907/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-107 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-107-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-907/PR.diff | 37／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-907/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-907/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a638745420a77956f51a79ab9dc92aaf7518f1a4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-907-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a638745420a77956f51a79ab9dc92aaf7518f1a4
**Review：** PASS

PR #907（head a638745420a77956f51a79ab9dc92aaf7518f1a4，D-107-swe-20262540）僅變更測試程式碼與新增一份 swe 開發筆記 docs/notes/swe/D-107.md，不改產品程式碼。四項測試皆將「綁定隨機埠 `:0` 後立即釋放」改為固定 `127.0.0.1:1`（`:0` 永不會配發埠 1），消除與平行執行的 mock server 撞埠造成的偶發失敗；對應斷言已同步調整（remote_control_client 斷言「Failed to connect to 127.0.0.1:1」，http/tests.rs 以 `closed: u16 = 1` 代替動態埠，預期「proxy refused the connection」）。各檔 `TcpListener` import 仍被其他行使用，無未使用 import；自動檢查確認無巢狀重複目錄、無備份／暫存檔、無合併衝突標記、未改動 scripts／hooks／.claude／.github／AGENTS.md、無資源類與策略面路徑、無憑證。合併單與 PR.diff 均未引用 REQ 編號（Grep `REQ-\d+` 於三檔皆為 0 匹配），故 REQ 驗收對照不適用。未發現可重現缺陷、未達成的驗收條件、安全或資料遺失問題，亦無違反產品原則或 CI 必要規範，判 PASS。

**備註：**
- 本判定僅就 PR 內容與合併單驗收條件；CI build／test／lint 及 merge-guard 的最終通過與否，由平台腳本另外判定，不在此判定內。
- PR.diff 在 http/tests.rs hunk 處僅顯示變更行與部分上下文，未列該測試其餘不變行；已以主分支同一區段（crates/oh-my-moda-hooks/src/http/tests.rs:133-149）交叉核對，hunk 內容完全一致，變更可正確套用。
- swe 筆記所述「sa012 測試已於 main 修好、本分支不再改動」與 PR 範圍一致，無需在此 PR 再改 sa012 相關檔。
- 本分支四項測試的本機 PASS 與 cargo check／module_lint 結果為 swe 自行申報，合併前仍以平台 CI 實測為準。
