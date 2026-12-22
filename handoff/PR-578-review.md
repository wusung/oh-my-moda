**Task ID:** PR-578-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-081 的 PR #578（swe 分支 `D-081-swe-20262145`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b4929034bc970f0d3a3b4efd300bff866c734701
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-081 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/PR.diff | 428／195 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-578/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b4929034bc970f0d3a3b4efd300bff866c734701`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-578-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b4929034bc970f0d3a3b4efd300bff866c734701
**Review：** PASS

任務 D-081（PR #578，head b4929034bc970f0d3a3b4efd300bff866c734701）判定通過。

逐項核對：snapshot_payload 的 context_window_size 改用 model_limits::cached_limits 快取值，僅讀快取不發阻塞 HTTP，無快取或無 endpoint 時退回 ASSUMED_CONTEXT_WINDOW；statusLine cost.total_cost_usd / total_api_duration_ms 與 --print result 的 total_cost_usd 已填實；usage/cost/stats 與 breakdown 以 HistoryEntry.usage 的 API 用量為準，缺 usage 時退回本地估算並以 estimated 標記「部分為本地估算」。Model::endpoint() 新增預設方法，AnthropicModel/ModaModel 實作；Usage/StopReason 補 Serialize/Deserialize；所有 HistoryEntry::Assistant 比對/建構站皆已調整，build_payload 呼叫站簽章同步更新；module-baseline.json 基準 268→258 與 print_prompt_text 拆分相符。新增三項對應單元測試。

無憑證、無備份/暫存檔、無巢狀重複目錄、無衝突標記、無 crates/ 外無關聯 .rs；scripts/module-baseline.json 為許可的基準下修。REQ-081/REQ-076/REQ-049 驗收條件均有對應實作。

注意（非阻塞）：commands/usage.rs 搬移定價邏輯至 crate::pricing 後，DATA_RESIDENCY_FACTOR/ModelPrice/estimated_cost_usd/model_price/model_price_table/normalize_model 等匯入未在該檔使用；預設工具鏈僅出現 unused-import 警告，不影響 cargo check / cargo test，若 CI 以 -D warnings 執行 clippy 會 FAIL，建議併同清理。
