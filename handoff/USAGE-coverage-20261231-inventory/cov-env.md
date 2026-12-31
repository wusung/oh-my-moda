# 環境變數覆蓋檢查（main 原始碼 對 docs/usage.md）

清單：`cov-env-inventory.tsv`。版本標示以 `git grep v0.11.0-rc.3` 查證。

## (A) 使用者可設定但 docs/usage.md 缺漏

### 1. OMMD_NO_PROGRESS_LIMIT（rc.3 有讀）

錨點 `docs/usage.md:866`，原文：

````
- 連續相同工具呼叫觸發 no-progress 中止時，同樣先收尾再結束（`subtype: "error_during_execution"`）。
````

在該行之後新增：

> - 連續相同工具呼叫達 3 次即觸發 no-progress 中止；可用環境變數 `OMMD_NO_PROGRESS_LIMIT`（1 以上的整數）調整。無效值會在 stderr 警告並採預設值 3。

### 2. OMMD_DEFAULT_SONNET_MODEL、ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL（rc.3 有讀）

錨點 `docs/usage.md:5118`，原文：

````
- `--model` 與 `--config` 的 `model` 也會展開別名：`--model opus` 改用 `OMMD_DEFAULT_OPUS_MODEL` 指定的模型；變數沒有設定時維持 `opus`。
````

在該行之後新增：

> - `sonnet`、`haiku` 別名同樣分別改用 `OMMD_DEFAULT_SONNET_MODEL`、`OMMD_DEFAULT_HAIKU_MODEL`，預設皆未設定。舊名 `ANTHROPIC_DEFAULT_OPUS_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL`、`ANTHROPIC_DEFAULT_HAIKU_MODEL` 在對應新名未設定時採用，並印一次棄用警告。

### 3. CLAUDE_CODE_GOAL_CHECKIN_MINUTES（rc.3 有讀）

錨點 `docs/usage.md:2675`，原文：

````
`ommd /goal <條件>` 設定、查看或清除目標條件（別名 stop/off/reset/none/cancel）。空條件回傳「Goal condition must not be empty.」、超過 4,000 字元回傳「Goal condition too long (max 4000 characters).」；設定後介面層分別印出對應訊息。`handle_input_line` 在助手輸出結束後評估目標條件，傳入「條件＋完整對話」歷史快照；評估器僅從對話判斷且不呼叫工具，呼叫失敗時保留 goal 並回錯誤，不誤判為 Impossible。
````

在該行之後新增：

> 目標在等待背景工作時，預設 30 分鐘後主動回報進度（check-in），之後間隔加倍（上限為首次的 4 倍），每個目標最多 3 次。環境變數 `CLAUDE_CODE_GOAL_CHECKIN_MINUTES` 可調整首次間隔（分鐘）；`0` 停用 check-in 與目標回合失敗後的自動重試。

插入時在錨點後空一行，作為獨立段落。

### 4. OMMD_RESTRICTED、CLAUDE_CODE_RESTRICTED（v0.12.0 起）

錨點 `docs/usage.md:249`，原文：

````
> **已知限制（v0.8.0～v0.11.x，v0.12.0 起修正，尚未出版）：`--tools` 與 `--restricted` 不能限制工具。** 設定檔的 `tools` 只在 `-p` 有效，互動模式仍可使用 Bash、Write、Edit 等工具。v0.12.0 起工具限制在互動模式、`-p` 與子代理都生效；`--restricted` 只部分實作，仍不要當成安全限制使用（SA-017、SA-050）。
````

在該行之後新增：

> 
> v0.12.0 起（尚未出版），也可在啟動 ommd 的環境設 `OMMD_RESTRICTED=1` 或 `CLAUDE_CODE_RESTRICTED=1` 啟用受限模式（等同 `--restricted`）。預設未啟用，只認 `1`；設定檔的 `env` 不能啟用或關閉。

### 5. OMMD_SIMPLE、CLAUDE_CODE_SIMPLE（v0.12.0 起）

錨點 `docs/usage.md:249`，原文：

````
> **已知限制（v0.8.0～v0.11.x，v0.12.0 起修正，尚未出版）：`--tools` 與 `--restricted` 不能限制工具。** 設定檔的 `tools` 只在 `-p` 有效，互動模式仍可使用 Bash、Write、Edit 等工具。v0.12.0 起工具限制在互動模式、`-p` 與子代理都生效；`--restricted` 只部分實作，仍不要當成安全限制使用（SA-017、SA-050）。
````

在該行之後新增：

> 
> v0.12.0 起（尚未出版），環境變數 `OMMD_SIMPLE=1` 或 `CLAUDE_CODE_SIMPLE=1` 等同 `--bare`（裸模式：不自動載入指示檔，內建工具最多為 Bash、Read、Edit）。預設未啟用。

與第 4 項同一錨點，依序插入兩段。usage.md 沒有 `--bare` 專節。

### 6. CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS／MAX_DELAY_MS（v0.12.0 起）

錨點 `docs/usage.md:4453`，原文：

