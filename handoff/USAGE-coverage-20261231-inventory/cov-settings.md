# usage.md 設定鍵涵蓋度

基準：原始碼 main（起始 d32c237c3，期間推進到 66a02d27a）。行號取自執行期間的 `docs/usage.md` 工作樹快照 `cov-usage-snap.md`；該檔同時有他人未提交的修改，套用時以「原文」比對，不要只看行號。

完整清單：同目錄 `cov-settings-inventory.tsv`。進行中任務段落：下列錨點均未落在指定任務主題內，無 SKIP 項目（依段落標題判斷）。

## (A) 缺漏（建議新增）

### A1 `skills.paths`、`skills.auto_load`

- 錨點：`docs/usage.md:5334`
- 原文：

~~~text
清單包含使用者技能（`~/.claude/skills/`）、專案技能（`.claude/skills/`）、自訂命令（`.claude/commands/`）與外掛技能（名稱為 `外掛:技能`）。每個技能一列：
~~~

- 新增（接在該行之後）：另可用設定 `skills.paths`（目錄清單，預設空）加入其他技能目錄，每個技能放在 `<目錄>/<名稱>/SKILL.md`；請寫絕對路徑（不展開 `~`）。`skills.auto_load`（預設 `true`）設為 `false` 時忽略 `skills.paths`，預設的技能目錄不受影響。
- 依據：skill_catalog/sources.rs:48-54、tool/skill/binding.rs:19（crates/oh-my-moda-agent/src）；v0.11.0-rc.3 已有 binding.rs 同一行

### A2 `context.autocompact`（舊鍵）

- 錨點：`docs/usage.md:3410`
- 原文：

