---
id: REQ-406
title: 長時間 MCP 工具呼叫自動轉背景
status: draft
source: SA-420（doc-gaps G6）
updated: 2026-12-31
---

# 背景與目的

Claude Code 在主對話的 MCP 工具呼叫超過兩分鐘時，把呼叫移到背景任務，模型可以繼續工作，結果完成後以通知送回。ommd 目前一直等到呼叫結束或逾時。

# 依據

- 文件：<https://code.claude.com/docs/en/mcp#automatic-backgrounding-of-long-tool-calls>、<https://code.claude.com/docs/en/env-vars>（`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`）。
- 實測：CC 2.1.358，bwrap 斷網、假金鑰、loopback stub、stdio 假伺服器。腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-420/`（`probe.py`、`server.py`、`run.py`、`out/<情境>.txt`）。門檻以 `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS=3000` 縮短。

| 情境 | CC 實測 | 輸出 |
|---|---|---|
| 互動，超過門檻 | 工具呼叫先回一段「已轉背景」結果，回合結束；底列 `1 MCP task`；完成時送 `<task-notification>` 並觸發模型回應 | `tui-bg` |
| 互動，門檻 `0` | 一直等待，回原結果 | `tui-zero` |
| 互動，`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | 同上 | `tui-disable-bg` |
| `-p`，預設 | 不轉背景 | `p-default` |
| `-p`，`CLAUDE_AUTO_BACKGROUND_TASKS=1` | 轉背景；`-p` 等背景呼叫完成、通知送進模型後才結束 | `p-optin` |
| 轉背景後超過 `MCP_TOOL_TIMEOUT=6000` | 仍受限：通知 `failed`，結果 `Task failed: MCP server "s" tool "slow" timed out after 6s`，並送 `notifications/cancelled` | `tui-timeout` |
| `/tasks` 按 `x` 停止 | 送 `notifications/cancelled`；觀察 19 秒內沒有新的模型回合 | `tui-stop` |
| elicitation 對話框開著超過門檻 | 對話框期間不轉背景；回答後約 3 秒轉背景，訊息寫 `still running after 15s`（含對話框時間） | `tui-elicit` |
| Esc，前景呼叫進行中（對照） | 中斷回合並送 `notifications/cancelled`（`AbortError: user-cancel`） | `esc-fg` |
| Esc，已轉背景、模型回合進行中 | 只中斷回合；背景呼叫不取消，結束後照常送 `completed` 通知並觸發模型回合（通知同時附 `You were stopped before you had finished…` 提醒） | `esc-bg-busy`（對照 `noesc-bg-busy`） |
| Esc，已轉背景、閒置（按一次／兩次） | 沒有效果；不送取消，完成後照常通知 | `esc-bg-idle`、`esc-bg-idle2` |

轉背景時的工具結果（實測原文，`<…>` 為變數）：

```text
MCP tool "<server>/<tool>" is still running after <n>s. It was moved to the background as task <id> and keeps running; you'll receive a notification with the result when it completes. You can keep working in the meantime. To stop it, use TaskStop with task_id "<id>". Note: it does not survive exiting this session.
```

完成通知：

```text
<task-notification>
<task-id><id></task-id>
<status>completed</status>
<summary>MCP task <id> (<server>/<tool>) completed.</summary>
<result>
<工具結果文字>
</result>
</task-notification>
```

未實測（以文件為準）：子代理的呼叫不轉背景；IDE 伺服器的呼叫不轉背景；HTTP／SSE 傳輸；MCP tasks 擴充；預設值 120000 本身。

# ommd 現況

