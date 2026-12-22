# 功能說明

使用者（2026-12-05 原話）：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」。

本 REQ 規格化：ommd 中所有以 `ANTHROPIC_`／`anthropic`／`.claude` 命名的**使用者可見設定介面**（環境變數、設定檔路徑與鍵、錯誤訊息、文件）改為 ommd 自有命名。此為使用者直接指示的 **moda 平台例外**（產品原則「對標 Claude Code、不一致以 CC 為目標」之例外，依 AGENTS.md「產品原則」須記錄理由並經 PM 核准）：ommd 為 moda 平台專用 CLI，端點、金鑰、模型皆由 moda 提供，沿用 Anthropic 命名會誤導使用者以為連的是 Anthropic 官方服務，且與 moda 自有命名（`OMD_*`／`ommd.json`／`MODA_API_KEY`）混雜。PM 已於 2026-12-05 核准本 moda 平台例外。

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

ommd 既有自有變數前綴為 `OMD_`（`OMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE`、`OMD_BASH_TIMEOUT_SECS`、`OMD_HISTORY_BUDGET`、`OMD_MAX_ITERATIONS`、`OMD_NO_PROGRESS_LIMIT`、`OMD_REMOTE_KEY(S)`、`OMD_REMOTE_BIND`、`OMD_NONINTERACTIVE`、`OMD_SESSIONS_DIR`、`OMD_MEMORY_DIR`、`OMD_DEBUG`、`OMD_SKILL_*`；另 `MODA_API_KEY`／`MODA_ENDPOINT` 為 moda 端既有命名）——**OQ-1 已裁決（PM 2026-12-05）：全面統一 `OMMD_*`，既有 `OMD_*` 一併改名，不保留雙前綴。**

# 使用者故事

作為 moda 平台使用者，我希望 ommd 的環境變數、設定檔路徑與錯誤訊息使用 ommd 自有命名，而不是 `ANTHROPIC_*`／`~/.claude/`，這樣我才能一眼分辨「這是 ommd 的設定」與「這是 Claude Code 的設定」，避免誤以為 ommd 直連 Anthropic、或誤改共用的 `~/.claude/settings.json` 影響 Claude Code 本身。

# 功能需求 (FR)

- FR-184-01：**命名空間**：ommd 使用者可見設定介面統一使用 `OMMD_*`（OQ-1 已裁決：全面統一，含既有 `OMD_*` 一併改名，不保留雙前綴）；`ANTHROPIC_*` 環境變數與 `~/.claude/settings.json` 的 `env` 區塊不再優先使用（相容策略見 FR-184-06：後備＋一次性棄用警告）。
- FR-184-02：**環境變數改名對照**（OQ-1 已裁決：統一 `OMMD_*`）：
  - `ANTHROPIC_BASE_URL` → `OMMD_BASE_URL`（`model.endpoint` 後備）
  - `ANTHROPIC_AUTH_TOKEN` → `OMMD_AUTH_TOKEN`（`model.api_key` 後備第一優先）
  - `ANTHROPIC_API_KEY` → `OMMD_API_KEY`（`model.api_key` 後備第二優先）
  - `ANTHROPIC_MODEL` → `OMMD_MODEL`（模型名後備）
  - `ANTHROPIC_DEFAULT_OPUS_MODEL`／`ANTHROPIC_DEFAULT_SONNET_MODEL`／`ANTHROPIC_DEFAULT_HAIKU_MODEL` → `OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL`（`model_policy.rs` 與 `settings.rs` 別名表同步）
  - 既有 `OMD_*` 全部一併改名（OQ-1 已裁決）：`OMD_SETTINGS_FILE`→`OMMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE`→`OMMD_MANAGED_SETTINGS_FILE`、`OMD_BASH_TIMEOUT_SECS`→`OMMD_BASH_TIMEOUT_SECS`、`OMD_HISTORY_BUDGET`→`OMMD_HISTORY_BUDGET`、`OMD_MAX_ITERATIONS`→`OMMD_MAX_ITERATIONS`、`OMD_NO_PROGRESS_LIMIT`→`OMMD_NO_PROGRESS_LIMIT`、`OMD_REMOTE_KEY(S)`→`OMMD_REMOTE_KEY(S)`、`OMD_REMOTE_BIND`→`OMMD_REMOTE_BIND`、`OMD_NONINTERACTIVE`→`OMMD_NONINTERACTIVE`、`OMD_SESSIONS_DIR`→`OMMD_SESSIONS_DIR`、`OMD_MEMORY_DIR`→`OMMD_MEMORY_DIR`、`OMD_DEBUG`→`OMMD_DEBUG`、`OMD_SKILL_*`→`OMMD_SKILL_*`。舊名 `OMD_*` 後備＋一次性棄用警告（FR-184-06）。
