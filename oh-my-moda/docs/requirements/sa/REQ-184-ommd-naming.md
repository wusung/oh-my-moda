# 功能說明

使用者（2026-12-05 原話）：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」。

本 REQ 規格化：ommd 中所有以 `ANTHROPIC_`／`anthropic`／`.claude` 命名的**使用者可見設定介面**（環境變數、設定檔路徑與鍵、錯誤訊息、文件）改為 ommd 自有命名。此為使用者直接指示的 **moda 平台例外**（產品原則「對標 Claude Code、不一致以 CC 為目標」之例外，依 AGENTS.md「產品原則」須記錄理由並經 PM 核准）：ommd 為 moda 平台專用 CLI，端點、金鑰、模型皆由 moda 提供，沿用 Anthropic 命名會誤導使用者以為連的是 Anthropic 官方服務，且與 moda 自有命名（`OMD_*`／`ommd.json`／`MODA_API_KEY`）混雜。

現況盤點（2026-12-05，`rg` 實測，`crates/`）：

環境變數（非測試碼實際讀取處）：
- `ANTHROPIC_BASE_URL`（24 處含測試；實讀：`settings.rs` `env_or_claude` → `model.endpoint`）
- `ANTHROPIC_AUTH_TOKEN`（24 處；`settings.rs` → `model.api_key` 第一優先；`anthropic.rs:293` fallback）
- `ANTHROPIC_API_KEY`（23 處；`settings.rs` → `model.api_key` 第二優先；`anthropic.rs:294` fallback）
- `ANTHROPIC_MODEL`（13 處；`settings.rs` 三處預設值／解析、`main.rs:440` 註解）
- `ANTHROPIC_DEFAULT_OPUS_MODEL`／`ANTHROPIC_DEFAULT_SONNET_MODEL`／`ANTHROPIC_DEFAULT_HAIKU_MODEL`（別名表：`settings.rs:148-150`、`model_policy.rs:63-65`；測試大量引用）
- 合計 `ANTHROPIC_*` 約 129 處（含測試）；`docs/` 112 處、`.claude` 字樣（docs）582 處

設定檔／路徑（非測試碼）：
- user 層：`~/.claude/settings.json`（`settings.rs:25`、`permission_rules.rs:403`），並讀其 `env` 區塊作為環境變數後備（`settings.rs:22-42` `claude_settings_env()`）
- project 層：`./ommd.json|ommd.yaml|ommd.yml`（ommd 原生，`settings.rs:1126`）＋ `./.claude/settings.json|yaml|yml`（`settings.rs:1129`、`permission_rules.rs:390,396`）
- user 層（rules 顯示）：`~/.claude/settings.json|yaml|yml`（`settings.rs:1133-1135`）
- CLAUDE.md 注入：`~/.claude/CLAUDE.md`、`./.claude/CLAUDE.md`、`./.claude/CLAUDE.local.md`（`claude_md.rs:43-47`）
- auto memory：`~/.claude/projects/<project-key>/memory/`（`tool/memory.rs`、`cli/src/memory.rs:86`）
- ommd 原生已存在：`ommd.json`／`ommd.yaml`／`OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE`

ommd 既有自有變數前綴為 `OMD_`（`OMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE`、`OMD_BASH_TIMEOUT_SECS`、`OMD_HISTORY_BUDGET`、`OMD_MAX_ITERATIONS`、`OMD_NO_PROGRESS_LIMIT`、`OMD_REMOTE_KEY(S)`、`OMD_REMOTE_BIND`、`OMD_NONINTERACTIVE`、`OMD_SESSIONS_DIR`、`OMD_MEMORY_DIR`、`OMD_DEBUG`、`OMD_SKILL_*`；另 `MODA_API_KEY`／`MODA_ENDPOINT` 為 moda 端既有命名）——**注意：既有前綴是 `OMD_`，與使用者說的「ommd or OMMD」不一致，見 OQ-1。**

# 使用者故事

作為 moda 平台使用者，我希望 ommd 的環境變數、設定檔路徑與錯誤訊息使用 ommd 自有命名，而不是 `ANTHROPIC_*`／`~/.claude/`，這樣我才能一眼分辨「這是 ommd 的設定」與「這是 Claude Code 的設定」，避免誤以為 ommd 直連 Anthropic、或誤改共用的 `~/.claude/settings.json` 影響 Claude Code 本身。

# 功能需求 (FR)

