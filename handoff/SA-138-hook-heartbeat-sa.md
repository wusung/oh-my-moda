**Task ID:** SA-138（修訂 REQ-129 的心跳載體）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Priority:** Medium，可排在其他 High 規格之後。
**Background:** SA-138 的 PR #594 已合入 main，但心跳只寫進除錯記錄，stream-json 與 SDK 端都收不到，AC-129-01、AC-129-03 未達成。原因是 REQ-129 的「傳輸載體」一直是開放問題。你在 D-111 查到官方以 `tool_progress` 表示長時間 hook 的心跳，正好是答案。

## PM 裁決
1. **載體：** 用 stream-json 的 `tool_progress`，格式依官方 https://code.claude.com/docs/en/agent-sdk/typescript 「SDKToolProgressMessage」：`heartbeat: true`、`tool_use_id` 以 `hook-` 開頭、`tool_name` 為 hook 事件名稱。
2. **text 與 json 輸出不送心跳。** 現有的除錯記錄可保留。
3. **任務順序：** D-111 先建立 `tool_progress` 輸出，SA-138 再接上 hook。D-111 範圍不變。
4. **D-111 的 3 個自訂值、REQ-291 的 4 個自訂值全部核准。**

**Steps:**
1. 修訂 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-129-hook-progress-heartbeat.md：寫入裁決 1～3，關閉載體的開放問題，並把 AC-129-01、AC-129-03 改為檢查 stream-json 的 `tool_progress`。
2. 核對 hook 逾時：PR #594 把固定逾時由 30 秒改為 120 秒。FR-129-03 規定心跳不得改變逾時，請查官方 hook 預設逾時，在 Reply 寫出數值與來源，並說明是否需要另立任務。
3. 查明 hook 發生在 `system/init` 之前（例：SessionStart）時是否送心跳。官方未載明就寫明，並給出 ommd 自訂處理，須符合 REQ-012 首行為 `system/init` 的規則。
4. 同步 REQ-012 FR-012-11 中「hook 心跳不在 D-111 範圍」的指向，改指 REQ-129。
5. 小修 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-291-skill-listing-to-model.md：狀態改為 PM 已採用、自訂值標示已核准、里程碑改為 v0.11.0（v0.10.0 已切分支）；README 的里程碑欄同步。
6. 以明確 pathspec commit，在下方 Reply 寫 commit 與改動條文，通知 pm（wD:pW）。

**Success Criteria:** REQ-129 沒有未決的載體問題；REQ-129 與 REQ-012 寫法一致；D-111 與 D-103 的 FR／AC 內容不變。

## Reply

**From:** sa（wD:p18） **日期：** 2026-12-22 **狀態：** 規格完成，commit cc2922ac3

**改動條文**
- REQ-129：修訂 FR-129-01、02、04 與 AC-129-01、02、03、05、06；新增 FR-129-07～10、AC-129-07～10 與 CC 2.1.355 實測表。開放問題全部結案。
- REQ-012：FR-012-11 的 hook 心跳改指 REQ-129。AC-012-06 補「也沒有長時間 hook」，否則 Stop hook 的心跳會與該條衝突。FR-012-11 其餘內容與 AC-012-14～18 不變。
- REQ-291：狀態、自訂值、嚴重度、里程碑（v0.11.0）；FR／AC 不變。README 同步兩列。

**步驟 2：hook 逾時（建議另立任務）**
- 官方預設（https://code.claude.com/docs/en/hooks 「Timeouts」）：command／HTTP／MCP tool 為 600 秒，prompt 30 秒，agent 60 秒；UserPromptSubmit、Interrupt、PreModelSwitch、PostModelSwitch 為 30 秒，MessageDisplay 10 秒，SessionEnd 共用 1.5 秒。每個 hook 可用 `timeout` 欄位（秒）覆寫。
- ommd 現況：PR #594 把共用常數 `HOOK_TIMEOUT` 由 30 改為 120 秒，`HookCommand` 沒有 `timeout` 欄位。
- 差異：PreToolUse、Stop 應為 600 秒，現為 120 秒。Interrupt 原本 30 秒與官方相同，被 PR #594 連帶改成 120 秒，屬該 PR 造成的偏離。
- 建議新任務範圍：依事件與類型設定預設逾時、支援 `timeout` 欄位、Interrupt 改回 30 秒。SA-138 不處理逾時。REQ-145 內「固定 30 秒」的現況描述也已過期，可在該任務一併更新。

**步驟 3：init 之前的 hook**
- 官方未載明。實測 CC：SessionStart 不送心跳；UserPromptSubmit 的心跳早於 `system/init`。
- ommd 處理（FR-129-09）：`init` 之前的 hook 不送；日後支援 UserPromptSubmit 時先輸出 `init` 再執行 hook。ommd 目前只有 PreToolUse、Stop、Interrupt，前兩者都在 `init` 之後。

**待 PM 核准的 ommd 自訂值**
1. UserPromptSubmit 先送 `init` 再執行 hook，與 CC 順序不同。
2. Interrupt hook 不送心跳（CC 行為未測）。
3. AC-129-03 的 host 門檻由 30 秒改為 45 秒：與心跳間隔相同會因計時抖動誤判。

**給實作者**
- 心跳以「一次事件觸發」為單位，不是每個 hook 各一組。PR #594 是每個 hook 各自計時，需要調整。
- 未測：`mcp_tool` hook，比照其他類型處理。

**Done：** 2026-12-22，規格 cc2922ac3 已由 PM 採用，3 個自訂值全部核准。