- `crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs:55-58`：`invoke` 直接等 `session.call` 回傳，沒有轉背景。
- `crates/oh-my-moda-mcp/src/timeouts.rs:6`：工具呼叫預設總時限 600 秒（CC 約 28 小時）。
- `crates/oh-my-moda-agent/src/tool/bash/tasks.rs:108-135`：背景任務註冊表的欄位綁定行程群組（`pgid`、`group_alive`、`output_file`、`cwd`），不能直接登記 MCP 呼叫。
- `crates/oh-my-moda-agent/src/tool/bash/migrate.rs:26`：已有 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS` 與 Bash 前景轉背景。
- `/tasks` 已實作（`slash_commands/tasks.rs`），已能夾列 MCP 事件訂閱。
- 沒有 `TaskStop` 工具：模型無法停止背景項。

# 功能需求

- FR-406-01：主對話的 MCP 工具呼叫執行超過門檻仍未結束時，移到背景：該次 `tool_use` 立即得到上述「已轉背景」結果（不是錯誤），回合繼續；原呼叫不中斷、不重送。
- FR-406-02：門檻由 `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`（毫秒）決定，預設 120000；`0` 關閉。`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 也關閉。
- FR-406-03：以下不轉背景：子代理的呼叫；`-p`（除非 `CLAUDE_AUTO_BACKGROUND_TASKS=1`）。
- FR-406-04：呼叫結束時送 `<task-notification>`（`completed` 或 `failed`，含結果或錯誤）給主對話；閒置時觸發模型回應。結果套用與前景相同的大小上限與遮蔽（`server_tool.rs` 的 `limit`、`client.rs` 的 `redact_value`）。
- FR-406-05：`/tasks` 列出執行中的 MCP 背景項（`<server>/<tool>`、狀態、執行時間、id），可停止；停止時送 `notifications/cancelled`，不觸發模型回合。
- FR-406-06：既有時限照舊：`MCP_TOOL_TIMEOUT`／伺服器 `timeout`／閒置逾時在轉背景後繼續計時（自呼叫開始起算）。
- FR-406-10：Esc 只中斷目前回合（前景 MCP 呼叫照既有行為取消），不取消已轉背景的呼叫；閒置時按 Esc 對背景項沒有效果。
- FR-406-07：離開會話時取消背景中的 MCP 呼叫。`-p` 啟用轉背景時，等背景呼叫結束、通知處理完才結束行程。
- FR-406-08：elicitation 對話框開著時不轉背景；關閉後超過門檻才轉。
- FR-406-09：轉背景結果裡提到的停止方式必須是 ommd 實際提供的工具；見 OQ-1。

# 驗收條件

除特別註明，互動模式、`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS=3000`、假伺服器工具睡 12 秒。

- AC-406-01（FR-01、04）：約 3 秒時模型收到「已轉背景」結果；12 秒時收到 `completed` 通知與原結果；伺服器只收到一次 `tools/call`。
- AC-406-02（FR-02 對照）：同 01，只把門檻改 `0` → 不轉背景，`tool_result` 是原結果。
- AC-406-03（FR-02 對照）：同 01，只加 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` → 同 02。
- AC-406-04（FR-03、07）：`-p` 同條件 → 不轉背景；只加 `CLAUDE_AUTO_BACKGROUND_TASKS=1` → 轉背景，行程在通知處理後才結束。
- AC-406-05（FR-03）：子代理呼叫同一工具 → 子代理直接拿到原結果。
- AC-406-06（FR-05）：`/tasks` 可見該項；停止後伺服器收到 `notifications/cancelled`，沒有新的模型請求。對照：不停止 → 收到通知。
- AC-406-07（FR-06）：加 `MCP_TOOL_TIMEOUT=6000` → 通知為 `failed`、含 `timed out after 6s`，伺服器收到 `notifications/cancelled`。
- AC-406-08（FR-08，需 REQ-400 第 2 批）：工具先送 elicitation，使用者停 10 秒才回答 → 對話框期間不轉背景；回答後超過門檻才轉。
- AC-406-09（FR-04）：伺服器回 `isError: true` → 通知 `failed`，內容的設定值仍被遮蔽。
- AC-406-10（FR-10）：轉背景後、模型回合進行中按 Esc → 回合中斷，伺服器沒有收到 `notifications/cancelled`，完成後收到 `completed` 通知。對照：轉背景前按 Esc → 伺服器收到 `notifications/cancelled`。
- AC-406-11（FR-10）：轉背景後閒置時按 Esc 一次與兩次 → 背景項仍在 `/tasks`，完成後收到通知。

## `-p` 背景回合的輸出與 `--max-turns`（sa 2027-01-01，CC 2.1.358 實測；design.md 第 8 節第 3 項）

背景 MCP（`CLAUDE_AUTO_BACKGROUND_TASKS=1`）與背景 `Agent` 結果相同；不轉背景的對照為一筆 `result`、`num_turns: 2`。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-428/out/turns.txt`、`turns2.txt`（腳本 `turns.py`、`turns2.py`）。「回合」指使用者提示那一回合，以及之後每個由通知觸發的回合。

| 項目 | CC 實測 |
|---|---|
| `stream-json` | 每個回合各一組 `system/init`＋`result`；通知回合的 `result` 多 `origin: {"kind":"task-notification","producer":"session-task","runId":"…"}`，第一筆沒有 |
| `json` | 只輸出一個物件，是最後一個回合的 `result`（含 `origin`）；前面回合的結果不出現 |
| `text` | 各回合的文字都輸出 |
| `num_turns` | 每個回合各自計算，不累加 |
| `--max-turns N` | 每個回合各自有 N，通知回合重新起算。超過時該回合 `error_max_turns`、`num_turns: N+1`，不送下一個請求 |
| 第一回合用盡 | 不取消背景項；之後的通知回合照常執行，成功時結束碼 0 |
| 通知回合用盡 | 該筆 `error_max_turns`、結束碼 1；`stream-json` 保留前面成功的 `result`，`json` 只看得到這筆錯誤 |
| 通知在回合進行中到達 | 併入該回合，只有一筆 `result`，共用同一個 N；回合已因上限結束時另起通知回合 |
| 結束碼 | 依最後一個回合 |

