# 功能說明

Claude Code 支援以 `apiKeyHelper` 設定鍵指定一個 shell 命令，在請求前動態產生 API 憑證（例如從 vault 抓短效 token），取代靜態 `ANTHROPIC_API_KEY`。ommd 目前完全沒有這一層：

- `crates/oh-my-moda-config/src/settings.rs` 的 `model_api_key()` 憑證鏈為：settings `model.api_key` → `ANTHROPIC_AUTH_TOKEN`（env 或 settings `env`）→ `ANTHROPIC_API_KEY`（同）→ `MODA_API_KEY`（legacy）。無任何動態憑證機制。
- 憑證於啟動時解析一次，無 TTL、無快取、無 401 後重取；helper 概念（shell 命令產生憑證）不存在。
- `crates/oh-my-moda-model/src/anthropic.rs` 以 `x-api-key` 送出；`moda.rs` 以 `Authorization: Bearer` 送出；兩條路徑同樣缺乏動態憑證來源。

對 moda 使用者而言，LiteLLM proxy 常以短效 token／輪替金鑰發放憑證；目前只能把金鑰寫死在 env 或 settings，輪替時需手動更新並重啟 ommd。本 REQ 規格化 CC 對等的 `apiKeyHelper`。

# Claude Code 行為（來源）

來源：以下文件 2026-12-05 讀取（code.claude.com/docs/en/）：

1. `settings-reference`（`### apiKeyHelper`，verbatim 重點）：
   - 「Run your own command to produce the credential Claude Code sends with model requests. Claude Code runs the command through the system shell, `/bin/sh` on macOS and Linux and `cmd` on Windows, and sends its output as both the `X-Api-Key` and `Authorization: Bearer` headers. Use it for dynamic or rotating credentials, such as short-lived tokens fetched from a vault.」
   - Scope：**Any file**；Type：string（shell command line）；Default：unset（不執行 helper）。
   - 快取與重跑時機：① 快取期間預設 5 分鐘，可用 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 覆寫；② 對 Anthropic API（直連或經 LLM gateway）回 `401` 或 `403` 時；③ 經 gateway 回 `401`（非 403）且設了 `CLAUDE_CODE_SKIP_VERTEX_AUTH`／`CLAUDE_CODE_SKIP_ANTHROPIC_AWS_AUTH`／`CLAUDE_CODE_SKIP_MANTLE_AUTH` 時（v2.1.318+）；④ 請求送出前，若快取輸出是 JWT 且已過期（v2.1.246+）。③④ 僅於 helper 輸出即為送出的憑證且未設 `ANTHROPIC_AUTH_TOKEN` 時適用。
   - 互動 session 中，helper 命令來自 project 或 local settings 時，接受 workspace trust 之前不執行。
2. `authentication.md`（Credential management／Authentication precedence）：
   - 「**Custom credential scripts**: configure the `apiKeyHelper` setting to run a shell script that returns an API key.」
   - 「Refresh intervals: see `apiKeyHelper` for the cases in which Claude Code re-runs the helper.」
   - 「**Slow helper notice**: if `apiKeyHelper` takes longer than 10 seconds to return a key, Claude Code displays a warning notice in the prompt bar showing the elapsed time.」
   - 「**Helper failures**: when the script exits with an error, times out, or prints nothing, requests fail with `Your apiKeyHelper script is failing` within three attempts.」
   - 認證優先序：cloud provider > `ANTHROPIC_AUTH_TOKEN` > `ANTHROPIC_API_KEY`（互動模式需一次性批准）> **`apiKeyHelper`** > `CLAUDE_CODE_OAUTH_TOKEN` > claude.ai OAuth。
   - `apiKeyHelper` 適用 CLI 及其包裝介面（VS Code 擴充、Agent SDK、GitHub Actions）；Claude Desktop 與 cloud sessions 不呼叫 `apiKeyHelper`。
   - `--bare` 模式不讀 `CLAUDE_CODE_OAUTH_TOKEN`，須以 `ANTHROPIC_API_KEY` 或 `apiKeyHelper` 認證。
3. `env-vars.md`：`CLAUDE_CODE_API_KEY_HELPER_TTL_MS` —「Interval in milliseconds at which credentials should be refreshed (when using `apiKeyHelper`)」；數值接受科學記號與底線分隔（如 `2e5`、`300_000`）。
4. `settings.md`：settings 檔編輯即時生效（含 `apiKeyHelper`；「including edits to `permissions`, `hooks`, and credential helpers such as `apiKeyHelper`」）。

# 使用者故事

