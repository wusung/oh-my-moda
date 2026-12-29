**Task ID:** PR-1009-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-324 的 PR #1009（swe 分支 `D-324-swe-20262659`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a29807ed2b83b63bb1260409a42cb9b436b9dabf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1009/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-324 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-324-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1009/PR.diff | 299／128 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1009/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1009/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a29807ed2b83b63bb1260409a42cb9b436b9dabf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1009-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a29807ed2b83b63bb1260409a42cb9b436b9dabf
**Review：** PASS

D-324（PR #1009，head a29807ed2b83b63bb1260409a42cb9b436b9dabf，12 檔 +299/-128）已核對 REQ-081（REQ-081-usage-command.md）：FR-081-11 與 AC-081-13～17。實作在 `oh-my-moda-agent/src/request_cost.rs` 新增 `history_requests()`：端點有 `has_tokens()` 時只採端點數字，無回報（含只有 `api_duration_ms` 的舊會話紀錄，即 D-324）才以對話文字估算並標示 `estimated`，逐次請求獨立判斷，會話結尾未被助手回覆吸收的輸入亦計入估算。三處消費端皆改用同一份判斷：`commands/usage.rs` `stats_from_history`、`commands/usage/breakdown.rs` `attribute_entries` 與 `plan_breakdown`（share 上限 100%）、`statusline/payload.rs` `count_history`（`total_api_duration_ms` 仍累加）；`/usage`、`/cost`、`/stats` 與狀態列 `cost.total_cost_usd` 共用同一組 token 與費率。`price_table.rs` 新增 `total_tokens()`，`is_empty()` 行為等價。

測試方面，`request_cost/tests.rs` 8 筆單元測試（回報優先、未回報估算、逐次獨立判斷、結尾未回覆、快取僅回報、工具引數計入輸出、無可計）期望值與實作逐一吻合；整合測試 `d279_tool_results_are_not_added_to_reported_usage`（AC-081-13，$0.0198，MCP 工具結果不重複計入）、`d324_requests_without_reported_usage_are_estimated`（AC-081-14、17）、`d279_breakdown_share_uses_reported_totals`（AC-081-16，share 分母為端點總量、上限 100%、`/usage`/`/cost`/`/stats` 輸出一致）與 `statusline/tests.rs` 新案（AC-081-14、17）均對應驗收條件。

程式碼衛生：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記；未改 scripts／hooks／.claude／.github／AGENTS.md，無資源類／策略面路徑，無憑證。匯入與型別檢查一致（`history_requests` 欄位 pub、`HashMap<&str, String>` 鍵借用自 `entries` 生命週期、無未使用匯入）。CI：patrol.log 顯示 PR #1009 狀態為 PR WAIT；build／test／lint 由 merge-guard 腳本另行判定，本判定未以「測試會失敗」作為 FAIL 理由。

結論：符合 FR-081-11 與 AC-081-13～17，無可重現的正確性缺陷，不刪除既有行為（行為變更皆為 D-279／D-324 所述），無與任務無關的改動，判 PASS。

**備註：**
- docs/usage.md 保留 v0.11.x「已知限制」段落，並新增 v0.12.0 逐次請求計算說明，兩者並存屬文件編輯取捨，不影響程式碼正確性。
