**Task ID:** PR-920-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-111 的 PR #920（swe 分支 `D-111-swe-20262544`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** df42577c02daaa8c463674bc4f0f990dbf876972
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-111 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-111-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/PR.part-01.diff | 1485／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-920/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `df42577c02daaa8c463674bc4f0f990dbf876972`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-920-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** df42577c02daaa8c463674bc4f0f990dbf876972
**Review：** PASS

D-111：實作已覆蓋 AC-012-14～18 與 FR-012-11，四項端對端測試（d111_heartbeat_e2e、d111_subagent_retry_e2e、d111_parallel_subagent_e2e、d111_subagent_retry_event）與 `loop_/tool_progress`、`retry_event` 單元測試皆已同步加入，且 `tests/it/main.rs` 已依字母序登記四個 `d111_*` 模組；未發現可重現缺陷。心跳：`Heartbeat::during` 包裝 `run_tool`，預設 30 秒、可由 `OMMD_TOOL_HEARTBEAT_MS` 覆寫，編號從 0 起、`parent_tool_use_id` 指回工具呼叫 id、工作結束即停止、事件不含工具參數；子代理內部工具由轉送端濾除（agent.rs 與 tool/agent.rs 的 forwarder），text／json 不會產生 `tool_progress`（text 不裝 sink；json 的 sink 僅在 stream-json 時 `println`；`retry_event::enable()` 僅於 stream-json 開啟）。子代理重試：經 `subagent_request` 註記，`show()` 送 `subagent_retry`（attempt、error_status、error_category；429／529／500／斷線對應 rate_limit／overloaded／server_error／unknown），恢復後僅於 `retried == true` 時送不含 `subagent_retry` 的 `tool_progress`；`emit` 對子代理不送 `system/api_retry`（`subagent_ctx` 守衛，且子代理 `generate_once` 不設 MAIN_SESSION）。docs/usage.md 已同步記錄行為。未見憑證、衝突標記、巢狀重複目錄、備份暫存檔；handoff/ 未改動，符合 merge-guard 要求。

**備註：**
- scripts/module-baseline.json：`interactive_loop` 基準由 204 下修為 200，該函式 lint 量測實際為 200 行，與 D-111 程式碼無關，且不改變 lint 通過／失敗狀態（仍由基準吸收），不列為缺陷。
- docs/notes/swe/D-111.md「測試」節寫「註冊三個新模組」，實際 `tests/it/main.rs` 註冊四個 d111_ 模組（含 d111_subagent_retry_event），與檔案清單及 AC-012-14～18 四條一致；屬說文與 diff 微小出入，不影響判定。