作為以 LiteLLM/moda 代理取用模型的使用者，我希望把憑證交給一個短效 token 簽發腳本（例如從 vault 取 token），讓 ommd 在請求時自動取得新鮮憑證，而不是把長期金鑰留在 env 或 settings 檔；輪替時不需改設定、不需重啟 session，且憑證過期輪替對工具呼叫完全透明。

# 功能需求 (FR)

- FR-181-01（設定鍵）：ommd 新增 settings 鍵 `apiKeyHelper`（Any file：managed／user／project／project local；`OMD_SETTINGS_FILE` 指定的檔案同屬 user 層來源）；值為 shell 命令字串；未設＝不啟用（現狀）。空字串／純空白視為未設，並於 debug log 記錄忽略原因。project／project-local 層的鍵會被解析但不執行（見 FR-181-07）。
- FR-181-02（執行方式）：僅支援 Unix，以 `/bin/sh -c` 執行；Windows `cmd /c` 不實作（標 N/A，Lead 2026-12-05 裁決）。stdout（去除尾端換行）作為憑證值，同時用於 `x-api-key`（anthropic 直連路徑）與 `Authorization: Bearer`（moda／OpenAI-compat 路徑）兩條請求路徑；不得經 argv 傳遞憑證。stderr 不納入憑證；憑證不得寫入磁碟快取。
- FR-181-03（快取與 TTL）：helper 輸出於記憶體快取；預設 5 分鐘過期；`CLAUDE_CODE_API_KEY_HELPER_TTL_MS`（整數毫秒，接受科學記號與底線分隔，對齊 CC）可覆寫。快取過期 → 下次請求前重跑。
- FR-181-04（失敗重跑）：當（a）對 Anthropic API 或經 LLM gateway 的請求回 401 或 403；或（b）快取輸出為 JWT 且於請求前已過期（`exp` 已過）；且（i）送出的憑證來源為 helper 且（ii）未設 `ANTHROPIC_AUTH_TOKEN`（依 REQ-184 FR-184-08 被忽略時視為未設）時 → 重跑 helper 並以新值重試該請求一次。CC 的 gateway 專屬細則（`CLAUDE_CODE_SKIP_*_AUTH` 僅 401、v2.1.318+）不納入本 REQ（ommd 無對應變數；見 OQ-3）。
- FR-181-05（失敗語意）：helper 非零退出／逾時／空輸出 → 最多三次嘗試後，請求以明確錯誤失敗；逾時上限 30 秒，以 `wait_timeout` 或等價機制 kill 子行程，逾時計為一次失敗嘗試（類別 `timeout`），計入三次；三次嘗試間固定 100ms 間隔、不指數退避（Lead 2026-12-05 裁決）；錯誤訊息須含 `apiKeyHelper` 字樣與失敗類別（exit code／timeout／empty output）；不得靜默退回其他憑證來源；不得在錯誤訊息或 log 中輸出 helper 的 stdout/stderr 原文。
- FR-181-06（慢速警告）：helper 執行超過 10 秒未返回 → 顯示警告（含已耗秒數）；非阻斷。
- FR-181-07（來源限制）：`apiKeyHelper` 僅接受 **managed 與 user 層**（含 `OMD_SETTINGS_FILE`）來源的 helper 才執行；**project／project-local settings 中的 `apiKeyHelper` 一律不執行**——stderr 輸出一行 `apiKeyHelper ignored (project-scoped source requires trust)`、`--debug-file` 記錄一次（來源檔層級、`apiKeyHelper` 被忽略），請求繼續走 FR-181-08 憑證鏈下一順位（helper 視同未設；無更下順位憑證則依現行行為報錯）。理由：ommd 無 CC 式 workspace trust 機制，project settings 隨 repo 進入即為任意指令執行／外洩面；來源限制為 trust 的最小子集。與 CC 的偏差已記入〈CC 偏差紀錄〉（Lead 2026-12-05 裁決）。
- FR-181-08（憑證優先序）：ommd 憑證解析順序調整為：settings `model.api_key` → `ANTHROPIC_AUTH_TOKEN` → `ANTHROPIC_API_KEY` → **apiKeyHelper** → `MODA_API_KEY`（legacy）。與 CC 的主要差異：ommd 無 OAuth 層（位置由 apiKeyHelper 後移）、`model.api_key` 明示覆寫最高（ommd 既有行為，保留）。差異須於文件註明為 CC 偏差。同一個變數同時寫在 settings `env` 與 shell 時，以 settings `env` 為準（PM 2026-12-23 裁決，照 CC，見 REQ-297 FR-297-02），鏈上順位不變。兩個 `ANTHROPIC_*` 變數只在符合 REQ-184 FR-184-08 時使用，否則視為未設，由 helper 接手（D-242）。新優先序由 D-145 實作與驗收，SA-181 不因尚未改優先序而判定不通過。
- FR-181-09（稽核）：每次 helper 執行於 debug log 記錄：時間戳、來源設定檔層級（user/project/local/managed）、觸發原因（initial／ttl／401／403／jwt-expired）、耗時、結果（ok／fail＋類別）。不得記錄憑證內容或 helper 輸出。
- FR-181-10（concurrent）：同一快取週期內多個並發請求同時 miss 時，helper 只執行一次（single-flight）；其餘請求等待該次結果。
- FR-181-11（文件）：`--help` 或 docs 記載 `apiKeyHelper`（鍵名、預設、TTL 變數、重跑時機、失敗行為、範例命令），並聲明僅支援 Unix（`/bin/sh -c`），Windows 不支援；使用者不查原始碼即可得知。
- FR-181-12（不做）：不實作 `otelHeadersHelper`、`awsAuthRefresh`、`gcpAuthRefresh`（不在 moda 範疇或另案）；不實作跨 session 持久快取；不攔截／改寫 helper 的 argv 或環境（除文件化 shell 執行外）。

