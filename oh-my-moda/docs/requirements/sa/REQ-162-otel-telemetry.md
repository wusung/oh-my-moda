# 功能描述

為 ommd 引入 **OpenTelemetry（OTel）遙測匯出**：將 usage 指標（metrics）、日誌事件（events）、選配的分散式追蹤（traces beta）以標準 OTel 協定（OTLP gRPC/HTTP、Prometheus scrape、console）匯出至組織自有的觀測後端，讓團隊可在自家後端監控用量、成本、工具活動與合規事件。預設全關（未設 `CLAUDE_CODE_ENABLE_TELEMETRY=1` 不匯出任何資料）；所有內容型記錄（prompt 原文、工具參數、API body）預設關閉，須逐一明確開啟。對標 Claude Code monitoring-usage.md。

相容性聲明（OQ-3 裁決，2026-12-05）：事件命名空間照抄 `claude_code.*`，屬 drop-in 相容既有儀表板／alert／查詢之相容性設計；**ommd 非 Anthropic 出品，僅 wire-compatible，非冒名**。ommd 文件須明示此點。

背景：ommd 現無任何 OTel 相關程式碼（2026-12-05 實測：`crates/` 全域無 `opentelemetry`／`otel`／`telemetry` 命中；README 總表僅有 REQ-120（`assistant_response` 事件），且其「相依」明載「既有 OTel 匯出基礎設施（若 oh-my-moda 尚未具備，本 REQ 連同事件基礎設施一併排程）」——本 REQ 即該基礎設施。與 REQ-081（/usage 本地用量顯示）互補：REQ-081 是本地檢視，本 REQ 是對外匯出。與 REQ-114（Code Mode OTel 對應）相容：Code Mode 的 span／事件在本基礎上輸出。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/monitoring-usage.md （186,706 bytes，全文讀取）

> "Track Claude Code usage, costs, and tool activity across your organization by exporting telemetry data through OpenTelemetry (OTel). Claude Code exports metrics as time series data via the standard metrics protocol, events via the logs/events protocol, and optionally distributed traces via OpenTelemetry."

快速啟用（原文）：

```bash
export CLAUDE_CODE_ENABLE_TELEMETRY=1
export OTEL_METRICS_EXPORTER=otlp       # Options: otlp, prometheus, console, none
export OTEL_LOGS_EXPORTER=otlp          # Options: otlp, console, none
export OTEL_EXPORTER_OTLP_PROTOCOL=grpc
export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
export OTEL_EXPORTER_OTLP_HEADERS="Authorization=Bearer your-token"
export OTEL_METRIC_EXPORT_INTERVAL=10000  # 10 seconds (default: 60000ms)
export OTEL_LOGS_EXPORT_INTERVAL=5000     # 5 seconds (default: 5000ms)
```

managed settings 鎖定 OTLP 目的地（原文節錄）：

> "When you set an `OTEL_EXPORTER_OTLP_*` variable in managed settings, Claude Code removes conflicting developer-set variables at startup and logs a warning in the debug log. What it removes depends on which variable you set: **Endpoints**: when you set `OTEL_EXPORTER_OTLP_ENDPOINT`, Claude Code removes every developer-set per-signal endpoint. Developers can't point one signal at a different collector, so you don't need to also set the per-signal endpoint variables in managed settings."

內容記錄 gate 與預設（原文）：

> "`OTEL_LOG_USER_PROMPTS` | Enable logging of user prompt content (default: disabled) | `1` to enable"
> "`OTEL_LOG_TOOL_DETAILS` | Enable logging of tool parameters and input arguments in tool events and trace span attributes: Bash commands, MCP server and tool names, skill names, user-authored workflow names, and tool input. ... (default: disabled) | `1` to enable"
> "`OTEL_LOG_RAW_API_BODIES` | Emit the full Anthropic Messages API request and response JSON as `api_request_body` / `api_response_body` log events (default: disabled). Bodies can include the entire conversation history. Enabling this implies consent to everything `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_TOOL_DETAILS`, and `OTEL_LOG_TOOL_CONTENT` would reveal. | `1` … or `file:<dir>` for untruncated bodies on disk …"
> "Spans redact user prompt text, tool input details, and tool content by default. Set `OTEL_LOG_USER_PROMPTS=1`, `OTEL_LOG_TOOL_DETAILS=1`, and `OTEL_LOG_TOOL_CONTENT=1` to include them."