- FR-184-03：**設定檔路徑改名**（OQ-3 已裁決（iii））：project 層維持 `./ommd.json`（不改）；user 層**新增** `~/.ommd/settings.json`，載入優先於 `~/.claude/settings.json`；`~/.claude/settings.json` 降為後備＋一次性棄用警告（內容讀取行為不變，僅降優先序）；顯式路徑變數改名 `OMMD_SETTINGS_FILE`（舊 `OMD_SETTINGS_FILE` 後備＋警告），維持最高優先；不採 XDG（`~/.config/ommd/`）；`./.claude/settings.json`（project 層）維持可讀、不改名、不刪除（OQ-4 已裁決）。
- FR-184-04：**錯誤訊息與文件同步**：`no API key configured …` 等訊息、`--help`／usage、README 與 `docs/` 內所有 `ANTHROPIC_*`／錯誤路徑字樣同步改名；錯誤訊息不得再出現 `ANTHROPIC_`（grep 驗收）。
- FR-184-05：**非目標（明確排除）**：(a) HTTP wire 協議欄位不改：`anthropic-version: 2023-06-01` header、`x-api-key` header、`defer_loading`／`tool_reference` 等（協議層，改名即失去 Anthropic-compatible 端點相容性，moda 端不接受）；(b) Claude Code 生態內容檔（`CLAUDE.md`、`.claude/rules/`、`~/.claude/projects/` auto memory、`.claude/settings.json`）本 REQ 不動（OQ-4 已裁決：`.claude/settings.json` 僅降為後備、不改名），如需改名另立 REQ；(c) `MODA_API_KEY`／`MODA_ENDPOINT` 維持不變（OQ-6 已裁決）。
- FR-184-06：**相容策略**（OQ-2 已裁決（b）：舊名後備＋stderr 一次性棄用警告，不硬切換、不靜默）。優先順序（寫入文件）：settings `model.api_key` → `OMMD_*`（`OMMD_AUTH_TOKEN` → `OMMD_API_KEY`）→ 舊名後備（`OMD_*`／`ANTHROPIC_*`，含 `~/.claude/settings.json` 的 `env` 區塊）→ `MODA_API_KEY`。舊名命中時每程序僅印一次棄用警告，訊息不含金鑰值；新舊同時存在時以新名為準，不論值來自 shell 或設定檔的 `env`。同一個變數名稱同時寫在 shell 與設定檔的 `env` 時，以設定檔為準（PM 2026-12-23 裁決，照 CC，見 REQ-297 FR-297-02；由 D-145 實作）。
- FR-184-07：**測試**：以假端點（mock HTTP server）與暫存 HOME 測試；不打真實 moda 端點、不使用真實金鑰；涵蓋：新變數生效、舊名後備＋一次性警告（每程序僅一次、訊息不含金鑰值）、`OMMD_SETTINGS_FILE` 顯式路徑（含舊 `OMD_SETTINGS_FILE` 後備）、`~/.ommd/settings.json` 讀取且優先於 `~/.claude/settings.json`、錯誤訊息不含 `ANTHROPIC_`、`--help` 輸出不含 `ANTHROPIC_`。

# 非功能需求

- NFR-184-01：舊名（`OMD_*`／`ANTHROPIC_*`，含寫在設定檔 `env` 者）僅作後備，不得優先於 `OMMD_*`；設定檔 `env` 中的 `OMMD_*` 屬新名，不是後備；無靜默行為變更——若使用者僅設舊變數，須印出一次性棄用警告（OQ-2（b）），不得無聲失敗。
- NFR-184-02：文件一致性：`rg -n 'ANTHROPIC_' docs/ README.md` 於本 REQ 完成後僅允許出現在「相容策略／棄用說明」段落。
- NFR-184-03：不得削弱安全性：改名後金鑰不得出現在 log、錯誤訊息、debug 輸出（同現行行為）。

# 驗收條件（可測試）

- AC-184-01：僅設 `OMMD_BASE_URL`（新名）啟動 → 請求打到該端點（假端點攔截驗證）；僅設 `ANTHROPIC_BASE_URL`（舊名）→ 仍生效（後備）且 stderr 出現一次性棄用警告；新舊同設時以新名為準。
- AC-184-02：僅設 `OMMD_AUTH_TOKEN` → 請求帶 `x-api-key`（或 Bearer，依路徑）為該值；`model.api_key` settings 值優先於環境變數。
- AC-184-03：`OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL` 分別覆寫對應別名解析；舊名（`ANTHROPIC_DEFAULT_*_MODEL`／`OMD_*`）後備生效＋一次性警告。
- AC-184-04：user 層 `~/.ommd/settings.json` 可被讀取且優先於 `~/.claude/settings.json`；後者降為後備＋一次性棄用警告；`OMMD_SETTINGS_FILE` 顯式路徑優先於所有 user 層設定檔，舊 `OMD_SETTINGS_FILE` 後備＋警告；project 層 `./ommd.json` 維持讀取。
- AC-184-05：`ommd --help` 與 `no API key configured` 錯誤訊息不含 `ANTHROPIC_`；`rg -n 'ANTHROPIC_' src/` 無殘留（測試 fixture 中作為「舊名後備」測資之處除外，須註明）。
- AC-184-06：Wire 協議不變：送出的請求仍帶 `anthropic-version: 2023-06-01` 與既有認證 header（假端點斷言）。
- AC-184-07：文件驗收：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。
- AC-184-08：僅設既有舊名 `OMD_*`（如 `OMD_MAX_ITERATIONS`）→ 後備生效＋stderr 一次性棄用警告（每程序僅一次，不含金鑰值）；`OMD_SETTINGS_FILE` 顯式路徑同後備行為。

