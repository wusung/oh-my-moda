# 功能說明
Claude Code 2.1.323 起，在 `claude -p` 與 SDK 工作階段中，hook 長時間執行期間會每 30 秒發出一次進度心跳（progress heartbeat），讓 host（例如 Claude Desktop）不會把該回合判定為卡死（hung）而中斷。本 REQ 規範 ommd 在非互動輸出與 SDK 路徑上的對應行為。

# Claude Code 行為（來源）
Claude Code 2.1.323（2026-11-12）changelog，Added 節，逐字原文：

> Added a progress heartbeat every 30 seconds while hooks run long in `claude -p` and SDK sessions, so a host such as Claude Desktop won't end the turn as hung (once it includes this version)

【來源: https://code.claude.com/docs/en/changelog（2.1.323, 2026-11-12）】

官方 Agent SDK 文件（https://code.claude.com/docs/en/agent-sdk/typescript 「SDKToolProgressMessage」，2026-12-22 讀取）：

> On Agent SDK v0.3.323 or later, a heartbeat whose `tool_use_id` starts with `hook-` comes from a long-running hook, not a tool call. Its `tool_name` is the hook event name, such as `PreToolUse`.

黑箱實測（CC 2.1.355，隔離設定目錄、本機 stub 端點，`-p --output-format stream-json --verbose`）：

| # | 情境 | 結果 |
|---|---|---|
| H1 | `PreToolUse`／`PostToolUse` hook 執行 35 秒 | 滿 30 秒送一則：`tool_use_id` 為 `hook-<事件>-<工具呼叫 id>-heartbeat-0`，`parent_tool_use_id` 為工具呼叫 id，`tool_name` 為事件名稱，`elapsed_time_seconds` 為 30，`heartbeat:true` |
| H2 | `Stop`、`UserPromptSubmit` hook 執行 35 秒 | 同上，但工具呼叫 id 換成一個 UUID |
| H3 | 同一事件兩個 hook 平行執行 35 秒與 65 秒 | 共用一組心跳：30、60 秒各一則，不是每個 hook 各送 |
| H4 | hook 類型 `command`、`http`、`prompt`、`agent` | 都會送 |
| H5 | `async: true` 的 command hook | 不送 |
| H6 | `timeout: 40`、實際執行 80 秒 | 只有 30 秒一則，逾時後停止 |
| H7 | `SessionStart` hook 執行 65 秒 | 不送心跳；`init` 之前只有 `system/hook_started` 與 `system/hook_response` |
| H8 | `UserPromptSubmit` hook | 心跳出現在 `system/init` **之前** |
| H9 | `SessionEnd` hook 執行 35 秒 | 不送 |
| H10 | subagent 內工具的 `PreToolUse` hook 執行 35 秒 | 不送 hook 心跳，只有外層 `Agent` 工具的心跳 |
| H11 | `--output-format json` | 輸出不含心跳 |

官方未載明：`-heartbeat-<n>` 與 id 的組成、hook 發生在 `init` 之前時是否送心跳、多個 hook 是否合併。以上依實測。心跳不改變 hook 本身的語意或逾時規則。

# 使用者故事
作為在 CI 或 SDK host 中以 `ommd -p` 或 SDK 執行長時間 hook（例如大型測試、長時間掃描）的開發者，我希望 host 在 hook 執行期間持續收到進度訊號，而不是因為長時間無輸出就判定回合卡死並強制中斷，以免長任務被誤殺。