Prometheus 例外（原文）：

> "When `prometheus` is the only exporter listed in `OTEL_METRICS_EXPORTER`, Claude Code omits the `USD`, `tokens`, and `s` units from the exported metrics so the scrape stays valid Prometheus text format. Metric names don't change, and configurations that combine exporters, such as `otlp,prometheus`, keep the units."

mTLS（節標題原文）："### mTLS authentication — How you configure client certificates for the OTLP exporter depends on the OTLP protocol in use for that signal, set via `OTEL_EXPORTER_OTLP_PROTOCOL` or the per-signal override. The same configuration applies to metrics, logs, and traces."

# 現況（ommd，2026-12-05 實測）

- `grep -ri -E 'opentelemetry|otel|telemetry' crates/ --include='*.rs'` 無命中；無任何 OTel crate 依賴、無 exporter、無 telemetry env 讀取。
- README 總表無 OTel 遙測列（僅 REQ-120 的 `assistant_response` 單事件列，且該 REQ 自承依賴本基礎設施）。
- managed settings 基礎設施存在（`crates/oh-my-moda-config`，`$OMD_MANAGED_SETTINGS_FILE`／`/etc/oh-my-moda/managed-settings.json`，REQ-118 定義 fail-visible 語意）——可作本 REQ 的 org 鎖定載體。
- `/usage`（REQ-081）為本地用量檢視，非匯出；二者資料來源可共用（同一 session 用量累計點），但本 REQ 不依賴 REQ-081 落地。

# 使用者故事

作為平台/維運負責人，我希望 ommd 能把用量、成本、工具決策、API 錯誤等事件以 OTel 標準匯出到我們的 collector（OTLP），並由 managed settings 鎖定 exporter 端點（開發者無法繞過），內容預設不外洩（prompt/工具參數/API body 預設不記錄），讓我能做用量歸因、成本監控與合規稽核，而不必侵入 ommd 程式碼。

# 功能需求 (FR)

## A. 啟用與匯出器
- FR-162-01：`CLAUDE_CODE_ENABLE_TELEMETRY=1` 為總開關；未設或非 `1` 時不得建立任何 exporter、不得產生任何 export 流量、不得讀取其餘 OTEL_* 變數（零開銷、零外聯）。
- FR-162-02：`OTEL_METRICS_EXPORTER`（`otlp`|`prometheus`|`console`|`none`，逗號分隔多值）、`OTEL_LOGS_EXPORTER`（`otlp`|`console`|`none`）、`OTEL_TRACES_EXPORTER`（`otlp`|`console`|`none`，且須 `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1` 才啟用 traces；beta 語意）。`OTEL_EXPORTER_OTLP_PROTOCOL`（`grpc`|`http/protobuf`）、`OTEL_EXPORTER_OTLP_ENDPOINT`、per-signal 覆寫（`OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` 等）、`OTEL_EXPORTER_OTLP_HEADERS`。
- FR-162-03：`OTEL_METRIC_EXPORT_INTERVAL`（預設 60000ms）、`OTEL_LOGS_EXPORT_INTERVAL`（預設 5000ms）可調；console exporter 供除錯，輸出至 stderr。
- FR-162-04：Prometheus exporter 僅適用 metrics，內建 scrape endpoint（路徑照抄 CC，實作時對照文件）；僅列 `prometheus` 一個 exporter 時省略 `USD`／`tokens`／`s` 單位；與其他 exporter 併用時保留單位。
- FR-162-05：exporter 失敗（連線拒絕、逾時、5xx）不得阻斷或延遲對話流程；背景佇列有上限，溢出丟棄並計數（見 NFR-162-02）；debug 模式（`--debug`）記錄 `[3P telemetry]` 類錯誤。

## B. Metrics
- FR-162-06：實作下列 metrics（名稱照抄 CC）：`claude_code.session.count`、`claude_code.lines_of_code.count`、`claude_code.pull_request.count`、`claude_code.commit.count`、`claude_code.cost.usage`（USD）、`claude_code.token.usage`（tokens）、`claude_code.code_edit_tool.decision`、`claude_code.active_time.total`（秒）。各 metric 的 attributes 以實作當下官方文件為準（實作時附對照表於 PR）；所有 metric 含標準 resource/attributes（service.name、service.version、os、arch、terminal.type 等）。
- FR-162-07：token 與 cost 計算沿用 ommd 既有計量（若無，須於本 REQ 內建立最小計量點：每次 API response 的 usage 累計至 session，成本依 model 單價表換算）。**單價表為 ommd 內建、隨 ommd 版本發佈並更新**（不採外部設定檔：多一個失敗模式與供應鏈面）；文件須載明各價目生效日與來源。**managed settings 可覆寫單價表**（價目即一組 key/value；覆寫語意依 managed 優先，user 層可否覆寫依 managed 定值，與 FR-162-17/18 一致）。**單價為估算值，非帳務依據**，文件須載明此點。

