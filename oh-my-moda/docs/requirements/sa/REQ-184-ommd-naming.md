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
- FR-184-04（FR-184-08、09 的訊息除外）：**錯誤訊息與文件同步**：`no API key configured …` 等訊息、`--help`／usage、README 與 `docs/` 內所有 `ANTHROPIC_*`／錯誤路徑字樣同步改名；錯誤訊息不得再出現 `ANTHROPIC_`（grep 驗收）。
- FR-184-05：**非目標（明確排除）**：(a) HTTP wire 協議欄位不改：`anthropic-version: 2023-06-01` header、`x-api-key` header、`defer_loading`／`tool_reference` 等（協議層，改名即失去 Anthropic-compatible 端點相容性，moda 端不接受）；(b) Claude Code 生態內容檔（`CLAUDE.md`、`.claude/rules/`、`~/.claude/projects/` auto memory、`.claude/settings.json`）本 REQ 不動（OQ-4 已裁決：`.claude/settings.json` 僅降為後備、不改名），如需改名另立 REQ；(c) `MODA_API_KEY`／`MODA_ENDPOINT` 維持不變（OQ-6 已裁決）。
- FR-184-06：**相容策略**（OQ-2 已裁決（b）：舊名後備＋stderr 一次性棄用警告，不硬切換、不靜默）。優先順序（寫入文件）：settings `model.api_key` → `OMMD_*`（`OMMD_AUTH_TOKEN` → `OMMD_API_KEY`）→ 舊名後備（`OMD_*`／`ANTHROPIC_*`，含 `~/.claude/settings.json` 的 `env` 區塊；兩個 `ANTHROPIC_*` 金鑰變數另受 FR-184-08 限制）→ `MODA_API_KEY`。舊名命中時每程序僅印一次棄用警告，訊息不含金鑰值；新舊同時存在時以新名為準，不論值來自 shell 或設定檔的 `env`。同一個變數名稱同時寫在 shell 與設定檔的 `env` 時，以設定檔為準（PM 2026-12-23 裁決，照 CC，見 REQ-297 FR-297-02；由 D-145 實作）。
- FR-184-08（D-242，安全）：**`ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 的使用條件**。同時使用 Claude Code 的人常有這兩個變數，不得把它們送往與 Anthropic 無關的端點。
  - **只在下列任一條件成立時使用：**
    1. 實際採用的模型端點來自 `ANTHROPIC_BASE_URL`。只是設了這個變數，但端點由設定檔或 `OMMD_BASE_URL` 決定時，不算。
    2. 端點的協定為 `https`、主機完全等於 `api.anthropic.com`（不分大小寫）、連接埠為 443。`api.anthropic.com.example.com` 等不算。
  - **其他情況忽略：** 視同沒有設定，繼續查後面的來源（`apiKeyHelper`、`MODA_API_KEY`、`setup-token`）。都沒有時，依現行方式報缺少金鑰，不送出請求。內建預設端點也屬於「其他情況」。
  - **值的來源不影響判斷：** 啟動環境、`~/.claude/settings.json` 的 `env`，以及 REQ-297 的設定檔 `env` 都適用。
  - **順序：** 這兩個變數排在 `OMMD_AUTH_TOKEN` 與 `OMMD_API_KEY` **兩者之後**。現行程式會讓 `ANTHROPIC_AUTH_TOKEN` 優先於 `OMMD_API_KEY`，違反 NFR-184-01，須一併修正。
  - **提示：** 查到這一層才忽略時，每個程序在 stderr 提示一次：`warning: 已忽略 <變數名>：模型端點 <主機> 不是 Anthropic 的端點，也不是由 ANTHROPIC_BASE_URL 設定。請改用 OMMD_API_KEY，或執行 ommd auth login。` 不含金鑰的任何部分。兩個變數都被忽略時合併成一行。前面的來源已有金鑰時不提示。被忽略的變數不得再觸發 FR-184-06 的「已以後備方式套用」警告。
  - **單一判斷處：** 端點與金鑰由同一個函式一起決定（REQ-292 FR-292-03）。`anthropic.rs` 不得自行讀取這兩個變數；`settings.rs` 的 `env_or_claude`、`env.rs` 的 `lookup_env` 不得在沒有檢查端點時回傳它們的值。
  - **狀態一致：** `auth status`、`/status`、`doctor` 的金鑰來源與實際送出的相同，並顯示實際的變數名稱。現行程式使用 `ANTHROPIC_API_KEY` 時顯示 `env:OMMD_API_KEY`，須修正。被忽略時不得顯示為已登入。
  - **子程序不變：** 不論是否採用，這兩個變數仍從子程序環境移除（D-116）。
  - 屬行為變更，須寫入 changelog 與 `docs/usage.md`，說明改用 `OMMD_API_KEY` 的方式。
- FR-184-09（D-242，安全；OQ-7 裁決）：**moda 專用金鑰不得送往 `ANTHROPIC_BASE_URL`**。使用者可能為 Claude Code 設了公司閘道，該端點不應收到 moda 金鑰與 ommd 的對話內容。
  - **條件：** 下列兩項同時成立時報錯，結束碼 1，送出 0 個請求。
    1. 實際採用的端點來自 `ANTHROPIC_BASE_URL`，不論寫在啟動環境或設定檔的 `env`。
    2. 依現行順序選出的金鑰來自 moda 專用來源：`providers.moda.apiKey`、憑證庫的 moda 憑證、`MODA_API_KEY`、`setup-token`。
  - **依來源判斷，不比對網址：** `OMMD_BASE_URL` 或 `model.endpoint` 已設時，端點來源就是它們，即使網址與 `ANTHROPIC_BASE_URL` 相同也不報錯。端點只來自 `ANTHROPIC_BASE_URL` 時，主機是 moda 或本機位址也照樣報錯。
  - **不受影響：** 金鑰來自 `model.api_key`、`OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`apiKeyHelper` 或 `ANTHROPIC_*` 時，維持現行行為。
  - **不自動改用其他值：** 不得改用內建預設端點（`http://127.0.0.1:4000`）、不得改用順序較後的金鑰、不得改成不帶金鑰送出。不重試，也不觸發 fallback。
  - **適用範圍與時機：** 同 REQ-292 FR-292-03、FR-292-04，包括 `--list-models`、子代理與 `setup-token`（讀取輸入之前就檢查，拒絕時不更動憑證檔）。不需要模型請求的命令照常執行；`auth status` 照常，`doctor` 在模型端點一項標示此問題。互動模式在啟動時報錯；會話中途以 `/login` 存入 moda 金鑰而形成此情況時，下一次請求報錯，會話不結束。
  - **訊息（stderr），`-p` 的 stdout 無輸出：**
    ```
    Error: not sending your moda API key to <主機>.
    The model endpoint comes from ANTHROPIC_BASE_URL, but the key comes from <金鑰來源>.
    To use this endpoint with ommd, set OMMD_BASE_URL, or model.endpoint in ~/.ommd/settings.json.
    ```
    `<金鑰來源>` 為變數名稱、`providers.moda.apiKey`、`ommd auth login` 或 `ommd setup-token`。不含金鑰、網址的路徑、查詢字串與使用者資訊；主機名稱中的控制字元須跳脫。
  - 選用 REQ-323 的自訂供應商時，不使用 moda 的端點與金鑰，不適用本條。
  - 屬行為變更，須寫入 changelog 與 `docs/usage.md`：把 `ANTHROPIC_BASE_URL` 設成 moda 端點的使用者，改設 `OMMD_BASE_URL`。