# 功能需求 (FR)
- FR-129-01（2026-12-22 修訂）：在 `-p`／`--print` 與 SDK 工作階段中，hook 每執行滿 30 秒，系統必須發出一次進度心跳，直到該事件的 hook 全部結束（成功、失敗或逾時）為止。未滿 30 秒不發。
- FR-129-02（2026-12-22 修訂）：以「一次事件觸發」為單位計時，同一次觸發的多個 hook 共用一組心跳（H3），從第一個 hook 開始執行起算；單一 hook 結束不重新計時，也不中斷心跳。ommd 目前依序執行同事件的 hook，同樣適用。
- FR-129-03：心跳僅為進度訊號，不得改變 hook 的逾時、重試、失敗處理與輸出解析行為。
- FR-129-04：心跳內容不得夾帶 hook 的 stdout/stderr 內容、hook 命令、工具輸入或任何可能的敏感輸出；僅含 FR-129-07 的欄位。
- FR-129-05：互動式工作階段不受本 REQ 影響（來源限定 `-p` 與 SDK）；互動模式維持現行行為。
- FR-129-06：心跳發送失敗（例如輸出 pipe 已關閉）不得導致回合中止或 hook 被殺；心跳為 best-effort。
- FR-129-07（2026-12-22 新增，PM 裁決 1）：心跳以 stream-json 的 `tool_progress` 事件送出，共同欄位依 REQ-012 FR-012-11，另規定：
  - `heartbeat: true`。
  - `tool_name`：hook 事件名稱（例：`PreToolUse`、`Stop`）。
  - `parent_tool_use_id`：工具類事件為該工具呼叫 id；其他事件為該次觸發產生的 UUID，同一次觸發內不變。
  - `tool_use_id`：`hook-<事件名稱>-<parent_tool_use_id>-heartbeat-<n>`，n 從 0 起。
  - `elapsed_time_seconds`：從該次觸發的第一個 hook 開始起算的秒數。
- FR-129-08（2026-12-22 新增，PM 裁決 2）：`text` 與 `json` 輸出不送心跳。現有除錯記錄可保留。
- FR-129-09（2026-12-22 新增）：與 `system/init`、`result` 的先後。
  - 心跳只在該輪 `system/init` 之後、`result` 之前送出，符合 REQ-012 FR-012-07。
  - 在 `init` 之前執行的 hook（例：`SessionStart`）不送心跳，與 H7 相同。
  - ommd 日後支援 `UserPromptSubmit` 時，須先輸出 `init` 再執行該 hook，使心跳落在 `init` 之後（ommd 自訂；CC 實測為 `init` 之前，見 H8）。
  - `result` 之後執行的 hook（例：`SessionEnd`）不送。
- FR-129-10（2026-12-22 新增）：適用範圍為主對話中會等待結果的 hook，不分 hook 類型。`async` hook 與 subagent 內的 hook 不送（H5、H10）。ommd 目前適用 `PreToolUse` 與 `Stop`；日後新增的事件與類型依本條處理。
  - `Interrupt` 維持不送：該輪正在中止，CC 行為未測（ommd 自訂）。

# 非功能需求
- NFR-129-01：心跳發送不得阻塞 hook 進程或模型回合的推進。
- NFR-129-02：心跳間隔穩定在 30 秒（允許小幅計時器抖動），不得密集轟炸 host（即不得遠高於每 30 秒一次）。
- NFR-129-03：心跳機制不得為短 hook（<30 秒）引入可感知的額外負擔；短 hook 完成即正常結束，不要求補發心跳。

# 驗收條件（可測試）
未另註明者，輸出格式為 `--output-format stream-json --verbose`，端點為本機 mock。自動測試可用 REQ-012 AC-012-14 的間隔覆寫縮短時間。
- AC-129-01（2026-12-22 修訂）：`PreToolUse` hook 執行 `sleep 75` → stdout 恰有兩則 hook 心跳 `tool_progress`，`elapsed_time_seconds` 約 30 與 60（容差 2 秒），`heartbeat:true`、`tool_name` 為 `PreToolUse`、`parent_tool_use_id` 等於該工具呼叫 id、`tool_use_id` 為 `hook-PreToolUse-<工具呼叫 id>-heartbeat-0` 與 `-1`；hook 正常完成、工具照常執行、exit 0。
- AC-129-02：hook 執行 `sleep 2` → 沒有 hook 心跳，回合正常結束。
- AC-129-03（2026-12-22 修訂）：mock host 讀取 stream-json，45 秒沒有新的一行就判定 hung；執行 75 秒 hook 的回合不被判定為 hung。關閉心跳的對照組會被判定為 hung。門檻由 30 秒改為 45 秒：心跳間隔就是 30 秒，門檻相同會因計時抖動誤判。
- AC-129-04：互動模式啟動相同任務，行為與本 REQ 實作前一致（無新增心跳輸出）。
- AC-129-05：hook 的 stdout、stderr 與命令各含一個 canary 字串 → 所有 `tool_progress` 都不含這些字串。
- AC-129-06：hook 因逾時被終止 → 終止後不再有該次觸發的心跳。
- AC-129-07（2026-12-22 新增）：`Stop` hook 執行 35 秒 → 一則心跳，`tool_name` 為 `Stop`，`parent_tool_use_id` 為 UUID；出現在 `init` 之後、`result` 之前；首行仍為 `system/init`，末行為 `result`。
- AC-129-08（2026-12-22 新增）：同一事件依序執行兩個 20 秒的 hook → 恰有一則心跳，`elapsed_time_seconds` 約 30。
- AC-129-09（2026-12-22 新增）：AC-129-01 的情境改用 `text` 與 `json` → stdout 不含心跳，`json` 仍為單一 JSON 物件。
- AC-129-10（2026-12-22 新增）：前景 subagent 內的工具觸發 35 秒的 `PreToolUse` hook → 沒有 `hook-` 開頭的心跳，只有外層 `Agent` 的心跳。

