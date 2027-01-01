**Task ID:** PR-1138-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-390 的 PR #1138（swe 分支 `D-390-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8b26ca97c6a99bee796b7ff20f97db7a1efd62ef
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1138/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-390 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-390-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1138/PR.diff | 389／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1138/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1138/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8b26ca97c6a99bee796b7ff20f97db7a1efd62ef`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1138-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8b26ca97c6a99bee796b7ff20f97db7a1efd62ef
**Review：** PASS

判定摘要：D-390（PR #1138）全部驗收條件均已滿足。api_error/result_kind.rs 的 `is_api_error` 僅以 `downcast_ref` 判斷 API 錯誤（HttpStatusError／StreamApiError／TransportError／FallbackExhausted／InterruptedOutput／MaxTokensError／ResponseError），不比對文字；`print_failure` 先判 API 錯誤（subtype=success、is_error=true、結束碼仍為 1），再判 "maximum iterations"（error_max_turns），否則 error_during_execution；`--max-turns` 與結構化輸出重試用盡（error_max_structured_output_retries）的 subtype 不變。空回應／回應無法解析／缺 finish_reason／達輸出上限改用 `ResponseError`，訊息字串不變；`api_error::text` 不認 `ResponseError`，退回 `err.to_string()`，互動畫面與改動前相同。新增 d390_result_subtype.rs 7 項整合測試；d216_mode_row_api_error.rs 與 sa012_output_format.rs 的既有斷言已改為 `success`；D-048.sh／D-107.sh 依部署版 commit（`git merge-base --is-ancestor 1bb91b53e`）決定接受 `success` 還是 `success|error_during_execution`。REQ-012 FR-012-09 已寫入此 D-390 例外（PM 2027-01-01，照 CC），實作與之完全一致。靜態審查未發現 FAIL 等級缺陷：編譯依賴（各 downcast 類型皆實作 `std::error::Error` 並已 pub 匯出，`ResponseError` 為 String 唯一欄位，自動滿足 Send + Sync）、無呼叫點比對被改的錯誤訊息字串、測試輔助（`piped_with`、`cut_stream`、`ask`）皆已存在。

**備註：**
- `InterruptedOutput` 已列入 `is_api_error`：符合 AC「連線失敗或中斷屬 API 錯誤」，`-p` 連線中斷耗盡保留重試時會回 subtype=success、is_error=true、exit 1，屬設計一致，非缺陷。
- D-048.sh 以絕對路徑呼叫 git、D-107.sh 用 $REPO，路徑相同僅寫法不一，不影響判定。
- docs/usage.md:4867 的「私鑰」為 mTLS 說明文件中的預留路徑，非實際憑證，且未被本 PR 改動（本 PR 只動 usage.md 869–870）。
- main.rs 新增的 `// dNNN`／`// saNNN` 註解為與 main 合併的預留 ID，屬合併噪音，不影響編譯。
- 本審查僅可靜態審查（未獨立執行 CI）；PR 註記 d390_ 7 項於 run 53042982893 QUICK PASS，若此 head 的 CI 對相關測試顯示失敗，應以 CI 結果回判。