# 非功能需求

- NFR-181-01（機密零落地）：helper 輸出僅存記憶體；任何 log／錯誤訊息／debug 檔不得含憑證；helper 子行程的環境不得注入額外憑證（沿用現行子行程環境處理）。
- NFR-181-02（效能）：快取命中時零 helper 執行、零額外請求；TTL 未過期時不得每次請求重跑。
- NFR-181-03（失敗封閉）：helper 失敗不得導致無聲降級（例如退回匿名請求或空 key）；必須明確報錯。
- NFR-181-04（零回歸）：未設定 `apiKeyHelper` 時，憑證解析結果、請求數、延遲與現行版本一致。
- NFR-181-05（逾時）：helper 執行逾時上限 30 秒（Lead 2026-12-05 裁決定案，原建議值），以 `wait_timeout` 或等價機制 kill 子行程，不得無限等待卡住請求路徑。

# 驗收條件（可測試）

（全部可用 fake server＋fake helper script 驗證，不需打真實 moda 端點。）

- AC-181-01（基本路徑）：helper 輸出 `tok-fake-123`；fake server 驗證請求帶 `Authorization: Bearer tok-fake-123`（moda 路徑）與 `x-api-key: tok-fake-123`（anthropic 直連路徑，分別以兩個 fake server 驗證）。
- AC-181-02（TTL 快取）：helper script 內部計數（寫入 temp file）；`CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 未設時，5 分鐘內連續兩次請求 → helper 執行 1 次；設 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS=1000` 且等待 >1s → 第 2 次請求前重跑（計數=2）。
- AC-181-03（401 重跑）：fake server 第 1 次回 401、之後回 200；helper 兩次輸出不同 token（counter）→ 客戶端自動重跑 helper、以新 token 重送並成功；fake server 收到 2 個請求，第二個 token 為新值。`ANTHROPIC_AUTH_TOKEN` 有設時不重跑（送出的不是 helper 憑證）。
- AC-181-03b（403 重跑）：fake server 第 1 次回 403、之後回 200；其餘同 AC-181-03（helper 重跑、第二次請求帶新 token、fake server 收到 2 個請求）。
- AC-181-04（失敗封閉）：helper `exit 1` → 最多三次嘗試後請求失敗；錯誤含 `apiKeyHelper` 字樣與失敗類別；錯誤訊息與 debug log 均不含 helper 的 stdout/stderr 內容；憑證鏈無 fallback。
- AC-181-05（空輸出）：helper `exit 0` 但無 stdout → 同 AC-181-04 路徑（視為失敗）。
- AC-181-06（優先序）：(a) 端點由 `ANTHROPIC_BASE_URL` 設定，設 `ANTHROPIC_API_KEY=k1`＋helper → 請求用 `k1`、helper 未執行；端點改由 `OMMD_BASE_URL` 設定 → 用 helper 輸出（REQ-184 FR-184-08）；(b) 皆未設、settings `model.api_key=k2` → 用 `k2`、helper 未執行；(c) 僅設 helper → 用 helper 輸出。
- AC-181-07（稽核）：`--debug-file` 記錄 helper 執行（原因／耗時／結果）；`grep` 該檔無 token 字樣。
- AC-181-08（來源限制）：(a) helper 僅定義於 project `.claude/settings.json`：請求不使用 helper 憑證；helper 未執行（helper 腳本內含 counter 檔，counter 檔不存在）；stderr 有一行 `apiKeyHelper ignored (project-scoped source requires trust)`；請求使用 FR-181-08 鏈上下一順位憑證（鏈上無更下順位憑證時，依現行行為未取得憑證報錯）。(b) helper 僅定義於 user `~/.claude/settings.json`：helper 執行，憑證依 FR-181-08 生效。(c) managed settings 來源：同 (b)。（Lead 2026-12-05 裁決）
- AC-181-09（零回歸）：未設 helper 時，fake server 收到的請求 header 與現行版本逐位元組一致。
- AC-181-10（文件）：`--help` 或 docs 出現 `apiKeyHelper` 與 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 條目。
- AC-181-11（JWT 預檢）：helper 輸出 exp 過期 JWT → 請求前自動重跑 helper。（OQ-5 已由 PM 2026-12-05 裁決納入）