## C. 事件（logs/events）
- FR-162-08：事件以 `claude_code.<name>` 命名，標準共通屬性：`event.name`、`event.timestamp`（ISO 8601）、`event.sequence`（per-process 遞增，用於排序）、session 識別屬性（對齊 CC 的 `session.id` 等，實作時對照文件）、repository 屬性（`vcs.*`，若偵測到 git repo）。至少實作：`user_prompt`、`assistant_response`（依 REQ-120 之 gate）、`tool_result`、`tool_decision`、`api_request`、`api_error`、`api_refusal`、`tool_result` 之 `tool_decision` 含 `tool_source`（`builtin`／`mcp`／`sdk_host_builtin_mcp`，closed set）。
- FR-162-09：事件共通規則：`api_request` 含 model、request/response token、cost、duration、request_id（可 join 至 tool_decision 之 `request_id`）；`api_error` 含錯誤類別與 HTTP 狀態；`tool_decision` 含 `decision`（`accept`|`reject`）、`source`（`config`|`user`|…，實作時對照文件）、`tool_use_id`。
- FR-162-10：sequence 為 per-process 單調遞增；同一 session 內事件順序可由 `event.sequence` 重建。

## D. 內容記錄 gate（預設全關）
- FR-162-11：預設（未設任何 gate）時，`user_prompt` 事件不含 prompt 原文；`tool_result`／`tool_decision` 不含 tool 參數與內容；span 不含 prompt/tool 內容；`api_request`／`api_response` 不含 body。
- FR-162-12：`OTEL_LOG_USER_PROMPTS=1` → 事件/span 含 user prompt 原文。
- FR-162-13：`OTEL_LOG_TOOL_DETAILS=1` → `tool_decision`／`tool_result` 含 `tool_parameters`（JSON 字串，含 Bash command、MCP server/tool 名、skill 名、第三方 plugin 名等）、`classifier_category`（auto mode 拒絕時）、skill／plugin 名以原名出現；未開啟時第三方 plugin 一律以 `third-party` 佔位、官方 marketplace plugin 名照常出現（照抄 CC 隱私預設）。
- FR-162-14：`OTEL_LOG_RAW_API_BODIES=1` → 額外發出 `api_request_body`／`api_response_body`（完整 Messages API 請求/回應 JSON）；`file:<dir>` 值 → body 寫入該目錄檔案而非 event（無截斷）。文件須明示：開啟即同意 `OTEL_LOG_USER_PROMPTS`＋`OTEL_LOG_TOOL_DETAILS`＋`OTEL_LOG_TOOL_CONTENT` 之全部洩漏範圍。
- FR-162-15：`OTEL_LOG_ASSISTANT_RESPONSES=1` → 依 REQ-120 發出 `assistant_response`（本 REQ 提供其 exporter；事件本體規格見 REQ-120）。
- FR-162-16：gate 開啟與否必須可從 `/status` 類介面或 `--version`-類診斷輸出查得（沿用 REQ-120-FR-07 語意），避免「以為沒記實際有記」。