- FR-184-07：**測試**：以假端點（mock HTTP server）與暫存 HOME 測試；不打真實 moda 端點、不使用真實金鑰；涵蓋：新變數生效、舊名後備＋一次性警告（每程序僅一次、訊息不含金鑰值）、`OMMD_SETTINGS_FILE` 顯式路徑（含舊 `OMD_SETTINGS_FILE` 後備）、`~/.ommd/settings.json` 讀取且優先於 `~/.claude/settings.json`、錯誤訊息不含 `ANTHROPIC_`、`--help` 輸出不含 `ANTHROPIC_`。
  - **IdP token 例外與限制（SA-258；PM 裁決 2026-12-31）：** 公司登入取得的 IdP token（憑證方法 `Device`，不論取得流程）只依本點決定能否送出，不適用上面的來源規則。
    - **只有下列兩項都成立時送出：** ①生效的 `inferenceIdpOidc` 來自 managed 設定；②實際採用的模型端點也來自 managed 設定（`env.ANTHROPIC_BASE_URL`，或 managed 層的 `OMMD_BASE_URL`／`model.endpoint`），且為 `https`。
    - **其他一律不送：** 端點來自啟動環境變數、使用者／專案／local 層、`--settings`、內建預設，或 managed 中寫成頂層鍵而未被採用。結束碼 1、0 個請求；不改用別的端點或金鑰。訊息指出 IdP token 不能送往該主機，端點須由 managed 設定提供。
    - 依來源判斷，不比對網址：使用者把 `OMMD_BASE_URL` 設成與 managed 相同的網址而它勝出時，仍不送。
    - 範圍含模型請求、`--list-models`、子代理、背景請求與重試；`setup-token`、hooks、MCP、Bash 子行程拿不到 IdP token。
    - `https` 要求依官方範例（「the gateway's address, which must start with `https`」，https://code.claude.com/docs/en/settings-reference#inferenceidpoidc ，2026-12-31 讀取）；端點限定 managed 是 PM 的安全裁決。