- FR-184-01：**命名空間**：ommd 使用者可見設定介面統一使用 ommd 自有命名（確切拼寫見 OQ-1 裁決：`OMMD_*` 或沿用 `OMD_*`）；不再讀取、不再優先使用 `ANTHROPIC_*` 環境變數與 `~/.claude/settings.json` 的 `env` 區塊（相容策略見 OQ-2）。
- FR-184-02：**環境變數改名對照**（名稱依 OQ-1 裁決落實，以下以 `OMMD_` 示意）：
  - `ANTHROPIC_BASE_URL` → `OMMD_BASE_URL`（`model.endpoint` 後備）
  - `ANTHROPIC_AUTH_TOKEN` → `OMMD_AUTH_TOKEN`（`model.api_key` 後備第一優先）
  - `ANTHROPIC_API_KEY` → `OMMD_API_KEY`（`model.api_key` 後備第二優先）
  - `ANTHROPIC_MODEL` → `OMMD_MODEL`（模型名後備）
  - `ANTHROPIC_DEFAULT_OPUS_MODEL`／`ANTHROPIC_DEFAULT_SONNET_MODEL`／`ANTHROPIC_DEFAULT_HAIKU_MODEL` → `OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL`（`model_policy.rs` 與 `settings.rs` 別名表同步）
  - `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 等既有 `OMD_*`：依 OQ-1 裁決決定是否一併改名。
- FR-184-03：**設定檔路徑改名**（範圍依 OQ-3／OQ-4 裁決）：ommd 原生 user 設定檔改為 `~/.ommd/settings.json`（或等價位置，OQ-3 裁決）；project 層 `./ommd.json` 維持或改 `./.ommd/settings.json`（OQ-3 裁決）；`~/.claude/settings.json`／`.claude/settings.json` 的讀取行為依 OQ-2／OQ-4 裁決（後備、棄用警告或停讀）。
- FR-184-04：**錯誤訊息與文件同步**：`no API key configured …` 等訊息、`--help`／usage、README 與 `docs/` 內所有 `ANTHROPIC_*`／錯誤路徑字樣同步改名；錯誤訊息不得再出現 `ANTHROPIC_`（grep 驗收）。
- FR-184-05：**非目標（明確排除）**：(a) HTTP wire 協議欄位不改：`anthropic-version: 2023-06-01` header、`x-api-key` header、`defer_loading`／`tool_reference` 等（協議層，改名即失去 Anthropic-compatible 端點相容性，moda 端不接受）；(b) Claude Code 生態內容檔（`CLAUDE.md`、`.claude/rules/`、`~/.claude/projects/` auto memory）是否改名，屬 OQ-4，預設不在本 REQ 範圍；(c) `MODA_API_KEY`／`MODA_ENDPOINT` 維持不變。
- FR-184-06：**相容策略**（依 OQ-2 裁決落實）：預設方案（待 PM 裁決）為「新名優先、舊名後備＋stderr 一次性棄用警告」或「硬切換」；無論何案，優先順序必須明確且寫入文件：`model.api_key`（settings）→ `OMMD_AUTH_TOKEN` → `OMMD_API_KEY` →（後備：`ANTHROPIC_*`，若 OQ-2 採後備）→ `MODA_API_KEY`。
- FR-184-07：**測試**：以假端點（mock HTTP server）與暫存 HOME 測試；不打真實 moda 端點、不使用真實金鑰；涵蓋：新變數生效、（若採後備）舊變數後備＋警告、設定檔新路徑讀取、錯誤訊息不含 `ANTHROPIC_`、`--help` 輸出不含 `ANTHROPIC_`。

# 非功能需求

- NFR-184-01：改名後 ommd 不得讀取任何 `ANTHROPIC_*` 作為唯一設定來源（依 OQ-2 裁決為「僅後備」或「完全不讀」）；無靜默行為變更——若使用者僅設舊變數，須有明確訊息（棄用警告或明確錯誤），不得無聲失敗。
- NFR-184-02：文件一致性：`rg -n 'ANTHROPIC_' docs/ README.md` 於本 REQ 完成後僅允許出現在「相容策略／棄用說明」段落。
- NFR-184-03：不得削弱安全性：改名後金鑰不得出現在 log、錯誤訊息、debug 輸出（同現行行為）。

# 驗收條件（可測試）

- AC-184-01：僅設 `OMMD_BASE_URL`（新名）啟動 → 請求打到該端點（假端點攔截驗證）；`ANTHROPIC_BASE_URL` 單獨設立時依 OQ-2 裁決行為（後備＋警告，或不生效＋明確錯誤）。
- AC-184-02：僅設 `OMMD_AUTH_TOKEN` → 請求帶 `x-api-key`（或 Bearer，依路徑）為該值；`model.api_key` settings 值優先於環境變數。
- AC-184-03：`OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL` 分別覆寫對應別名解析；舊名依 OQ-2 裁決行為。
- AC-184-04：新 user 設定檔路徑（OQ-3 裁決位置）可被讀取且優先級正確；`~/.claude/settings.json` 依 OQ-2/OQ-3 裁決行為（後備或不讀）。
- AC-184-05：`ommd --help` 與 `no API key configured` 錯誤訊息不含 `ANTHROPIC_`；`rg -n 'ANTHROPIC_' src/` 無殘留（測試 fixture 中作為「舊名後備」測資之處除外，須註明）。
- AC-184-06：Wire 協議不變：送出的請求仍帶 `anthropic-version: 2023-06-01` 與既有認證 header（假端點斷言）。
- AC-184-07：文件驗收：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。

# 開放問題（待 PM 裁決）

- OQ-1【PM】：前綴拼寫：`OMMD_*`（全名，與二進位名 `ommd` 一致）還是沿用既有已上線的 `OMD_*`（13+ 個既有變數）？使用者原話為「ommd or OMMD」。若選 `OMMD_`：既有 `OMD_*` 是否一併改名（含 `OMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE`、`OMD_REMOTE_*` 等）並給棄用期？
- OQ-2【PM】：相容策略：(a) 舊名＋`~/.claude/settings.json` `env` 完全停讀（硬切換，文件提供遷移說明）；(b) 舊名後備＋stderr 一次性棄用警告（每個程序一次）；(c) 舊名後備無警告。優先順序固定為 settings `env` → 新名 →（後備）舊名。選 (a) 可最乾淨，選 (b) 對既有使用者較友善。
- OQ-3【PM】：設定檔新位置：(i) `~/.ommd/settings.json`＋`./.ommd/settings.json`（新目錄）；(ii) `~/.config/ommd/settings.json`（XDG）；(iii) 維持 `./ommd.json`＋新增 `~/.ommd/settings.json`。`OMD_SETTINGS_FILE` 顯式指定路徑維持不變。
- OQ-4【PM】：`CLAUDE.md`／`.claude/` 內容檔（CLAUDE.md 注入、`.claude/rules/`（REQ-182）、`~/.claude/projects/<key>/memory/`（REQ-178 auto memory）、`.claude/settings.json` 作為 project 層）是否改名或遷移？建議：**本 REQ 不動**（保留 Claude Code 生態相容，且 REQ-178/182 已依 `.claude/` 落地），另立 REQ 評估；本 REQ 僅處理 env 變數、settings 檔位置與 wire 以外的使用者可見 anthropic 命名。
- OQ-5【PM】：wire 層 `anthropic-version` header 與 `x-api-key` 不改（協議層，moda 端依賴）——請確認此界線；若 moda 端未來提供 `ommd-version`，另立 REQ。
- OQ-6【PM】：`ANTHROPIC_SMALL_FAST_MODEL` 等未實作變數不新增；`MODA_API_KEY`／`MODA_ENDPOINT` 維持；確認無其他需改名之 `MODA_*`。

# 相依

- REQ-181-apikey-helper.md（憑證鏈文件化；本 REQ 改名後其內文與錯誤訊息需同步）
- REQ-182-scoped-rules.md（`.claude/rules/` 路徑若 OQ-4 裁決改名，需聯動）
- REQ-178-auto-memory.md（`~/.claude/projects/` 路徑，同上）
- REQ-013/REQ-029（model 解析鏈，別名表改名影響處）
- REQ-116（permissions 讀 `.claude/settings.json` 為可寫目標之一）

# 建議里程碑

PM 裁決。建議 M3（使用者直接指示、範圍明確但跨多檔；須先經 PM 核准本 REQ（moda 平台例外）再排程）。未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-05：初版（使用者經 coordinator 轉交；原話：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」）。盤點數字為 `rg` 實測（`crates/`：`ANTHROPIC_*` 約 129 處含測試；`docs/` 112 處；`.claude` 字樣 docs 582 處）。
