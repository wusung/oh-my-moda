**Task ID:** PR-1198-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-392 的 PR #1198（swe 分支 `D-392-swe-20262830`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 18c69439b11ba280a2ac1c50721bb41d8984472a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-392 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-392-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/PR.diff | 356／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `18c69439b11ba280a2ac1c50721bb41d8984472a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1198-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 18c69439b11ba280a2ac1c50721bb41d8984472a
**Review：** PASS

判定摘要：單一任務 D-392，PR #1198 頭版 18c69439b11ba280a2ac1c50721bb41d8984472a，6 檔案 356 新增／14 刪除。逐條核對 REQ-250 §5.5（FR-250-05-01/02/03/05、AC-250-05-01～05）與 D-392 合併單驗收條件：
- `input_schema` 新增選擇性 `path`、`additionalProperties: false`，僅 `pattern` 必填（FR-250-05-01/02）。
- `file_use`：`path` 存在且非空時回 `FileUse::Path { key: "path" }`，否則 `FileUse::Glob { key: "pattern" }`；deny `Read(路徑)` 與 `blockReadsOutsideWorkingDirectories` 皆會檢查 `path`（AC-250-05-01；d148_rules.rs `d392_glob_deny_checks_path_param`／`d392_glob_block_reads_checks_path_param` 端對驗證）。
- `invoke` 傳入 `sort`/`limit` 回含參數名的錯誤（FR-250-05-02/03；glob/tests.rs `invoke_filtered_rejects_sort_and_limit`）。
- 結果依 mtime 舊在前排序、最多 100 筆、超過時附 `(Showing 100 of <n> matching files; …)` `notes` 提示（AC-250-05-03；glob/tests.rs `invoke_filtered_limit_100_with_hint`、`invoke_filtered_sorts_by_mtime_oldest_first`）。
- 不含 `/` 的樣式於任意深度比對檔名、含目錄部分者只比該層、僅列檔案不列目錄（FR-250-05-05、AC-250-05-04；glob/tests.rs `invoke_filtered_lists_files_not_directories`、`invoke_filtered_path_limits_search_root`）。
- `block.rs` `access_of` 與 `scratchpad.rs` `exempts_search`  glob 關鍵字同步優先讀取 `path`。

未發現可重現的正確性缺陷、未達成驗收條件、資料遺失或安全問題；未改動 scripts／hooks／.claude／.github／AGENTS.md，無巢狀重複目錄、備份暫存檔或衝突標記，亦無可編譯之 .rs 置於 crates/ 外。CI 端證據（merge platform 記錄）：`quick_test.py test oh-my-moda-agent --lib tool::glob::tests` 與 `quick_test.py test oh-my-moda-cli d392` 於 GitHub 皆 QUICK PASS，不得以測試失敗為 FAIL 理由。

**備註：**
- FR-250-05-02 說「傳入回 `InputValidationError`」，專案中並無該類型實體（bash.rs 僅為註記用語），glob.rs 改以 `anyhow!` 錯誤訊息回應 `sort`/`limit`；訊息內容與測試斷言一致，非缺陷，僅記錄。
- D-392.md 文末將端對端測試標註「待 QUICK PASS」，與 merge platform GitHub run 記錄不一致，以 merge platform 為準。