## E. 組織層控制（managed settings）
- FR-162-17：managed settings 可設定 `OTEL_EXPORTER_OTLP_*`；ommd 啟動時移除開發者端（shell env／user／project／local settings 中）與 managed 衝突的 per-signal endpoint／protocol／credentials，並於 debug log 記錄移除警告（對齊 CC「managed settings lock the OTLP destination」；載體與優先序沿用 REQ-118 的 managed settings 機制）。
- FR-162-18：managed settings 設定 `OTEL_EXPORTER_OTLP_ENDPOINT` 後，開發者不得經 per-signal endpoint 變數繞過；per-signal 變數僅當 managed 未設總 endpoint 時生效。
- FR-162-19：telemetry 相關變數在 **repo 內 `.claude/settings.json`／`settings.local.json` 的 `env` 區塊不生效**（防 clone 之 repo 竄改上報目的地或偷偷關閉內容 gate 以外的行為）；僅自 managed settings、user settings、`--settings`、shell 環境取得。
- FR-162-20（**二期**）：`OTEL_LOG_MANAGED_SETTINGS=1`（僅 managed/user/`--settings`/shell env 可開；project/local settings 設定無效；server-managed 可直通）→ `managed_settings_resolved` 事件附 `managed_settings.settings`（redacted、≤ 8 KB，截斷時 `managed_settings.settings_truncated=true`）與 `managed_settings.resolved_sha256`（對 redaction 前 resolved settings 之 SHA-256）。二期理由：redaction 機制須先成熟（NFR-162-03 文件面），且不影響 metrics/logs 主幹價值。
- FR-162-21：`OTEL_RESOURCE_ATTRIBUTES`（`k=v,k=v`）注入 resource attributes（如 `team=…,env=prod`）；`otelHeadersHelper`（settings 中的 helper 指令）動態產生 OTLP headers（如短期 token）；helper 為唯一動態 headers 來源，且其輸出不得寫入 log。
- FR-162-22：mTLS：`OTEL_EXPORTER_OTLP_CERTIFICATE`／`OTEL_EXPORTER_OTLP_CLIENT_KEY`（及 per-signal 變體）依 protocol（grpc|http/protobuf）提供 client cert；同一 org 政策同時適用 metrics/logs/traces。

## F. Traces（beta）
- FR-162-23（**二期**）：`CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1`＋`OTEL_TRACES_EXPORTER` 時啟用 traces：root span `claude_code.interaction`，子 span `claude_code.llm_request`、`claude_code.tool`（再含 `blocked_on_user`、`execution`）。span 預設遮罩 prompt/tool input/content，需對應 gate 才含。二期理由：traces 於 CC 標明 beta；不影響 metrics/logs 主幹價值。
- FR-162-24（**二期**）：`TRACEPARENT` 環境變數於 trace 啟用時注入 Bash 工具／hooks／MCP server 子行程；ommd 於 `-p`／SDK 模式下接受 inbound `TRACEPARENT` 並續接 trace。非 trace 模式下子行程環境不得出現任何 `OTEL_*` 變數（FR-162-25）。

## G. 隔離與雜項
- FR-162-25：`OTEL_*` 環境變數（`TRACEPARENT` 除外）不傳入 Bash 子行程、hooks、MCP server；`TRACEPARENT` 僅在 trace 啟用時傳遞。
- FR-162-26：telemetry 完全不影響對話語意：開/關 telemetry 不改變模型請求內容（除 gate 明示的記錄行為）、不改變 permission 流程、不改變 exit code 語意。
- FR-162-27：`OTEL_LOG_USER_PROMPTS`／`OTEL_LOG_TOOL_DETAILS`／`OTEL_LOG_RAW_API_BODIES`／`OTEL_LOG_ASSISTANT_RESPONSES` 之開關狀態納入啟動時 debug log（不含值，僅 on/off）。

# 非功能需求 (NFR)

- NFR-162-01：未啟用 telemetry 時零額外記憶體/CPU 可測量開銷（no-op exporter）；不得背景執行緒空轉。
- NFR-162-02：exporter 為背景非同步；export 失敗/逾時丟棄批次並計數（可由 `--debug` 查），不得阻塞、延遲或中止對話；記憶體佇列有界（上限值於實作時定，建議 ≤ 2048 事件，滿即丟棄最舊）。
- NFR-162-03：隱私預設安全：所有內容 gate 預設關；文件（ommd docs）須有獨立章節載明各 gate 洩漏範圍與合規建議（含 `OTEL_LOG_RAW_API_BODIES`＝完整對話歷史外洩）。
- NFR-162-04：managed lock 語意可單測（衝突變數被移除＋警告發出）；project settings 之 telemetry env 被忽略之行為可單測。
- NFR-162-05：指標基數有界：metric 不得帶原始 prompt、路徑、命令字串等無界屬性；高基數鍵僅允許 `OTEL_LOG_*` 開啟後之事件屬性，不進 metrics。
- NFR-162-06：service.name 等 resource 預設值不得洩漏使用者名稱/主機名（`OTEL_RESOURCE_INCLUDE_HOST` 類開關明確預設關閉，若實作該開關）。