````
- `CLAUDE_CODE_MAX_RETRIES` 可調整次數，須為正整數，大於 15 以 15 計；其他值在啟動時報錯。
````

在該行之後新增：

> - v0.12.0 起（尚未出版）：529 與串流 `overloaded_error` 的退避可用 `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`（預設 500，合法 500～32000）與 `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`（預設 32000，合法 32000～300000）調整，單位為毫秒。無效值在 stderr 警告並採預設值。

### 7. OMMD_UPDATE_PACKAGE_MANAGER（rc.3 有讀）

錨點 `docs/usage.md:1791`，原文：

````
- 以套件管理器安裝時，只顯示該套件管理器的更新指令。
````

在該行之後新增：

> - 套件打包者可設 `OMMD_UPDATE_PACKAGE_MANAGER=<套件管理器名稱>`，讓 `ommd update` 視為由該套件管理器安裝，只顯示其更新指令。預設未設定，由執行檔路徑推斷。

程式註解寫「測試與部署標記」，是否列為公開設定需確認。注意：未設定 `OMMD_UPDATE_ENDPOINT` 時是否會走到安裝方式偵測未驗證。

## (B) 說明有、程式沒有讀（或與程式不符）

### B1. OMMD_TELEPORT_KEY

`docs/usage.md:243` 原文：

````
載入指定的會話（需先透過 `ommd --teleport` 建立新會話或環境變數 `OMMD_TELEPORT_KEY` 驗證）。此功能用於在終端機間傳遞會話狀態。
````

- 證據：`git grep -i teleport_key -- oh-my-moda` 排除 .md 後無結果；`cli/src/app.rs:615-660` 的 `--teleport` 只由本機 SessionStore 解析目標。
- 建議：改為「載入本機已存在的指定會話；不帶 ID 時載入最近使用的會話。」刪除金鑰驗證的敘述。

### B2. CLAUDE_CODE_RETRY_WATCHDOG

`oh-my-moda/docs/usage.md:322` 原文：

````
未啟用 `CLAUDE_CODE_RETRY_WATCHDOG` 的預設重試模式下，529 過載與串流 `overloaded_error` 的退避可用下列環境變數調整；其他錯誤（429、503 等）不受影響，抖動、重試次數與 `Retry-After` 規則不變。無效值（非純數字或超出合法範圍）視為未設定，採預設值，並在 stderr 印一行含變數名、實際值與合法範圍的警告，不截斷、不影響結束碼。
````

- 證據：crates 原始碼無此名稱；只有 `tests/acceptance/D-106.sh:2` 與 REQ-168 提到。
- 建議：開頭「未啟用 `CLAUDE_CODE_RETRY_WATCHDOG` 的預設重試模式下，」整句刪除，改為「529 過載與……」。

### B3. OMMD_HISTORY_BUDGET 預設值（變數有讀，行為不符）

`oh-my-moda/docs/usage.md:301` 原文：

````
續接既有會話（`--resume`/`--continue`/`-c`）時，若儲存的對話超過歷史注入預算，最舊的回合會被整個捨棄，僅保留最近的回合。預設預算為 `min(視窗 × 50%, 32_000)` token（上限 32,000）。
````

- 證據：`agent/src/history.rs:254-280`：未設定、`0`、無效值皆為不限制（無效值另警告）。根目錄 `docs/usage.md:3384` 已寫 v0.12.0 起不限制。
- 建議：在該段加註「v0.12.0 起（尚未出版）預設不限制」；同節下方「非法值會回退預設」同步改為「v0.12.0 起非法值視為不限制」。

### B4. OMMD_INTERRUPT_DIR 歸類（次要）

`docs/usage.md:531` 原文：

````
- ommd 自己設定的：`OMMD_SESSION_ID`、`OMMD_NONINTERACTIVE`、`OMMD_SCRATCHPAD_DIR`、`OMMD_INTERRUPT_DIR`、`OMMD_SKILL_DIR`、`OMMD_SKILL_NAME`、`OMMD_BG_*`
````

- 證據：原始碼只讀取（`cli/src/turn_interrupt/stop_request.rs`），沒有任何 `set_var`／`.env` 寫入；不能寫在設定檔 `env` 的部分屬實（`config/src/settings_env/blocked.rs`）。
- 建議：從「ommd 自己設定的」清單移出，改列「ommd 內部使用的目錄」。

## 備註

- 只出現在拒絕清單（`settings_env/blocked.rs`、`mcp_expand/credential_names.rs`）的名稱視為「未讀取」，未列入 TSV（例：`CLAUDE_CODE_REMOTE`、`CLAUDE_CODE_OAUTH_TOKEN`、`ANTHROPIC_FOUNDRY_API_KEY`）。
- 範圍外未列：`CLAUDE_PLUGIN_*`、`CLAUDE_PROJECT_DIR`、`MODA_*`、`OMD_*` 舊名（清單見 `config/src/env.rs` `LEGACY_NAMES`）。
- 名稱由使用者決定的讀取（`providers.*.env`、MCP `${VAR}`）無法列舉。
- 涉及 SKIP 任務段落的建議：無。