# 開放問題（2026-12-05 全數已裁決，PM）

- OQ-1【PM】前綴拼寫 — **已裁決（PM 2026-12-05）**：全面統一 `OMMD_*`；既有 `OMD_*` 一併改名，不保留雙前綴。
- OQ-2【PM】相容策略 — **已裁決（PM 2026-12-05）**：採 (b) 舊名後備＋stderr 一次性棄用警告（不硬切換、不靜默）。優先序：settings `model.api_key` → `OMMD_*` → 舊名（`OMD_*`／`ANTHROPIC_*`，含 `~/.claude/settings.json` 的 `env` 區塊）→ `MODA_API_KEY`。
- OQ-3【PM】設定檔新位置 — **已裁決（PM 2026-12-05）**：採 (iii)：project 維持 `./ommd.json`；user 層新增 `~/.ommd/settings.json`（優先於 `~/.claude/settings.json`，後者降為後備＋警告）；顯式路徑變數改名 `OMMD_SETTINGS_FILE`（舊 `OMD_SETTINGS_FILE` 後備）維持最高優先；不採 XDG。
- OQ-4【PM】`CLAUDE.md`／`.claude/` 內容檔 — **已裁決（PM 2026-12-05）**：本 REQ 不動（`CLAUDE.md`、`.claude/rules/`、`~/.claude/projects/` auto memory、`.claude/settings.json` 僅降為後備、不改名）；如需改名另立 REQ。
- OQ-5【PM】wire 層 — **已裁決（PM 2026-12-05）**：不改。`anthropic-version`／`x-api-key`／`anthropic-beta`／`defer_loading`／`tool_reference` 等協議欄位維持不變（moda 端依賴）。
- OQ-6【PM】其他 — **已裁決（PM 2026-12-05）**：不新增 `ANTHROPIC_SMALL_FAST_MODEL` 等未實作變數；`MODA_API_KEY`／`MODA_ENDPOINT` 維持不變；無其他需改名之 `MODA_*`。

# 相依

- REQ-181-apikey-helper.md（憑證鏈文件化；本 REQ 改名後其內文與錯誤訊息需同步）
- REQ-182-scoped-rules.md（`.claude/rules/` 路徑若 OQ-4 裁決改名，需聯動）
- REQ-178-auto-memory.md（`~/.claude/projects/` 路徑，同上）
- REQ-013/REQ-029（model 解析鏈，別名表改名影響處）
- REQ-116（permissions 讀 `.claude/settings.json` 為可寫目標之一）

# 建議里程碑

M3（PM 2026-12-05 裁決：使用者直接指示）。PM 已核准 moda 平台例外；未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-23（SA；PM 裁決，D-145）：FR-184-06、NFR-184-01 補上設定檔 `env` 與 shell 同名時以設定檔為準；`OMMD_*` 優先於舊名、`model.api_key` 最高不變。
- 2026-12-05：初版（使用者經 coordinator 轉交；原話：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」）。盤點數字為 `rg` 實測（`crates/`：`ANTHROPIC_*` 約 129 處含測試；`docs/` 112 處；`.claude` 字樣 docs 582 處）。
- 2026-12-05（修訂）：依 PM 2026-12-05 全部裁決落實——OQ-1 統一 `OMMD_*`（既有 `OMD_*` 一併改名，不保留雙前綴）；OQ-2 舊名後備＋stderr 一次性棄用警告（不硬切換、不靜默），優先序 `model.api_key` → `OMMD_*` → 舊名（`OMD_*`／`ANTHROPIC_*`，含 `~/.claude/settings.json` env）→ `MODA_API_KEY`；OQ-3 project 維持 `./ommd.json`、user 層新增 `~/.ommd/settings.json`（優先）、`~/.claude/settings.json` 降為後備＋警告、`OMMD_SETTINGS_FILE` 顯式路徑最高優先（`OMD_SETTINGS_FILE` 後備）、不採 XDG；OQ-4 `.claude/` 內容檔不動；OQ-5 wire 不改；OQ-6 不新增未實作變數、`MODA_*` 維持；里程碑 M3。FR-184-01/02/03/05/06/07、NFR-184-01、AC-184-01/03/04 同步更新，新增 AC-184-08；PM 已核准 moda 平台例外。REQ-184 已登錄為 SA-184。