# 驗收條件（可測試）

- AC-162-01：未設 `CLAUDE_CODE_ENABLE_TELEMETRY` → 指向 mock OTLP collector 無任何請求；進程無 telemetry 背景執行緒。
- AC-162-02：設 `=1`＋`OTEL_METRICS_EXPORTER=console`＋`OTEL_LOGS_EXPORTER=console` → stderr 可見 session.count 等 metric 與 `claude_code.*` 事件。
- AC-162-03：OTLP gRPC 打 mock collector → 收到 metrics＋logs；metric/屬性含 `session.id`；`event.sequence` 在同 session 單調遞增。
- AC-162-04：`OTEL_METRICS_EXPORTER=prometheus` → scrape 端點可抓取；單獨 prometheus 時無 `USD`/`tokens`/`s` 單位；`otlp,prometheus` 併用時保留單位。
- AC-162-05：預設（無 gate）→ 捕獲之 `user_prompt` 無 prompt 原文；`tool_decision` 無 tool 參數；第三方 plugin 名顯示 `third-party`。
- AC-162-06：`OTEL_LOG_USER_PROMPTS=1` → prompt 原文出現；`OTEL_LOG_TOOL_DETAILS=1` → `tool_parameters` 含 Bash command；關閉後回復無內容。
- AC-162-07：`OTEL_LOG_RAW_API_BODIES=file:/tmp/x` → 目錄內產生完整 request/response JSON 檔；`=1` → `api_request_body` 事件含 body。
- AC-162-08：managed settings 設 `OTEL_EXPORTER_OTLP_ENDPOINT=https://A`、shell env 設 `...=https://B` → 流量至 A，debug log 有移除 B 之警告；per-signal endpoint 在 managed 設總 endpoint 時被忽略。
- AC-162-09：repo `.claude/settings.json` 之 `env.OTEL_EXPORTER_OTLP_ENDPOINT`/`OTEL_LOG_USER_PROMPTS` 被忽略（telemetry 不因此啟用、destination 不變）。
- AC-162-10：mock collector 不可達 → 對話正常完成（含工具呼叫），debug log 有 `[3P telemetry]` 類錯誤，無 crash/hang；佇列溢出時丟棄舊事件並計數。
- AC-162-11（**二期驗收**）：traces beta：`CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1`＋`OTEL_TRACES_EXPORTER=console` → 見 `claude_code.interaction`→`llm_request`／`tool` span 樹；預設 span 不含 prompt 內容；`OTEL_LOG_TOOL_DETAILS=1` 後 `tool` span 含 tool 名稱與參數。
- AC-162-12：trace 啟用時，Bash 子行程 env 含 `TRACEPARENT`；trace 未啟用時，Bash 子行程 env 不含任何 `OTEL_*`／`TRACEPARENT`。
- AC-162-13：`OTEL_RESOURCE_ATTRIBUTES=team=a,env=prod` → 匯出資料 resource 含 `team=a,env=prod`。
- AC-162-14：`otelHeadersHelper`（echo 一個 bearer）→ OTLP 請求帶出該 header；helper 輸出不出現在任何 log。
- AC-162-15（**二期驗收**）：`OTEL_LOG_MANAGED_SETTINGS=1` → `managed_settings_resolved` 事件含 `managed_settings.settings`（redacted）與 `resolved_sha256`；project `.claude/settings.json` 設此變數無效。
- AC-162-16：`OTEL_LOG_RAW_API_BODIES=1` 開啟時，`/status`（或等價診斷輸出）顯示 response-logging 已開啟；關閉時顯示未開啟（承 REQ-120-FR-07）。

# 裁決紀錄（2026-12-05，PM 裁決 SA-162；handoff/SA-162-pm-ruling.md）