# 開放問題

- OQ-1（逾時與重試間隔）：**Lead 2026-12-05 裁決**。單次逾時 30 秒；三次嘗試間固定 100ms（不指數退避）；上限三次；逾時以 `wait_timeout` 或等價機制 kill 子行程，逾時計一次失敗嘗試（類別 `timeout`），計入三次。依據：30 秒涵蓋 vault／KMS 取 token 的 p99 延遲（含網路抖動與 MFA-backed vault）；三次全敗最壞 ≈ 90.2 秒可接受，且 CC 對慢 helper 有 10 秒警告（FR-181-06 保留）；固定 100ms 而非指數退避——helper 失敗多為憑證端點瞬時故障或腳本本身壞掉，前者 100ms 重試即可，後者退避無益且只放大最壞耗時；CC 未文件化重試間隔，ommd 自定並寫入文件（FR-181-11）。
- OQ-2（TTL 預設）：**PM 2026-12-05 裁決：沿用 CC 預設 5 分鐘**（SA-181）。
- OQ-3（403 重跑）：**PM 2026-12-05 裁決：401 與 403 皆觸發 helper 重跑**（ommd 無 `CLAUDE_CODE_SKIP_*_AUTH` 變數，moda gateway 為唯一路徑）（SA-181）。
- OQ-4（來源限制）：**Lead 2026-12-05 裁決**：`apiKeyHelper` 僅接受 managed 與 user 層（含 `OMD_SETTINGS_FILE`）來源；project／project-local settings 中的 `apiKeyHelper` 一律不執行，stderr 一行警告（`apiKeyHelper ignored (project-scoped source requires trust)`）＋`--debug-file` 記錄（來源檔層級、`apiKeyHelper` 被忽略），請求依 FR-181-08 鏈下一順位繼續（helper 視同未設）。依據：ommd 無 CC 式 workspace trust 機制（全倉無 trust 實作；settings 載入不分 project／user）；project settings 隨 repo 進入＝任意指令執行＋憑證外洩面；來源限制為 trust 的最小子集、實作成本低（`SettingsSource.layer` 已標記 managed／user／project）；managed／user 由使用者或企業管理員顯式配置，風險可接受。與 CC 的偏差記入〈CC 偏差紀錄〉；未來以獨立 REQ 引入 workspace trust 後可放寬為「trust 後允許」，屆時 AC-181-08 改寫。
- OQ-5（JWT 預檢）：**PM 2026-12-05 裁決：納入**——「輸出為 JWT 且 exp 已過 → 請求前重跑」（對齊 CC v2.1.246+）；AC-181-11 生效（SA-181）。
- OQ-6（`cmd`／Windows）：**Lead 2026-12-05 裁決**：ommd 現階段僅支援 Unix（`/bin/sh -c`）；`cmd /c` 分支標 N/A、不實作。依據：碼庫 shell 執行一律 `sh -c`（`crates/oh-my-moda-agent/src/tool/bash.rs`、skills、tests），無 `#[cfg(windows)]` 實作；Windows 非已承諾平台；cmd 的 quoting／跳脫規則與 sh 完全不同，未測試的路徑不出貨。`--help`／docs 聲明 apiKeyHelper 僅 Unix；未來支援 Windows 再補 FR-181-02 分支與對應 AC。
- OQ-7（managed 阻擋）：**PM 2026-12-05 無異議，記錄為 CC 偏差**：不引入 `forceLoginMethod`／`forceLoginOrgUUID`（moda 無 Anthropic 登入體系）；如需等價管控另案（SA-181）。

# 相依

- REQ-011-config-layers.md（settings 分層與 `env` 區塊處理）
- REQ-013-model-selection.md（`model.api_key` 與憑證鏈所在）
- REQ-016-debug.md／REQ-032-debug-file.md（debug log 管道）
- REQ-011 中 `--settings` 旗標語意

