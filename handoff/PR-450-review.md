**Task ID:** PR-450-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-267 的 PR #450（swe 分支 `SA-267-swe-20261910`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7dae01d974afd010a71938420cf78866444bd8b0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-450/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-267 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-450/PR.diff | 529／67 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-450/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-450/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7dae01d974afd010a71938420cf78866444bd8b0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-450-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7dae01d974afd010a71938420cf78866444bd8b0
**Review：** PASS

SA-267 對照 REQ-261（PM 2026-12-20 推翻 OQ-1）逐條核對：AC-261-01 由 config/mcp_events.rs 頂層鍵 mcpEventSubscriptions（預設 false、managed 層優先、非布林視為未設定；已核 resolve_managed_settings 層名確為 "managed"）提供開關，McpTool::new 以 session_sink() 決定是否掛 sink；AC-261-02 由 reader.rs 背景 task 將 notifications/message／resources/updated 轉 McpEvent，經 stderr 一行 `MCP <server>: <摘要>` 呈現（去控制字元、240 字上限，-p 不污染 stdout）；NFR-261-01 的回應配對改為 pending waiters（id→oneshot），逾時後 request() 移除 waiter、stale 回應被丟棄，EOF 時 reader 於同一把鎖下設 eof 並清空 waiters，exchange 先檢查 eof 再登記，無競態遺漏；錯誤訊息（timeout／exited／rpc_error）與 D-036 原文相同，server→client 請求仍回 ping／method-not-found，未刪既有行為。read_resource 的 subscribed 鎖為 if 條件內暫存值，不跨 await；subscribe 失敗吞掉屬 best effort 且有註明。Drop 時 abort reader、child kill_on_drop。無 scripts／hooks 改動、無憑證、無備份檔；crates/ 外僅 docs/notes/swe/SA-267.md 屬本任務筆記。測試涵蓋開關預設關不送 subscribe、推送無需後續請求即送達、通知穿插不影響配對、伺服器支援才訂閱且只訂一次、伺服器無 capability 不訂閱。非阻擋觀察：subscribe 首次失敗後該 URI 不再重試（已在 HashSet），屬 best effort 設計取捨。