# 非功能需求

- NFR-184-01：舊名（`OMD_*`／`ANTHROPIC_*`，含寫在設定檔 `env` 者）僅作後備，不得優先於 `OMMD_*`；設定檔 `env` 中的 `OMMD_*` 屬新名，不是後備；無靜默行為變更——若使用者僅設舊變數，須印出一次性棄用警告（OQ-2（b）），不得無聲失敗。
- NFR-184-02：文件一致性：`rg -n 'ANTHROPIC_' docs/ README.md` 於本 REQ 完成後僅允許出現在「相容策略／棄用說明」段落。
- NFR-184-03：不得削弱安全性：改名後金鑰不得出現在 log、錯誤訊息、debug 輸出（同現行行為）。

# 驗收條件（可測試）

- AC-184-01：僅設 `OMMD_BASE_URL`（新名）啟動 → 請求打到該端點（假端點攔截驗證）；僅設 `ANTHROPIC_BASE_URL`（舊名），金鑰為 `OMMD_API_KEY` → 仍生效（後備；金鑰為 moda 專用來源時依 FR-184-09 報錯）且 stderr 出現一次性棄用警告；新舊同設時以新名為準。
- AC-184-02：僅設 `OMMD_AUTH_TOKEN` → 請求帶 `x-api-key`（或 Bearer，依路徑）為該值；`model.api_key` settings 值優先於環境變數。
- AC-184-03：`OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL` 分別覆寫對應別名解析；舊名（`ANTHROPIC_DEFAULT_*_MODEL`／`OMD_*`）後備生效＋一次性警告。
- AC-184-04：user 層 `~/.ommd/settings.json` 可被讀取且優先於 `~/.claude/settings.json`；後者降為後備＋一次性棄用警告；`OMMD_SETTINGS_FILE` 顯式路徑優先於所有 user 層設定檔，舊 `OMD_SETTINGS_FILE` 後備＋警告；project 層 `./ommd.json` 維持讀取。
- AC-184-05：`ommd --help` 與 `no API key configured` 錯誤訊息不含 `ANTHROPIC_`；`rg -n 'ANTHROPIC_' src/` 無殘留（測試 fixture 中作為「舊名後備」測資之處除外，須註明）。
- AC-184-06：Wire 協議不變：送出的請求仍帶 `anthropic-version: 2023-06-01` 與既有認證 header（假端點斷言）。
- AC-184-07：文件驗收：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。
- AC-184-08：僅設既有舊名 `OMD_*`（如 `OMD_MAX_ITERATIONS`）→ 後備生效＋stderr 一次性棄用警告（每程序僅一次，不含金鑰值）；`OMD_SETTINGS_FILE` 顯式路徑同後備行為。