- FR-406-11：`-p` 有背景回合時的輸出、`num_turns`、`--max-turns` 與結束碼照上表（`Agent` 背景與本項同一套）。
- **不相容改動（PM 2027-01-01，寫入 changelog）：** 背景 `Bash` 同樣適用（FR-406-13）。`-p` 啟動背景 `Bash` 命令時，命令結束後多執行一個模型回合（多一次請求與費用），`json` 改在全部結束後才輸出。
- AC-406-12（FR-406-11）：背景呼叫、主回合各 2 個請求 → `stream-json` 兩筆 `result`（各 `num_turns: 2`，第二筆有 `origin`），`json` 一個物件且為第二筆。對照：不轉背景 → 一筆、沒有 `origin`。
- AC-406-13（FR-406-11）：通知回合需要 3 個請求：`--max-turns 2` → 第二筆 `error_max_turns`、結束碼 1；只改成 `3` → 兩筆 success、結束碼 0。`--max-turns 1` 且第一回合超限、通知回合 1 個請求 → 結束碼 0。

未實測：`usage`、`duration_ms`、費用欄位是否跨回合累加；`--max-budget-usd` 在通知回合的行為。

## 通知與 `UserPromptSubmit`（sa 2027-01-01，CC 2.1.358；design.md 第 8 節第 6 項）

背景通知（MCP 與 `Agent`，`-p` 與互動都測）**會執行** `UserPromptSubmit` hook，`prompt` 是 `<task-notification>…` 全文；使用者輸入照常執行。對照：不轉背景時只有使用者輸入那一次。輸出：`sa-tmp/sa-428/out/turns3.txt`。

- FR-406-12：通知回合開始前照一般提示執行 `UserPromptSubmit`。
- AC-406-14（FR-406-12）：記錄型 hook，背景呼叫完成後有兩筆（使用者提示、`<task-notification>`）。對照：不轉背景 → 一筆。

未實測：hook 阻擋通知時的結果；通知併入進行中回合時是否執行。

## `-p` 回合遇到 API 錯誤時的背景項（sa 2027-01-01，CC 2.1.358；SA-420 design.md 第 8 節第 10 項；**PM 裁決 2027-01-01：照 CC，採用 FR-406-13**）