~~~text
- 生效順序：即時指令 > 啟動旗標 `--autocompact` > 環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW` > settings `autoCompactWindow` > 舊鍵 `context.autoCompactWindow` > 預設 `auto`（整個上下文窗口）。
~~~

- 新增（接在該行之後）：舊鍵 `context.autocompact` 仍會讀取，優先序低於上述所有來源；值的格式與 `autoCompactWindow` 相同，未設定時為 `auto`。
- 依據：autocompact_window.rs:122-136；cli/src/setup.rs:303-305

### A3 `extraKnownMarketplaces`

- 錨點：`docs/usage.md:688`
- 原文：

~~~text
- `ommd plugin install <名稱>` 在 marketplace 找不到外掛時會報錯並以結束碼 1 結束，不會登記為已安裝。v0.10.0 以前（含）會誤登記，可用 `ommd plugin uninstall <名稱>` 移除（D-093）。
~~~

- 新增（接在該行之後）：v0.12.0 起，尚未出版：可在 `~/.ommd/settings.json` 的 `extraKnownMarketplaces` 登錄本機 marketplace，格式為 `{"<名稱>": {"source": {"source": "directory", "path": "<目錄>"}}}`（`source` 也可為 `file`，`path` 指向清單檔）；預設未登錄。它只用來確認外掛名稱存在，安裝只寫入登記，不會取得外掛檔案。
- 依據：known_marketplace.rs:10-45、install.rs:105-115；rc.3 的 is_plugin_in_marketplace 固定回傳 false（`git show v0.11.0-rc.3:.../commands/plugin/install.rs` 第 384 行附近）

### A4 `inferenceIdpOidc`

- 錨點：`docs/usage.md:2956`
- 原文：

~~~text
裝置管理登入（managed setting）支援企業裝置的受控登入流程，整合裝置管理與身分驗證機制。
~~~

- 新增（接在該行之後）：managed 設定 `inferenceIdpOidc` 填身分提供者的基底網址（預設未設；其他設定檔的值會忽略並警告）。以 `ommd auth login --method device` 或 `--device-code-flow` 登入時，ommd 呼叫 `<網址>/device/code` 與 `<網址>/device/token`。
- 依據：idp.rs:5-18、device_code_flow.rs:100-112；rc.3 已有
- 狀態：部分已涵蓋。工作樹的 usage.md 第 402 行已說明「僅 managed 生效、未設定為模擬」，勿重複。REQ-252 已於 main 重寫（SA-258），行為可能變更，插入前先確認排程。

### A5 `mcpServers.<名>.allowedCommands`

- 錨點：`docs/usage.md:1157`
- 原文：

~~~text
- 同時寫了 `command` 與 `url` 時，只使用該類型的欄位：遠端伺服器不會啟動 `command`，stdio 伺服器不會連線到 `url`。設定檔中沒有使用的欄位會保留。
~~~

- 新增（接在該行之後）：`--mcp-config` 檔的伺服器可設 `allowedCommands`（工具名稱清單，預設空＝不限制）；只有使用 `--restricted` 時生效，清單以外的工具呼叫會被拒絕。`.mcp.json` 與 user、local scope 的這個欄位不生效。
- 依據：agent/src/tool/mcp/mod.rs command_allowed；cli/src/commands/mcp/session_load.rs:234（scope 載入時清空）；rc.3 已有。scope 不生效一句只依 session_load::to_entry 推得，未實測

### A6 `modelPricing` 的 `…PerMillion` 別名

- 錨點：`docs/usage.md:3236`
- 原文：

~~~text
- 物件：各模型的倍率或單價，`*` 為其餘模型，例如 `{"<model>": {"input": 3, "output": 15, "cacheRead": 0.3, "cacheWrite": 3.75}, "*": 0.8}`。沒有寫的單價以 0 計，並印出警告。v0.12.0 起也接受 `cacheWrite5m`、`cacheWrite1h`。
~~~

- 新增（接在該行之後）：`input`、`output`、`cacheRead`、`cacheWrite` 也可寫成加上 `PerMillion` 後綴的名稱；兩者並存時以沒有後綴者為準。
- 依據：model_pricing/parse.rs（`rule` 函式的 `alias`）；rc.3 已有 PerMillion

## 只解析、沒有效果的鍵（不要寫成功能）

|鍵|依據|
|---|---|
|`keybindings.bindings`|`settings.keybindings` 除合併外沒有讀取端|
|`context.summary_length、context.preserve_remember`|只出現在 layer_merge/sections.rs:28-32|
|`checkpoint.enabled、max_checkpoints、cleanup_period_days`|只出現在 layer_merge/sections.rs:37-43；commands/checkpoint.rs:23 用常數 100|
|`vim.editorMode、vim.vimInsertModeRemaps`|只有 `ommd vim` 讀取並顯示|
|`statusLine.type`|沒有讀取端，任何值都照樣執行 command|
|`statusLine.hideVimModeIndicator`|沒有讀取端|
|`sandbox.certificateMasking.paths（含 certificate_masking）`|只有 `ommd sandbox` 狀態顯示與合併|
|`providers.<id>.name、models.<模型>.name`|model_access 不使用|
|`providers…capabilities.input、reasoning.effort`|model_access/custom.rs 只讀 reasoning.supported；ChatConfig.effort 未由設定填入|
|`permissions.block_writes_outside_working_directories`|執行限制的 block.rs:84 只讀 camelCase 鍵|

## (B) 說明有、程式不讀（或與程式不符）

### B1

- 錨點：`docs/usage.md:5227`
- 原文：

~~~text
- `permissions`：`defaultMode`、`prompts`、`denyInsteadOfPrompting`、`plansDirectory`、`block_writes_outside_working_directories` 逐鍵以 managed 為準。`allow`／`deny`／`ask` 會合併各層規則，managed 排在前面。
~~~

- 證據：PermissionsSettings 的 snake_case 欄位只在 layer_merge.rs:211 合併，沒有讀取端；實際限制由 block.rs:80-135 讀 `blockReads/WritesOutsideWorkingDirectories`，任一層為 true 即生效。
- 建議：自清單刪除 `block_writes_outside_working_directories`，另加一句：「`blockReadsOutsideWorkingDirectories`、`blockWritesOutsideWorkingDirectories` 任一層設為 `true` 即生效。」

### B2

- 錨點：`docs/usage.md:2304`
- 原文：

~~~text
檢查點設定透過 `settings/checkpoint.rs` 的 `CheckpointSettings` 區段載入（enabled、max_checkpoints、cleanup_period_days）。restore_files 會跳過 symlink 與 hard link（顯示 skipped 警告），寫入錯誤會立即回傳，不靜默吞掉。
~~~

- 證據：`.checkpoint` 只有合併程式引用；commands/checkpoint.rs:23 的上限是常數。
- 建議：第一句改為：「`checkpoint` 設定區段（`enabled`、`max_checkpoints`、`cleanup_period_days`）目前沒有作用。」後半句保留。2300 行的「超過時依清理週期移除最舊」未核對實作，需一併複查。

### B3

- 錨點：`docs/usage.md:3053`
- 原文：

~~~text
- `hideVimModeIndicator`（布林）：隱藏內建 `-- INSERT --` 指示，預設 false。
~~~

- 錨點：`docs/usage.md:3065`
- 原文：

~~~text
    "hideVimModeIndicator": true
~~~

- 證據：`hide_vim_mode_indicator` 在 settings/statusline.rs 以外沒有引用。
- 建議：3056 改為「`hideVimModeIndicator`（布林）：目前沒有作用。」；3068 自範例刪除（並移除 3067 行尾逗號）。

### B4

- 錨點：`docs/usage.md:4609`
- 原文：

~~~text
**已知限制：Vim mode 目前沒有作用（SA-097，尚無修正版）。** 編輯引擎尚未接上輸入列。設定 `editorMode: "vim"` 或使用 `ommd vim` 後，輸入列的按鍵行為不變。
~~~

- 證據：鍵在 `vim` 區段內（settings/vim.rs:18、settings.rs 的 `vim` 欄位），頂層 `editorMode` 不會被讀取。
- 建議：`editorMode: "vim"` 改為 `vim.editorMode: "vim"`。另：commands/vim.rs:55、60 的 CLI 提示寫 `vim.editor_mode`，是程式字串錯誤，須另開缺陷。

### B5

- 錨點：`docs/usage.md:5199`
- 原文：

~~~text
- **停用**：使用者、專案與 `--settings` 的 hooks、狀態列；外掛（含 `--plugin-dir`）；技能；設定檔中的 `keybindings`；自訂輸出樣式。v0.12.0 起（尚未出版）另停用：各層與子目錄的 `AGENTS.md`；自訂命令與代理；`--agents`（不驗證內容）；所有 MCP 伺服器；執行結束後的自動記憶。
~~~

- 證據：`keybindings` 設定鍵沒有任何效果，「停用」與 5206 的敘述無實際差異（5238 的合併敘述同）。
- 建議：低優先：自停用清單刪除「設定檔中的 `keybindings`；」。

### B6

- 錨點：`docs/usage.md:2162`
- 原文：

~~~text
- `ommd auth login [--provider <provider>]`：TTY 下以 echo-disabled 提示讀取 API 金鑰並設 5 分鐘逾時；非 TTY 讀 stdin 一行；不提供以命令列參數傳入金鑰；再次登入同一 provider 覆寫既有憑證；憑證寫入 `~/.ommd/.credentials.json`（檔案 0600、目錄 0700、temp file + rename）。`--method oauth|device` 第一階段僅支援 api-key，印訊息並 exit 1。
~~~

- 證據：非設定鍵的附帶發現：`--method device` 已實作（commands/auth/login.rs:38-40、86-100），只有 `oauth` 會報錯；rc.3 的 login.rs 也有。
- 建議：末句改為：「`--method oauth` 尚未支援，印訊息並以結束碼 1 結束；`--method device` 見「裝置管理登入」。」