**FR-184-08（D-242）：** 隔離 HOME、假金鑰、斷網、本機 stub。除 AC-15 外都實際執行已建置的 ommd；`<A>` 為 `ANTHROPIC_*` 的假值。每項都以所有請求的標頭與內容、stdout、stderr、日誌、會話檔搜尋 `<A>`。

- AC-184-09：`OMMD_BASE_URL` 指向 stub，只設 `ANTHROPIC_API_KEY=<A>` → 結束碼 1、報缺少金鑰，stub 收到 0 個帶 `<A>` 的請求；stderr 有一行提示，含變數名與主機，不含 `<A>`。改設 `ANTHROPIC_AUTH_TOKEN`、兩者同設各測一次 → 同樣只有一行提示。改以設定檔 `model.endpoint` 指定 stub → 相同。
- AC-184-10：同上，另設 `MODA_API_KEY=<M>` → stub 收到 `<M>`，沒有 `<A>`，提示一次。互動模式與子代理各測一次。
- AC-184-11：`ANTHROPIC_AUTH_TOKEN=<A>` 與 `OMMD_API_KEY=<O>` 同設 → stub 收到 `<O>`，沒有提示。端點改由 `ANTHROPIC_BASE_URL` 設定 → 仍是 `<O>`。
- AC-184-12：`ANTHROPIC_BASE_URL` 指向 stub，設 `ANTHROPIC_API_KEY=<A>` → stub 收到 `<A>`（相容行為保留），`auth status` 的 `source` 為 `env:ANTHROPIC_API_KEY`。
- AC-184-13：`ANTHROPIC_BASE_URL` 指向 stub 1，`OMMD_BASE_URL` 指向 stub 2，設 `ANTHROPIC_API_KEY=<A>` → 兩個 stub 都沒有收到 `<A>`。
- AC-184-14：`~/.claude/settings.json` 的 `env` 設 `ANTHROPIC_API_KEY=<A>`，端點為 `OMMD_BASE_URL` → 沒有送出 `<A>`。同一個 `env` 另設 `ANTHROPIC_BASE_URL` 指向 stub，並移除 `OMMD_BASE_URL` → 送出 `<A>`。
- AC-184-15（單元測試）：端點為 `https://api.anthropic.com`、`https://API.ANTHROPIC.COM/v1` → 使用。`http://api.anthropic.com`、`https://api.anthropic.com:8443`、`https://api.anthropic.com.example.com`、`https://example.com/api.anthropic.com`、`https://api.anthropic.com@example.com`、內建預設端點 → 忽略。
- AC-184-16：AC-09 的環境執行 `ommd auth status` → `loggedIn` 為 `false`，stdout 仍是合法 JSON。`doctor` 不顯示已有金鑰。
- AC-184-17：AC-09 與 AC-12 的環境，Bash 內執行 `env -0` → 兩個變數都不存在。
- AC-184-18：`rg` 確認非測試碼中只有單一判斷處讀取這兩個變數的值；changelog 與 `docs/usage.md` 有說明。

**FR-184-09（D-242）：** 環境同上，`<M>` 為 moda 金鑰的假值。

