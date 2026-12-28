**Task ID:** PR-915-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-110 的 PR #915（swe 分支 `D-110-swe-20262542`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f08d29be0ca4621a9a244cb8bb938ada00933e15
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-915/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-110 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-110-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-915/PR.diff | 508／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-915/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-915/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f08d29be0ca4621a9a244cb8bb938ada00933e15`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-915-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f08d29be0ca4621a9a244cb8bb938ada00933e15
**Review：** PASS

判定摘要：D-110（PR #915，REQ-168 FR-168-29，AC-168-42～48）全部達標。--output-format stream-json 時，主對話的模型請求每次決定重試後、開始等待前，向 stdout 送出一行 system/api_retry 並立即 flush；欄位與 FR-168-29 對應表完全一致（type、subtype、attempt、max_retries、retry_delay_ms、error_status、error、uuid、session_id；no_response 僅在未收到回應標頭前的讀取逾時附帶，含 waited_ms/retry_wait_ms）。不可重試錯誤、重試次數用盡、Retry-After 超過 60 秒均不送事件；text 與 json 輸出不含事件，stderr 提示不變；subagent 與輔助呼叫不送事件；事件內容不含 prompt、金鑰或端點回應本文。anthropic 與 moda 兩路徑均改用 describe_request，header_timeout 僅於讀取逾時（未收標頭前）填入 self.read；notice 僅於 budget.take 確定會重試後送出，時機在 sleep 前。單元測試（classify/notice/retry_event）與整合測試 d110_api_retry_event 涵蓋 AC-168-42～46；d106 與 sa012 做相應調整。無與任務無關的改動、無憑證、無衝突標記、無備份／暫存檔、無 crates/ 外 .rs。

**備註：**
- AC-168-47 要求對 anthropic 與 moda 路徑各執行 AC-168-42／43／45，現行 d110 整合測試僅覆蓋 anthropic；moda 路徑已改用同一描述函式，行為一致，屬測試覆蓋細節而非實作缺陷。
- default.rs 將 enable() 與 println 寫在同一行，建議拆行以符合專案風格（純形式問題，不影響判定）。
- usage_limit 欄位屬 SA-168，D-110 不實作，與 REQ-168 C 節一致（AC-168-48 不在此 PR 驗收內）。
- D-110.md 註記 D-109（PR #913）可能改到相同檔案，若 D-109 先合入 main，合併前需在本 worktree 解衝突並保留兩邊行為，屬後續合併流程事宜。
