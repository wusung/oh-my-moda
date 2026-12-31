# 功能描述
非互動模式 (-p / --print) 選項允許 Claude Code 在不進入互動模式的情況下運行，適合用於腳本、管道和自動化場景。此模式會直接印出回應並退出。本版（2026-12-05 Redo）依 PM 裁決（PARITY-pm-followup §1.5、§2#1）修訂：`-p/--print` 對齊 Claude Code 布林語意、新增 `--output-format text|json|stream-json` 完整規格（含 stream-json 逐事件 JSONL 與 `--include-partial-messages`）、AC 重寫為可測試、並附與已部署 `--print <值>` 語意的遷移策略。

# Claude Code 行為（來源）
- `-p, --print`：布林旗標，搭配位置參數 prompt，非互動印出回應後退出；`--output-format text|json|stream-json` 選擇輸出格式；`--include-partial-messages` 僅於 stream-json 下有效，輸出逐 token 增量事件。【來源: claude --help；PARITY-claude-code.md §10】

實測（2026-12-05，ommd 0.1.0，deployed `3c27af4`）：
- `ommd --print "請只回答數字：1+1=?"` → 輸出 `2`、exit 0（**`--print` 為必帶值旗標**，與 CC 布林語意不同）。
- `ommd --output-format json --print "hi"` → `error: unexpected argument '--output-format' found`、exit 2。
- `ommd -p "hi"` → `error: unexpected argument '-p' found`、exit 2（`-p` 不存在）。
- 結論：ommd 現行無任何 Output-format 能力、無布林 `-p`；與 AC-012-03（舊）及 FR-012-03 不符。

補充脈絡（不改寫來源語意）：
- 來源未載明 stream-json 各事件的完整欄位集；本 REQ 依 CC 公開行為定義骨架，欄位級校準列為開放問題（實作時以 `claude -p --output-format stream-json` 擷取樣本校驗）。
- `--json-schema`、`--input-format stream-json` 為獨立缺口（PARITY §10），不在本 REQ 範圍。

# 使用者故事
作為一個需要在自動化腳本、CI/CD 流程或管道操作中使用 Claude Code 的開發者，我想要能夠讓 Claude Code 在非互動模式下運行，這樣我就可以將其整合到自動化工作流程中，而不需要手動干預。此外，我想要能夠指定輸出格式（如 JSON、純文字等）以便於後續處理。

# 功能需求 (FR)
FR-012-01: 系統必須接受 `-p` 或 `--print`（布林旗標，**不帶值**）加上位置參數 prompt 來啟用非互動模式；例：`ommd -p "問題"`。旗標不得吞掉位置參數。
FR-012-02: 在非互動模式下，系統必須印出回應並立即退出，不進入互動提示。
FR-012-03: 系統必須接受 `--output-format <text|json|stream-json>`（預設 `text`），產生下列對應輸出：
  - `text`：僅印出最終助手訊息本文（純文字，無外殼、無 JSON 包裝），等同現行 `--print` 的 stdout 形態。
  - `json`：單一 JSON 物件（非 JSONL），至少含 `result`（最終文字）、`session_id`、`is_error`、`subtype`、`num_turns`、`duration_ms`、`total_cost_usd`、`usage`（含 `input_tokens`／`output_tokens`）；`jq -e .` 必須可解析。
  - `stream-json`：JSONL（每行一個 JSON 物件），事件序列規格見「stream-json 事件規格」節。