# 建議里程碑

PM 裁決（與 auth 相關，建議盡早；與 auto mode 里程碑無依賴）。未經 Lead 排程不得派工。

# CC 偏差紀錄

- OQ-4（來源限制）：CC 於 workspace trust 授權後即執行 project 層 helper；ommd 一律拒絕 project／project-local 層 `apiKeyHelper`（僅 managed／user 層可執行，含 `OMD_SETTINGS_FILE`）。理由：ommd 無 CC 式 workspace trust 機制；來源限制為 trust 的最小子集。未來以獨立 REQ 引入 workspace trust 後可放寬為「trust 後允許」，屆時 AC-181-08 改寫。（Lead 2026-12-05）
- OQ-6（執行平台）：CC 以系統 shell 執行（macOS/Linux `/bin/sh`、Windows `cmd`）；ommd 僅支援 Unix `/bin/sh -c`，`cmd /c` 分支不實作。理由：碼庫 shell 一律 `sh -c`、無 `#[cfg(windows)]` 實作；cmd 規則與 sh 不同且無測試；Windows 非已承諾平台。未來支援 Windows 再補 FR-181-02 分支與 AC。（Lead 2026-12-05）
- OQ-7（managed 阻擋）：不引入 `forceLoginMethod`／`forceLoginOrgUUID`（moda 無 Anthropic 登入體系）。（PM 2026-12-05 無異議）

# 變更紀錄
- 2026-12-23（SA；PM 裁決，D-145）：FR-181-08 的同名變數改為 settings `env` 優先於 shell；憑證鏈順位不變。

- 2026-12-05：初版（SA 巡檢；來源：code.claude.com/docs/en/settings-reference（`### apiKeyHelper`，2026-12-05 讀取）、authentication.md（Credential management／Authentication precedence，2026-12-05 讀取）、env-vars.md（`CLAUDE_CODE_API_KEY_HELPER_TTL_MS`，2026-12-05 讀取）、settings.md（settings 編輯即時生效，2026-12-05 讀取）；ommd 現況：`crates/oh-my-moda-config/src/settings.rs`（憑證鏈 `model.api_key`→`ANTHROPIC_AUTH_TOKEN`→`ANTHROPIC_API_KEY`→`MODA_API_KEY`）、`crates/oh-my-moda-model/src/{moda.rs（Bearer）, anthropic.rs（x-api-key）}`；與 CC 差異：ommd 無 OAuth 層）。
- 2026-12-05：PM 採用並登錄 backlog（SA-181，commit `afc14f8`，Priority Medium，依賴 REQ-011／013／016／032）。PM 裁決：OQ-2（TTL 沿用 CC 預設 5 分鐘）、OQ-3（401 與 403 皆觸發 helper 重跑）、OQ-5（納入 JWT exp 預檢，AC-181-11 生效）、OQ-7（不引入 forceLoginMethod／forceLoginOrgUUID，記錄為 CC 偏差，PM 無異議）。OQ-1／OQ-4／OQ-6 標【Lead 待裁決】。排序：SA-180 → D-016 → SA-181 → SA-177 → REQ-179；未經 Lead 排程不得派工。
- 2026-12-05：PM 核對 diff 指出缺口，補 AC-181-03b（403 對稱案例：fake server 先回 403 再回 200，helper 重跑、第二請求帶新 token）；401／403 路徑至此皆有驗收覆蓋。
- 2026-12-05：Lead 裁決（handoff/SA-181-ruling-lead.md）：OQ-1（逾時 30 秒、三次嘗試固定 100ms 不指數退避、上限三次；逾時以 wait_timeout 或等價機制 kill 子行程，計一次失敗，類別 timeout；NFR-181-05 建議值定案）、OQ-4（`apiKeyHelper` 僅 managed／user 層（含 `OMD_SETTINGS_FILE`）可執行；project／project-local 一律不執行＋stderr 一行警告＋`--debug-file` 記錄＋改走 FR-181-08 鏈下一順位）、OQ-6（僅 Unix `/bin/sh -c`；Windows `cmd /c` 標 N/A 不實作；`--help`／docs 聲明僅 Unix）。FR-181-02／FR-181-05／FR-181-07／FR-181-01／FR-181-11、NFR-181-05、AC-181-08 隨裁決調整；新增〈CC 偏差紀錄〉節（OQ-4／OQ-6／OQ-7）。OQ-1／OQ-4／OQ-6 全數裁決完畢；未經 Lead 排程不得派工。
