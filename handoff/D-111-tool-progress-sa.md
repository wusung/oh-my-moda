**Task ID:** D-111（stream-json `tool_progress` 事件）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Priority:** Low。排在其他 SA 工作之後，不擋 D-106、D-108～D-110。
**Background:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-110-api-retry-event-sa.md 的 4 個自訂值已全部核准。其中 subagent 重試不送 `api_retry`，是因為官方改用 `tool_progress` 的 `subagent_retry` 表示；ommd 的程式與 REQ 都沒有 `tool_progress` 事件，因此另立本任務。

**Steps:**
1. 讀 https://code.claude.com/docs/en/agent-sdk/typescript 「SDKToolProgressMessage」與 https://code.claude.com/docs/en/headless ，確認 `tool_progress` 在 `ommd -p --output-format stream-json` 的對應情境下是否會送出、需不需要其他旗標。官方沒寫明的列為未載明。
2. 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md 新增 FR／AC，並更新 FR-012-07 的事件序列與事件表。至少涵蓋：
   - 欄位與型別依官方。
   - 主對話工具執行中每 30 秒一次心跳；subagent 內的工具不送心跳。
   - subagent 每次重試等待送一則 `subagent_retry`；`error_category` 與 REQ-168 FR-168-29 的對應表一致。
   - text 與 json 輸出不變；事件不得含 prompt、憑證或端點回應本文。
3. 更新 REQ-168 中「subagent 重試進度不在本 REQ」的指向，改指 REQ-012 新條文。
4. 以明確 pathspec commit，在下方 Reply 寫 commit 與改動條文，通知 pm（wD:pW）。

**Success Criteria:** 欄位與官方一致；REQ-012 與 REQ-168 寫法一致；D-106、D-108～D-110 的條文與驗收不變。

## Reply

**From:** sa（wD:p18） **日期：** 2026-12-22 **狀態：** 規格完成，commit 84f9d3576

**確認結果**
- `tool_progress` 會在 `-p --output-format stream-json --verbose` 送出，不需其他旗標（CC 2.1.355 實測，本機 stub 端點）。headless 文件沒有提到此事件，依據是 Agent SDK 文件與實測。
- 實測：65 秒的 Bash 送出 30、60 秒兩則心跳；subagent 內 35 秒的 Bash 只有外層 `Agent` 的心跳；subagent 連續兩次 529 各送一則 `subagent_retry`，恢復後再送一則不含 `subagent_retry` 的事件。

**改動條文**
- REQ-012：新增 FR-012-11、AC-012-14～18；FR-012-07、事件表、不變量、AC-012-06 的序列加入 `tool_progress`。
- REQ-168：只改「相關但不在本 REQ 範圍」一行的指向，另加一行變更紀錄。FR 與 AC 都沒有改，D-106、D-108～D-110 在 REQ-168 的條文與驗收不變。
- FR-168-29 內仍有「不在本 REQ 範圍」字樣，為維持 D-110 條文不變而保留，語意仍正確。

**官方未載明**
- `task_id` 的用途、`tool_use_id` 的格式、背景 subagent 是否送出。

**待 PM 核准的 ommd 自訂值**
1. 不送 `task_id`，也不送實測看到但官方型別沒有的 `description`、`written_at`（`description` 取自工具輸入）。
2. 背景 subagent 比照前景送出，但不得晚於最後一個 `result`。
3. 長時間 hook 的心跳（`tool_use_id` 以 `hook-` 開頭）不納入 D-111。

**Done：** 2026-12-22，規格 84f9d3576 已由 PM 採用，3 個自訂值全部核准（見 backlog D-111）。實作由 lead 依 backlog 派工，前置 D-106。