`CLAUDE_CODE_MAX_RETRIES=0`，假端點只在指定的那一次請求回 500／401。`Agent`、背景 MCP、背景 `Bash` 三種結果相同（401 與兩次錯誤只測 `Agent`）。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/p-apierr/out/`（`cc-2.1.358.txt`、`cc-2.1.358-exit.txt`）。

- **CC 不停止背景項，照常等它完成**，再以通知開始下一個回合；出錯的回合是一筆 `result`（`is_error: true`，`subtype` 仍為 `success`，`result` 為 `API Error: …`）。
- 通知回合出錯時，其他尚未完成的背景項也照等，之後的通知回合照常執行。
- 結束碼依**最後一個回合**：前面出錯、最後成功 → 0；最後出錯 → 1。`json` 只輸出最後一筆，前面的錯誤看不到。
- 對照：沒有背景項時第一個請求 500 → 立即結束、結束碼 1。
- FR-406-13：`-p` 的回合遇到 API 錯誤（`--max-turns` 以外亦同）不取消背景項；輸出與結束碼照上列（`Agent` 背景、背景 `Bash` 同一套）。
- AC-406-15（FR-406-13）：啟動背景項後讓第一回合的下一個請求回 500 → 背景項完成、通知回合執行、兩筆 `result`、結束碼 0。只改「通知回合的請求也回 500」→ 結束碼 1。對照：不啟動背景項、同樣 500 → 一筆 `result`、結束碼 1。
- 與 design.md 預設（第一回合或通知回合出錯時停止所有項目並結束）**不同**。
- 串流中途錯誤與連線錯誤見下節。

實測腳本與輸出：repo `docs/architecture/SA-420/p-apierr/`。

### 串流中途錯誤與連線錯誤（sa 2027-01-01，CC 2.1.358；`probe3.py`、`out/cc-2.1.358-stream.txt`）

主回合第 2 個請求失敗（背景項已啟動），`CLAUDE_CODE_MAX_RETRIES=0`、`CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK=1`。

| 失敗型態 | 無背景項 | 有背景 Agent／MCP／Bash |
|---|---|---|
| 串流中途斷線（`API Error: Connection to the API was lost…`） | rc 1 | 等背景項完成、再跑一回合；`result` 兩筆（錯誤、`T3`）；rc 0 |
| 回應前連線被切（`… Connection dropped (ECONNRESET)…`） | rc 1 | 同上 |
| 串流內 `error` 事件（`API Error: boom`） | rc 1 | 同上 |

- 與 HTTP 500／401 行為一致，FR-406-13 適用於所有回合級 API 錯誤，毋須依型態區分。
- 背景 Bash 案例確認指令跑完（標記檔存在）。
- 未測：會重試的情形、非串流 fallback、`--fallback-model`、連線被拒（主回合前即無法連線）。

# 與其他項目的關係

| 項目 | 關係 |
|---|---|
| SA-428（`Agent` 背景執行） | 同屬背景任務。兩者共用 `/tasks`、通知與停止機制；通用任務註冊（非行程型項目）先做者建立，另一項沿用。非硬前置。子代理呼叫不轉背景（FR-406-03），兩者沒有巢狀情形。 |
| SA-412／REQ-400 | FR-406-08 只在第 2 批（對話框）之後可驗；其餘 FR 不相依。 |
| REQ-400 AC-400-14 與 PM 重裁（逾時） | 重裁：明設逾時時對話框等待計入，未設定時不計入 ommd 的 600 秒預設；閒置與單一請求時限在對話框期間不觸發。轉背景不改變這些計時。 |
| REQ-319（MCP 逾時） | ommd 預設 600 秒，轉背景後最多再跑 8 分鐘；見 OQ-2。 |

# 待決事項

| OQ | 問題 | 預設做法 |
|---|---|---|
| OQ-1 | CC 的結果訊息要模型用 `TaskStop` 停止，ommd 沒有這個工具 | 本項新增 `TaskStop`（`task_id`），可停 MCP 背景項與背景命令。若 lead 不併入本項：訊息改寫 `The user can stop it from /tasks.`，並另立任務。 |
| OQ-2 | ommd 預設總時限 600 秒，遠短於 CC 約 28 小時，長工作轉背景後仍會在 10 分鐘失敗 | 把未設定時的預設改為 100000000 ms（照 CC；閒置逾時已另外擋住無回應的伺服器）。改動前確認閒置逾時對 stdio 已生效。 |
| OQ-3 | 前景被 Esc 中斷的既有行為是否影響已轉背景的呼叫 | Esc 只中斷目前回合，不取消背景項（照 Bash 背景命令）。已實測 CC 相同（FR-406-10）。 |

**PM 裁決（2026-12-31）：**
- OQ-1：新增 `TaskStop`。任務註冊、`/tasks`、通知與 `TaskStop` 和 SA-428 由同一份設計處理。
- OQ-2：未設定時的總時限改為 CC 的 100000000 ms，取代 REQ-319 OQ-7 的 10 分鐘。前提：stdio 閒置逾時（CC 30 分鐘）先生效或同一 PR 加入；現行閒置逾時只涵蓋 HTTP，只改總時限會讓無回應的 stdio 伺服器永久卡住。此改動後，REQ-400 重裁第 3 點的「600 秒預設不計入」例外不再需要，照 CC 計入。
- OQ-2 補充（2027-01-01）：100000000 ms 只用於 MCP 工具呼叫，其他 MCP 請求維持 10 分鐘。
- OQ-3：Esc 不取消背景項（CC 未實測，sa 補測）。
  - 2026-12-31 補測（sa，CC 2.1.358，`run4.py`、`probe4.py`）：與裁決一致，回合進行中與閒置皆不取消。

# 非範圍

MCP tasks 擴充（伺服器端任務、`McpTaskCheck`）、claude.ai connectors、Code Mode 的十分鐘等待。

# 變更紀錄

- 2026-12-31：初版（sa，CC 2.1.358 實測）。
- 2026-12-31：補測 Esc（OQ-3），新增 FR-406-10、AC-406-10、11（sa）。
- 2027-01-01：實測 `-p` 背景回合的 `result`／`num_turns`／`--max-turns`，新增 FR-406-11、AC-406-12、13（sa）。
- 2027-01-01：新增 FR-406-12、AC-406-14（通知執行 `UserPromptSubmit`）（sa）。
- 2027-01-01（PM）：未設 `--max-budget-usd` 時，通知觸發的回合沒有總量上限（照 CC），寫入使用說明。
- 2027-01-01：補 `-p` API 錯誤時背景項的 CC 實測（FR-406-13、AC-406-15）（sa）。
