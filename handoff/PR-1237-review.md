**Task ID:** PR-1237-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 MAIN-CI-fail-bac5952b8900 的 PR #1237（swe 分支 `MAIN-CI-fail-bac5952b8900-swe-20263072`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4effb70a512aec467d3196bf3960354f27d831d0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1237/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| MAIN-CI-fail-bac5952b8900 | /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-bac5952b8900-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1237/PR.diff | 14／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1237/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1237/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4effb70a512aec467d3196bf3960354f27d831d0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1237-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4effb70a512aec467d3196bf3960354f27d831d0
**Review：** PASS
**備註：**
- 已讀 REQ-327（FR-327-05 mTLS、FR-327-11 錯誤訊息）：改動僅在 `connection_hint`；CERT/KEY 已設定時仍回 `"client certificate not used: {problem}"`，符合「錯誤訊息指出要檢查的變數」；未設定憑證時現行 match 分支已回 `"the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT..."`，未刪除既有行為。
- `network_support/mod.rs:144` `Sandbox::command` 呼叫 `env_clear()`，CLI 子行程不繼承測試行程環境變數，故 `endpoint_refuses_without_a_client_certificate` 子行程中 `identity()` 一定為 `None`（環境變數未設定即 `load()` 回 `None`），修前修後對該測試路徑等同；新增的 `cert_configured || key_configured` 守門只影響「身分有 problem 且憑證均未設定」的子行程不可達分支，視為防禦性重構，不刪既達行為。
- 無 panic/unwrap 處理使用者輸入、未吞錯誤、未記錄變數值（NFR-327-01）；僅使用穩定 API（`var_os`、`OsString::is_empty`、`Option::is_some_and`），語法無礙。本會話無建置工具，`cargo check -p oh-my-moda-model` 未實際執行，以原始碼檢查。
- repo 內找不到本 head（4effb70a51…）的測試／QA 報告（docs/test-reports、docs/qa、handoff 均無），依規則不以「測試可能失敗」作 FAIL 理由；build／test／lint 與 merge-guard 由平台腳本另判。