- OQ-1（里程碑）：**納入產品線，M3（觀測性批次）**；不依賴 moda 端點；與 REQ-120 同批排程、分開驗收；不早於 REQ-120 之 exporter 介面定案。不另設 Gate 1。Priority=Medium（backlog SA-162 已登錄，commit 6350130）。
- OQ-2（一期範圍）：**一期＝FR-162-01～19、25～27**（metrics＋logs＋managed lock＋repo-env 豁免＋TRACEPARENT／環境隔離＋診斷面）。**二期＝FR-162-23/24（traces-beta）與 FR-162-20（`OTEL_LOG_MANAGED_SETTINGS`／`managed_settings_resolved`）**。AC-162-11（traces）、AC-162-15（managed_settings_resolved）對應標註二期驗收；其餘 AC 一期驗收。理由：traces 於 CC 標明 beta；FR-162-20 會把 resolved managed settings（含可能的業務機敏值）寫入 telemetry，須等 redaction 機制（NFR-162-03）先成熟；兩者皆不影響 metrics/logs 主幹價值。
- OQ-3（事件命名空間）：**照抄 `claude_code.*`**（drop-in 相容既有 CC 儀表板／alert／查詢）。文件須明示：ommd 非 Anthropic 出品、僅 wire-compatible；屬相容性設計，非冒名。（本 REQ 正文已含此聲明）
- OQ-4（service.name）：**預設 `ommd`**，可由 `OTEL_SERVICE_NAME` 覆寫。NFR-162-06 不變（預設不含使用者名／主機名）。
- OQ-5（cost 單價表）：**內建單價表＋managed settings 可覆寫**（不走外部設定檔）。理由：外部檔＝多一個失敗與供應鏈面；managed settings 覆寫已涵蓋組織客製（價目表即一組 key/value）。單價表須版本化、隨 ommd 版本更新、文件載明生效日與來源；覆寫語意照 OQ-6（managed 優先、user 層可否覆寫依 managed 定值）。FR-162-07 已依此細化；**單價為估算、非帳務依據**，文件須載明。
- OQ-6（managed lock 嚴格度）：**照抄 CC：移除衝突變數＋debug log 警告**，不拒絕啟動。與 REQ-118 fail-visible 語意一致；拒絕啟動會把組織設定錯誤變成全員斷線，爆炸半徑過大。FR-162-17／18 照案、AC-162-08 照驗。
- OQ-7（與 REQ-120 關係）：**分開驗收、同批排程**。REQ-120（SA-129）保持獨立 REQ 與獨立驗收（assistant_response 事件本體規格、FR-07 gate 顯示）；REQ-162 提供 exporter 基礎，REQ-162 完成後 SA-129 方可實作驗收。SA-129 現行 Pending 狀態不動，其 backlog 依賴備註由 Lead 排程時對齊（SA-162 落地前 SA-129 不得標 In Progress）。

# 依賴

- REQ-120（assistant_response 事件，SA-129）— 同批排程、分開驗收；本 REQ 提供 exporter 基礎，本 REQ 完成後 SA-129 方可實作驗收；SA-129 現行 Pending 不動，SA-162 落地前不得標 In Progress（由 Lead 排程協調）。
- REQ-118（managed settings fail-visible）— FR-162-17/20 之載體與警告語意依據（Done）。
- REQ-011（settings 系統）— managed/user/local/command-line 優先序沿用（Done）；FR-162-19 使 telemetry 變數對 repo 內 settings env 免疫。
- REQ-081（/usage）— 可共用 session 用量累計點；非 blocking；實作時由 Lead 裁量是否合併資料源。
- REQ-114（Code Mode）— FR-114-11 之 OTel 對應屬本 REQ 事件面之下游 consumer，本 REQ 落地後方可接線。
- 與 REQ-140／REQ-158／REQ-160／REQ-161 正交，無耦合。
- 實作載體（opentelemetry Rust SDK vs 直接 OTLP/HTTP 客戶端 vs 內嵌 tonic）歸 Lead 技術裁決，不在本 REQ 範圍；選型須滿足 NFR-162-01（未啟用零開銷）與 NFR-162-02（exporter 失敗不阻斷對話）。

# 里程碑

**M3（觀測性批次）**；與 REQ-120（SA-129）同批排程、分開驗收。無 Gate 1（不依賴 moda 端點；匯出的資料不經 Anthropic）。Priority=Medium（backlog SA-162，PM 2026-12-05 登錄，commit 6350130）。派工前置：(1) SA 依裁決修訂 REQ-162 合入 main（本次完成）；(2) Lead 排程 SA-162 於 M3 觀測性批次、裁決實作載體選型（SDK vs 直連）與佇列上限（NFR-162-02 建議 ≤ 2048）、對齊 SA-129 與 SA-162 之依賴順序（SA-162 先行或同批）。未滿足 (1)(2) 前不得派工。一期範圍＝FR-162-01～19、25～27；二期＝FR-162-23/24、FR-162-20。