FR-012-04: 在非互動模式下，系統必須跳過工作區信任對話及一切需要 stdin 的互動提示；stdin 不可用時不得阻塞（見 AC-012-03）。
FR-012-05: 非互動模式必須可被子程序／hook 偵測（注入環境變數 `OMD_NONINTERACTIVE=1`），以便 hook 與腳本分支處理。
FR-012-06: `--include-partial-messages`：僅與 `--output-format stream-json` 併用有效；啟用時於完整訊息事件之外，額外輸出 `stream_event` 事件（內含原始 API 串流事件，含 `content_block_delta` 的 `text_delta` 增量文字）。與 `text` 或 `json` 併用時，系統必須以 exit 2 並於 stderr 輸出明確錯誤（如 `--include-partial-messages requires --output-format stream-json`），不得靜默忽略。
FR-012-07（2026-12-20 修訂，PM 裁決 REQ-031 OQ-2）: `stream-json` 的事件序列以「輪」為單位，每輪為：`system`（`subtype: init`）→ 零或多個 `assistant`／`user`／`stream_event`／`tool_progress`／`system`（`subtype: api_retry`）→ `result`。
  - 每輪第一行仍為 `system/init`；`system/api_retry` 只會出現在 init 之後、該輪 `result` 之前（2026-12-22 新增，REQ-168 FR-168-29，D-110）。因此 `type: system` 不等於 init，消費端須看 `subtype`。
  - text 輸入（位置參數或 stdin）只有一輪：恰好一個 `system/init` 與一個 `result`，`result` 為最後一行。
  - `--input-format stream-json` 時，每則使用者訊息一輪（對標 CC 實測，REQ-031 I7）。
  - 最後一輪的 `result` 之後不得再有任何輸出行。
FR-012-08: 消費者容錯：消費端須容忍未知 `type` 與未知欄位（向前相容）；但生產端不得省略本 REQ 規定的必備欄位。
FR-012-09（2026-12-20 修訂，PM 裁決 REQ-031 OQ-3a）: 錯誤路徑：`--output-format` 值非法 → stderr 列出合法值（`text`、`json`、`stream-json`）並 **exit 1**（對標 CC 2.1.353：`error: option '--output-format <format>' argument 'yaml' is invalid. Allowed choices are text, json, stream-json.`）；推理/工具錯誤 → `result.subtype` 為對應錯誤子型別、`is_error=true` 且 exit code 非 0；成功 → exit 0。**例外（PM 2027-01-01，D-390，照 CC）：** API 錯誤（含空回應、回應無法解析、輸出上限）的 `subtype` 是 `success`、`is_error=true`。`/code-review` 與 prompt 過長維持現行 subtype（已知差異）。
FR-012-10（2026-12-20 新增，PM 裁決 REQ-031 OQ-3b）: `-p --output-format stream-json` 須搭配 `--verbose`（對標 CC：`Error: When using --print, --output-format=stream-json requires --verbose`，exit 1）。
  - 過渡一版：未加 `--verbose` 時照常輸出，stderr 印一行 deprecation 說明下一版起須加 `--verbose`。
  - 下一個 minor：改為上述錯誤並 exit 1。
FR-012-10: 退役語意（見「遷移與相容」）：`--print <value>` 之帶值形式不得靜默改變語意；依 PM 裁決走方案 A（deprecated alias）或方案 B（hard error）。

FR-012-11（2026-12-22 新增，D-111）: `stream-json` 必須送出 `tool_progress` 事件，分為心跳與 subagent 進度兩種。
  - 依據：[官方] https://code.claude.com/docs/en/agent-sdk/typescript 「SDKToolProgressMessage」；[實測] CC 2.1.355 `-p --output-format stream-json --verbose`。實測不需其他旗標，加 `--include-partial-messages` 也相同；https://code.claude.com/docs/en/headless 未提到此事件。
  - 共同欄位：`type:"tool_progress"`、`tool_use_id`（字串）、`tool_name`（字串，與該次 `tool_use` 的 `name` 相同）、`parent_tool_use_id`（字串或 null）、`elapsed_time_seconds`（數字）、`uuid`、`session_id`。官方另有選用欄位 `task_id`，用途未載明，ommd 不送。
  - **心跳**：主對話的工具每執行滿 30 秒送一則，`heartbeat:true`；工具結束後停止，未滿 30 秒的工具不送。
    - 前景 `Agent` 工具同樣送心跳；subagent 內部的工具不送。
    - 多個工具同時執行時各自計時、各自送出。
    - `tool_use_id` 為 `<工具呼叫 id>-heartbeat-<n>`（n 從 0 起），`parent_tool_use_id` 為工具呼叫 id（實測；官方未載明格式）。
  - **subagent 重試**：subagent 每次因 API 錯誤等待重試前送一則，不含 `heartbeat`，`tool_name` 為 `Agent`，並含：
    - `subagent_type`：subagent 類型名稱。
    - `subagent_retry`：`agent_id`（字串）、`attempt`（從 1 起）、`max_retries`、`retry_delay_ms`、`error_status`（數字或 null）、`error_category`（字串）。
    - `attempt`、`max_retries`、`retry_delay_ms`、`error_status` 的算法，以及 `error_category` 的對應，與 REQ-168 FR-168-29 相同（`error_category` 對應該條的 `error`）。
    - `parent_tool_use_id` 為該 `Agent` 工具呼叫 id，每個 subagent 不同；`tool_use_id` 為 `agent_<助手訊息 id>`，同一助手訊息平行啟動的 subagent 共用（共用為官方行為，格式為實測）。
  - **重試結束**：該 subagent 恢復後送一則同 `parent_tool_use_id`、不含 `subagent_retry` 與 `heartbeat` 的 `tool_progress`，供消費端清除重試提示（實測；官方載明消費端以此判斷）。重試用盡時不送，由該工具的結果結束。
  - 事件只在該輪 `system/init` 之後、`result` 之前送出，最後一個 `result` 之後不得再送。背景 subagent 是否送出，官方未載明；ommd 比照前景處理並遵守本項（ommd 自訂）。
  - `text` 與 `json` 輸出不變。
  - 事件不得含 prompt、工具輸入、憑證或端點回應本文。實測 CC 心跳另有 `description`（取自工具輸入）與 `written_at`，官方型別未列，ommd 不送（ommd 自訂）。
  - 長時間 hook 的心跳（`tool_use_id` 以 `hook-` 開頭）不在 D-111 範圍，見 REQ-129 FR-129-07～10（SA-138）。

