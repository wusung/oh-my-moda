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
