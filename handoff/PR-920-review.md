**Task ID:** PR-920-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-111 的 PR #920（swe 分支 `D-111-swe-20262544`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a9aede71dd050ff9410e16b412ad001d8c577687
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-111 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-111-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/PR.diff | 610／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a9aede71dd050ff9410e16b412ad001d8c577687`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-920-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a9aede71dd050ff9410e16b412ad001d8c577687
**Review：** PASS

D-111（PR #920，head a9aede71d）實作符合 REQ-012 FR-012-11 與 AC-012-14～18：stream-json 下主對話工具執行滿 30 秒送 `heartbeat: true` 的 `tool_progress`（`tool_use_id` 為 `<工具呼叫 id>-heartbeat-<n>`，n 從 0 起；`parent_tool_use_id` 指回該工具呼叫 id；間隔以 `OMMD_TOOL_HEARTBEAT_MS` 覆寫；工具結束即停止，30 秒內結束不送），subagent 內部工具心跳在 `agent.rs` 與 `tool/agent.rs` 轉送端被篩除，前景 `Agent` 工具仍送心跳；子代理 API 錯誤重試前送不含 `heartbeat`、`tool_name` 為 `Agent`、攜帶 `subagent_retry`（`agent_id`/`attempt`/`max_retries`/`retry_delay_ms`/`error_status`/`error_category`，429/529/500/斷線對應 `rate_limit`/`overloaded`/`server_error`/`unknown`）的 `tool_progress`；恢復後送同 `parent_tool_use_id`、不含 `subagent_retry` 與 `heartbeat` 的補除事件；重試用盡時不送（`run()` 失敗以 `?` 提前結束，不達恢復事件）；`emit()` 在子代理語境不再送 `system/api_retry`。text／json 輸出不含 `tool_progress`，由 `d111_subagent_retry_event.rs` 的 `ac18_other_formats_no_tool_progress` 覆蓋。單元測試與 D-111.md §驗收對照與 AC 內容一致；合併單回報 `cargo check --workspace --tests`、`module_lint.py`（MODULE-LINT OK 1111，baseline 未調高）與 `d110` 迴歸測試通過。AC-012-14／16／17 的端對端測試因整合環境限制未在本機執行，合併單「未執行的驗收」已列明，以單元測試覆蓋，不列為 FAIL，需平台在整合環境補驗。

**備註：**
- FR-012-11 規定同一助手訊息平行啟動的子代理共用 `tool_use_id`（`agent_<助手訊息 id>`），本實作每個子代理獨立產生 `agent_<uuid>`；D-111.md 備註已說明此設計取捨，且 AC-012-17 僅要求 `parent_tool_use_id` 與 `agent_id` 不同，實作滿足。
- 子代理重試事件的 `session_id` 為空字串，D-111.md 備註已說明；消費端以 `parent_tool_use_id` 配對，不影響 AC-012-16。
- `interrupted.rs` 以 `suppress_spinner` 控制 `MAIN_SESSION`：該旗標僅由 `is_subagent` 設定（`agent.rs:668`），不影響主對話 `system/api_retry`（AC-012-13 所依賴行為保留）。