- AC-184-19：`ANTHROPIC_BASE_URL` 指向 stub，金鑰分別只來自 `MODA_API_KEY`、使用者層 `providers.moda.apiKey`、`auth login` 存入的憑證、`setup-token` 的憑證 → 四種都是結束碼 1、stdout 空白、stub 收到 0 個請求；stderr 含主機、正確的金鑰來源與 `OMMD_BASE_URL`，不含 `<M>`。同時監聽 `127.0.0.1:4000` 的 stub（測試在獨立的網路命名空間執行）→ 也是 0 個請求。
- AC-184-20：同上，把 `ANTHROPIC_BASE_URL` 改寫在 `~/.claude/settings.json` 的 `env` → 相同。
- AC-184-21：`OMMD_BASE_URL` 與 `ANTHROPIC_BASE_URL` 設為同一個 stub，金鑰為 `MODA_API_KEY` → 正常送出 `<M>`。改以 `model.endpoint` 指定同一個 stub → 相同。
- AC-184-22：端點為 `ANTHROPIC_BASE_URL`，金鑰分別為 `OMMD_API_KEY`、`model.api_key` → 正常送出。另同時設 `MODA_API_KEY=<M>` 與 `ANTHROPIC_API_KEY=<A>` → 送出 `<A>`，不報錯，`<M>` 不出現。
- AC-184-23：憑證庫有 `<M>`，另設 `ANTHROPIC_BASE_URL` 與 `ANTHROPIC_API_KEY=<A>` → 報錯，0 個請求，不改用 `<A>`。
- AC-184-24：AC-19 的環境執行 `--list-models`、`setup-token` → 報錯，0 個請求，既有憑證檔逐位元不變。執行 `auth status` → 結束碼 0。`doctor` 標示此問題。互動模式啟動 → 顯示相同訊息並結束。
- AC-184-25：互動模式以 `ANTHROPIC_BASE_URL` 與 `ANTHROPIC_API_KEY` 啟動並完成一輪，再以 `/login` 存入 `<M>` → 下一次送出報錯，會話仍在，stub 沒有收到 `<M>`。
- AC-184-26：changelog 與 `docs/usage.md` 有 FR-184-09 的行為變更與改法。

**IdP token 例外（SA-258）：** 使用測試用的 managed 路徑與假 IdP；`<T>` 為假 token，`G` 為本機 `https` stub。基準：managed 有 `inferenceIdpOidc` 與 `env.ANTHROPIC_BASE_URL=G`，憑證庫只有 `Device` 憑證 `<T>`。每條只改一個條件。

- AC-184-27：基準 → 請求送到 `G`，`Authorization: Bearer <T>`。
- AC-184-28：把 `ANTHROPIC_BASE_URL` 從 managed 移到啟動環境、使用者設定、專案設定、local 設定（各一次）→ 結束碼 1，`G` 收到 0 個請求。
- AC-184-29：managed 端點改寫成頂層鍵 `"ANTHROPIC_BASE_URL": G`；另一次整個移除端點 → 結束碼 1，`G` 與 `127.0.0.1:4000` 的 stub（獨立網路命名空間）都是 0 個請求。
- AC-184-30：`inferenceIdpOidc` 從 managed 移到使用者設定，端點仍在 managed → 不送 `<T>`。
- AC-184-31：基準加啟動環境 `OMMD_BASE_URL=E`（另一個 stub）。`E` 勝出時 → 報錯，`E`、`G` 都收不到 `<T>`。
- AC-184-32：managed 端點改為 `http://` → 結束碼 1，0 個請求。
- AC-184-33：上述各報錯案例的 stdout、stderr、debug log 不含 `<T>`。

# 現況實測（FR-184-08、09）
v0.10.0-rc.6，2026-12-24，隔離 HOME、假金鑰、斷網、本機 stub。S1～S4 由 PM 實測，S5～S9 由 SA 實測，輸出在 `ommd-sandbox/pa/anthkey/out.txt`、`ommd-sandbox/sa-tmp/d-242/out.txt`。