# 開放問題
全部結案（2026-12-22）：
- ~~傳輸載體~~：stream-json 的 `tool_progress`（PM 裁決，FR-129-07、08）。
- ~~首則心跳時機、「run long」門檻~~：滿 30 秒才發，短 hook 不發（FR-129-01，實測）。
- ~~適用的 hook 類型~~：會等待結果的 hook 都適用（FR-129-10）。`mcp_tool` hook 未實測，比照處理。
- ~~關聯資訊欄位~~：FR-129-07。
- ~~與 REQ-124 的互動~~：心跳不影響 exit code；hook 逾時的結果依既有失敗處理（FR-129-03）。
- ~~host 版本協商~~：不做。消費端依 REQ-012 FR-012-08 容忍未知事件。

# 任務順序（PM 裁決 3）
D-111 先建立 `tool_progress` 輸出，SA-138 再接上 hook。D-111 範圍不變。

# 相依
- REQ-004-hooks.md（hooks 執行模型）
- REQ-012-non-interactive.md（`-p` 非互動輸出路徑；FR-012-11 的 `tool_progress` 共同欄位，D-111）
- REQ-124-print-auto-mode-unchecked-action.md（`-p` 失敗語意）
- REQ-016-debug.md（心跳的可觀測性可能需 debug 輸出支援）

# 建議里程碑
M2 — 與 `-p`／SDK 自動化路徑同批；不影響互動模式預設體驗。

# 變更紀錄
- 2026-12-22 依 `handoff/SA-138-hook-heartbeat-sa.md` 修訂（SA-138）：載體定為 stream-json `tool_progress`；修訂 FR-129-01、02、04、AC-129-01、02、03、05、06；新增 FR-129-07～10、AC-129-07～10 與實測表；開放問題全部結案。

## CC 2.1.358 實測（SA-138；sa 2027-01-01，`docs/architecture/SA-138/`）

| 事件（hook `sleep` 35 秒） | `tool_progress` | `parent_tool_use_id` |
|---|---|---|
| `PreToolUse`、`PostToolUse`、`PostToolUseFailure` | 有 | 工具呼叫 id |
| `Stop`、`UserPromptSubmit` | 有 | 一個 UUID；`UserPromptSubmit` 的心跳在 `system/init` **之前** |
| `PermissionRequest`、`SessionStart`、`SubagentStart`、`SubagentStop` | 無 | — |
| 子代理內的 `PreToolUse` | 無 | — |
| `async: true` | 無（`hook_response` 在 `result` 之後） | — |

- 形狀：`tool_use_id: "hook-<事件>-<parent>-heartbeat-<n>"`（n 從 0）、`tool_name` = 事件名、`elapsed_time_seconds` 30、60…、`heartbeat: true`、`written_at`。
- 不需 `--include-hook-events` 也會送。命令內容不在心跳裡。
- 與 triage 暫定不同：`PermissionRequest` CC 不送。
- 未測：`PreCompact`、SA-413 新事件、`PreSkillShellCommand`、同事件兩個 hook 是否各自計時（兩個都短於 30 秒，無法區分）。