# stream-json 事件規格
每行一個 JSON 物件（UTF-8、`\n` 終結）。必備事件與欄位：

| type | 時機 | 必備欄位 | 說明 |
|---|---|---|---|
| `system` | 首行 | `subtype:"init"`、`session_id` | 會話建立；`model`、`cwd`、`tools` 建議提供 |
| `system`（重試） | 主對話請求每次重試等待前（D-110 實作後） | `subtype:"api_retry"`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error`、`uuid`、`session_id` | 選用 `no_response`、`usage_limit`；欄位定義以 REQ-168 FR-168-29 為準；text／json 輸出不含此事件 |
| `assistant` | 每個完整助手訊息 | `message`（含 `role:"assistant"`、`content[]`、`model`、`usage`）、`session_id` | `content[]` 元素型別至少含 `text`；tool_use 時為 `{type:"tool_use", id, name, input}` |
| `user` | tool_result 回灌 | `message`（含 `role:"user"`、`content[]`，元素 `{type:"tool_result", tool_use_id, content, is_error?}`）、`session_id` | 與前一個 tool_use 以 `tool_use_id` 配對 |
| `stream_event` | 僅 `--include-partial-messages` | `event`（原始 API 事件） | `event.type` 至少含 `message_start`、`content_block_start`、`content_block_delta`、`content_block_stop`、`message_delta`、`message_stop`；文字增量位於 `event.delta.text`（`delta.type="text_delta"`） |
| `tool_progress` | 主對話工具每執行滿 30 秒；subagent 每次重試等待前與恢復後（D-111 實作後） | `tool_use_id`、`tool_name`、`parent_tool_use_id`、`elapsed_time_seconds`、`uuid`、`session_id` | 心跳含 `heartbeat:true`；重試含 `subagent_type`、`subagent_retry`；定義見 FR-012-11；text／json 輸出不含此事件 |
| `result` | 最終行（唯一） | `subtype`、`is_error`、`num_turns`、`duration_ms`、`total_cost_usd`、`usage`、`result`、`session_id` | `subtype` ∈ `success` 或錯誤子型別；消費者以此判斷成敗 |

順序與不變量（2026-12-20 修訂；2026-12-22 加入 api_retry、tool_progress）：每輪 `system/init → (assistant|user|stream_event|tool_progress|system/api_retry)* → result`；text 輸入恰好一輪（一個 `result`），stream-json 輸入每則使用者訊息一輪；最後的 `result` 為最後一行；exit code 與 `result.is_error` 一致（false→0）。

消費者須容忍未知 type／未知欄位；生產端不得省略上述必備欄位；`stream_event` 不保證與 `assistant` 的一一對應（串流為原始事件，assistant 為彙總）。

Mock 可測性：上述規格全部可用本地 mock HTTP 服務（固定回應 SSE/JSONL）驗證，不需真實模型；AC-012-09 即據此設計。

# --include-partial-messages
- 僅 stream-json 有效（見 FR-012-06）。
- 啟用後，`content_block_delta` 事件以 `stream_event` 包裝逐段輸出 `text_delta`，順序與 API 串流一致；最終仍有 `assistant` 完整訊息與 `result` 事件。
- 範例（節錄）：
  `{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"2"}}}`

# 遷移與相容（BOOT-2 現狀）
現況：`--print <value>` 為帶值旗標（已部署；BOOT-1/BOOT-2 驗收腳本依賴），`-p` 不存在，`--output-format` 不存在。本 REDO 不得靜默改變已部署語意。三個方案（PM 裁決）：
- **方案 A（建議）**：新增布林 `-p/--print`＋位置參數；`--print <value>` 保留為 deprecated alias（stderr 印警告 `--print with a value is deprecated; use 'ommd -p "..."'`），於下一個 minor 版本移除；`--help` 與文件同步更新。
- **方案 B**：breaking change，`-p/--print` 一律布林；`--print <value>` 直接 exit 2。對齊最徹底，但既有腳本全數需改。
- **方案 C（moda 平台例外）**：維持 `--print <value>`、永不引入布林 `-p`。違反「以 Claude Code 為準」產品原則，**須 PM 明文核准**；本 REQ 不預設採用。

未經 PM 裁決前，實作不得變更 `--print` 現行語意；BOOT-2 已部署行為不受本 REQ 影響。AC-012-01～09 以方案 A 撰寫；若 PM 選 B，僅 AC-012-08 改為 exit 2 語意；若 PM 選 C，本 REQ 退回重寫並需 PM 核准紀錄。

# 非功能需求
NFR-012-01: 非互動模式的啟動不應該顯著增加延遲
NFR-012-02: 系統應該提供清晰的文檔說明非互動模式的具體行為和限制
NFR-012-03: 非互動模式應該適當處理管道和重定向的情況（stdout=payload、stderr=診斷，不得混寫）
NFR-012-04: 系統應該在非互動模式下保持與互動模式相同的核心功能（除了互動方面）
NFR-012-05: stream-json 輸出必須是合法 JSONL（每行可獨立解析），行間不得有非 JSON 輸出混入 stdout
NFR-012-06: `--output-format json` 的輸出必須是單一 JSON 物件（可整段 `JSON.parse`），不得混入日誌行

# 驗收條件（可測試）
AC-012-01: `ommd -p "hello"` 印出回應並退出、無互動提示；`ommd -p --verbose "hello"` 旗標不吞位置參數（視實際旗標集而定，核心：旗標與位置參數可任意交錯）。
AC-012-02: `ommd -p --output-format json "1+1=?"` → stdout 為單一 JSON 物件；`… | jq -e '.result and .session_id and .usage'` 通過；`is_error=false`；exit 0。
AC-012-03: 在無 TTY（`</dev/null`）且未設定任何互動環境時執行 `ommd -p "hi"`，5 秒內退出、無信任/權限互動提示（以 pty 與非 pty 兩種方式驗證 data 流不含提示字串）；原「跳過工作區信任對話」條款併入本條。
AC-012-04: hooks/腳本可由環境偵測非互動模式（`OMD_NONINTERACTIVE=1` 存在）；名稱已定案（2026-12-05 PM 回補裁決，見 handoff/SA-165-ruling-ack-reply.md §REQ-012：與實作及 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 前綴一致）。
AC-012-05: `ommd --help` 正常印出幫助並 exit 0（非互動情境下不卡住）。
AC-012-06: `ommd -p --output-format stream-json "hi"` → 每行可被 `jq -c .` 解析；首行 `type=system,subtype=init`；末行 `type=result` 且為唯一 result；全部行序列符合「system/init → (assistant|user|stream_event|tool_progress|system/api_retry)* → result」；沒有發生重試時不得出現 `api_retry`；沒有工具執行、也沒有長時間 hook（REQ-129）時不得出現 `tool_progress`。
AC-012-07: `ommd -p --output-format stream-json --include-partial-messages "hi"` → 出現至少一個 `stream_event` 且其 `event.type` 為 `content_block_delta`、`event.delta.type` 為 `text_delta`；與 `--output-format text --include-partial-messages` 併用 → exit 2 且 stderr 含 `--include-partial-messages requires --output-format stream-json`。
AC-012-08: 遷移期（方案 A）：`ommd --print "q"` 仍可用（行為同 `ommd -p "q"`），stderr 印出 deprecated 警告；`ommd --help` 顯示布林 `-p/--print` 與位置參數語法。若 PM 裁決方案 B：`--print "q"` → exit 2 且 stderr 指引改用 `-p`。
AC-012-09: Mock 端點測試（不依賴真實模型）：以本地 mock HTTP server 固定回應 SSE 串流，驗證 `ommd -p --output-format stream-json` 產生符合「stream-json 事件規格」的序列（init→assistant→result；啟用 partial 時含 stream_event）；欄位缺漏或順序錯誤即 FAIL。
AC-012-10（2026-12-20 修訂）: `--output-format yaml`（非法值）→ stderr 列出合法值、exit 1。
AC-012-11（2026-12-20 新增）: `ommd -p go --output-format stream-json`（不加 `--verbose`）：
  - 過渡版：照常輸出 stream-json，stderr 一行 deprecation，含 `--verbose`，exit code 與加 `--verbose` 時相同；
  - 下一個 minor：stdout 無輸出，stderr 為 `Error: When using --print, --output-format=stream-json requires --verbose`，exit 1。
  - `ommd -p go --output-format stream-json --verbose` 兩版都正常。
AC-012-12（2026-12-20 新增）: `--input-format stream-json` 下送兩則使用者訊息 → stdout 有兩個 `result`，各在其輪的 `system/init` 之後（對應 FR-012-07）。
AC-012-13（2026-12-22 新增，D-110）: mock 端點首次回 503、第二次成功，`ommd -p --output-format stream-json --verbose "hi"` → 首行仍為 `system/init`，`system/api_retry` 在其後，末行為唯一的 `result`；事件內容依 REQ-168 AC-168-42。
AC-012-14（2026-12-22 新增，D-111）: mock 端點要求執行一個 65 秒的 Bash 命令，stream-json 輸出 → 恰有兩則 `tool_progress`，皆為 `heartbeat:true`，`elapsed_time_seconds` 約 30 與 60（容差 2 秒），`parent_tool_use_id` 等於該 `tool_use` 的 id，`tool_use_id` 以 `-heartbeat-0`、`-heartbeat-1` 結尾；都在該工具的 `tool_result` 之前。實作須提供測試用的間隔覆寫，讓自動測試不必等 65 秒。
AC-012-15（D-111）: 工具在 30 秒內結束 → 沒有 `tool_progress`。前景 subagent 內執行 35 秒的 Bash → 只有 `tool_name` 為 `Agent` 的心跳，沒有該 Bash 的心跳。
AC-012-16（D-111）: subagent 的請求連續兩次回 529、第三次成功 → 依序三則非心跳 `tool_progress`：`attempt` 為 1、2，`error_status` 為 529、`error_category` 為 `overloaded`；第三則不含 `subagent_retry`。三則的 `parent_tool_use_id` 都等於該 `Agent` 呼叫的 id；輸出沒有 `system/api_retry`。改回 429、500、連線中斷 → `error_category` 為 `rate_limit`、`server_error`、`unknown`，連線中斷的 `error_status` 為 null。
AC-012-17（D-111）: 兩個平行 subagent 各重試一次 → 兩則重試事件的 `parent_tool_use_id` 不同，`agent_id` 不同。
AC-012-18（D-111）: 以 AC-012-14、AC-012-16 的情境改用 `text` 與 `json` → stdout 與實作前相同，不含 `tool_progress`。stream-json 的 `tool_progress` 事件不含測試用的 prompt、工具命令、假金鑰與端點錯誤訊息字串。

# 相依
- 輸出格式處理系統（文字/JSON/JSONL 序列化）
- 進程生命週期管理（印出後退出、exit code 語意）
- 標準輸出/錯誤處理（stdout=payload、stderr=診斷）
- 提示詞渲染系統（非互動下抑制互動提示）
- REQ-010-session-resume.md（session_id 欄位來源）
- REQ-168-unattended-retry-watchdog.md（FR-168-29：`system/api_retry` 事件欄位與時機；FR-012-11 的 `subagent_retry` 沿用其算法與錯誤對應）
- BOOT-1 補充（位置參數 prompt 已部署，f1a447a）、BOOT-2（工具迴圈，驗收範圍不變）

# 建議里程碑
M0 - 基礎運行模式；Redo 後的遷移（方案 A）建議隨下一個 minor 部署，與 BOOT 系列解耦。

# 已知限制（SA-012，2026-12-05 PM 回補）
以下為 SA-012 已知、已確認的限制，定位為**已知限制、非驗收阻塞**：
- `total_cost_usd` 恆為 `0.0`（計費資料來源未落地）。
- `cache_*_input_tokens` 恆為 `0`（cache token 計數未落地）。
- `duration_api_ms == duration_ms`（API 耗時與總耗時未區分）。
計費／計數來源待 REQ-120／OTel 落地後修正；在此之前 `--output-format json`／`stream-json` 之上述欄位不可用於計費或用量對帳。驗收以 `OMD_NONINTERACTIVE` 實測為準；本節不影響 SA-012 驗收。

# 開放問題
- 遷移方案 A／B／C 由 PM 裁決（本 REQ 建議 A）。
- json 單一物件的確切欄位集需以 `claude -p --output-format json` 實測樣本校準（尤其 `total_cost_usd`、`num_turns`、`usage` 子欄位）。
- stream-json 是否需 `--replay-user-messages` 之類的對稱旗標；`--include-hook-events` 屬 REQ-040 範圍，不在此。
- `--json-schema`（結構化輸出驗證）與 `--input-format stream-json`：獨立缺口，另立 REQ。
- ~~`OMMD_NONINTERACTIVE` 環境變數名稱~~（已結案：`OMD_NONINTERACTIVE`，2026-12-05 PM 回補裁決，見 handoff/SA-165-ruling-ack-reply.md §REQ-012）。
- 方案 A 的 deprecated 移除時點（下一個 minor？或兩個 minor？）。
- 錯誤 subtype 列舉（`error_max_turns` 等）對 ommd 的對映。

---
2026-12-05 SA-012 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）
2026-12-05 REQ-012 回補（PM 裁決 SA-165-ruling-ack-reply §REQ-012；BOOT-PROBE bcda9a3 裁決 §4）：`OMMD_NONINTERACTIVE` 回補為 `OMD_NONINTERACTIVE`（FR-012-05、AC-012-04、開放問題命名題）；新增「已知限制」節（total_cost_usd 恆 0.0、cache_*_input_tokens 恆 0、duration_api_ms == duration_ms；計費／計數來源待 REQ-120／OTel 落地；定位為已知限制、非驗收阻塞）；驗收以 `OMD_NONINTERACTIVE` 實測為準，本回補不影響 SA-012 驗收。
2026-12-20 修訂（SA，PM 裁決 REQ-031 OQ-2／OQ-3，backlog d5db65cdf）：FR-012-07 與不變量改為每輪 init→…→result（stream-json 輸入每則訊息一輪）；FR-012-09／AC-012-10 非法 `--output-format` 改 exit 1；新增 FR-012-10（stream-json 須 `--verbose`，過渡一版）、AC-012-11／12。依據 CC 2.1.353 實測。
2026-12-22 修訂（SA，PM 裁決 REQ-168 OQ-8，D-110）：FR-012-07、事件表、不變量與 AC-012-06 加入 `system/api_retry`；新增 AC-012-13。首行仍為 `system/init`。依據 https://code.claude.com/docs/en/headless （2026-12-22 讀取）。
2026-12-22 修訂（SA，D-111）：新增 FR-012-11（`tool_progress`）與 AC-012-14～18；FR-012-07、事件表、不變量與 AC-012-06 加入 `tool_progress`。依據官方 Agent SDK 文件與 CC 2.1.355 實測。
2026-12-22 修訂（SA，SA-138）：FR-012-11 的 hook 心跳改指 REQ-129；AC-012-06 補「也沒有長時間 hook」以免與 REQ-129 衝突。FR-012-11 其餘內容與 AC-012-14～18 未變更。