| # | 情境 | 端點收到的金鑰 |
|---|---|---|
| S1 | 只有 `ANTHROPIC_API_KEY`，端點為 `OMMD_BASE_URL` | `ANTHROPIC_API_KEY` |
| S2 | 另設 `MODA_API_KEY` | `ANTHROPIC_API_KEY` |
| S3 | 另設 `OMMD_API_KEY` | `OMMD_API_KEY` |
| S4 | 設定檔有 moda 金鑰 | 設定檔的金鑰 |
| S5 | `ANTHROPIC_AUTH_TOKEN` 與 `OMMD_API_KEY` 同設 | `ANTHROPIC_AUTH_TOKEN` |
| S6 | `~/.claude/settings.json` 的 `env` 有 `ANTHROPIC_API_KEY`，另設 `MODA_API_KEY` | `~/.claude/settings.json` 的值 |
| S7 | `ANTHROPIC_BASE_URL` 與 `OMMD_BASE_URL` 同設 | 送往 `OMMD_BASE_URL`，帶 `ANTHROPIC_API_KEY` |
| S8 | 端點為 `ANTHROPIC_BASE_URL`，金鑰為 `MODA_API_KEY` 或設定檔的 moda 金鑰 | moda 金鑰（FR-184-09） |
| S9 | S1 的環境執行 `auth status` | 沒有請求；`source` 誤為 `env:OMMD_API_KEY` |

# 開放問題（全數已裁決：OQ-1～OQ-6 於 2026-12-05，OQ-7 於 2026-12-24）

- OQ-7【PM】moda 金鑰送往 `ANTHROPIC_BASE_URL`（S8） — **已裁決（PM 2026-12-24）**：併入 D-242，報錯且不送出請求（FR-184-09）。SA 原建議改用內建預設端點，未採用：預設為 `http://127.0.0.1:4000`，等於把金鑰與對話送往使用者沒有指定的位置。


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

- 2026-12-31（SA-258；PM 裁決）：FR-184-09 加 IdP token 例外與限制，新增 AC-184-27～33。
- 2026-12-24（SA；PM 裁決，D-242）：新增 FR-184-08、AC-184-09～18 與現況實測，限制 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 只用於 Anthropic 端點；新增 OQ-7。
- 2026-12-24（SA；PM 裁決 OQ-7，D-242）：新增 FR-184-09、AC-184-19～26，moda 專用金鑰遇到 `ANTHROPIC_BASE_URL` 時報錯；AC-184-01 註明金鑰來源。
- 2026-12-23（SA；PM 裁決，D-145）：FR-184-06、NFR-184-01 補上設定檔 `env` 與 shell 同名時以設定檔為準；`OMMD_*` 優先於舊名、`model.api_key` 最高不變。
- 2026-12-05：初版（使用者經 coordinator 轉交；原話：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」）。盤點數字為 `rg` 實測（`crates/`：`ANTHROPIC_*` 約 129 處含測試；`docs/` 112 處；`.claude` 字樣 docs 582 處）。
- 2026-12-05（修訂）：依 PM 2026-12-05 全部裁決落實——OQ-1 統一 `OMMD_*`（既有 `OMD_*` 一併改名，不保留雙前綴）；OQ-2 舊名後備＋stderr 一次性棄用警告（不硬切換、不靜默），優先序 `model.api_key` → `OMMD_*` → 舊名（`OMD_*`／`ANTHROPIC_*`，含 `~/.claude/settings.json` env）→ `MODA_API_KEY`；OQ-3 project 維持 `./ommd.json`、user 層新增 `~/.ommd/settings.json`（優先）、`~/.claude/settings.json` 降為後備＋警告、`OMMD_SETTINGS_FILE` 顯式路徑最高優先（`OMD_SETTINGS_FILE` 後備）、不採 XDG；OQ-4 `.claude/` 內容檔不動；OQ-5 wire 不改；OQ-6 不新增未實作變數、`MODA_*` 維持；里程碑 M3。FR-184-01/02/03/05/06/07、NFR-184-01、AC-184-01/03/04 同步更新，新增 AC-184-08；PM 已核准 moda 平台例外。REQ-184 已登錄為 SA-184。
