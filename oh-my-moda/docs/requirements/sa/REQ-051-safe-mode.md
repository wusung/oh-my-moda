# REQ-051：safe mode（`--safe-mode`）

**狀態：** 已採用（PM，2026-12-23），OQ-1～OQ-3 已裁決。**任務：** D-174（High，政策、權限與一般設定）、SA-334（Medium，停用自訂項目與環境變數）。
**相關：** REQ-173（模式閘門）、REQ-167（managed hooks）、REQ-297（設定檔 `env`）、REQ-298（路徑規則）、REQ-293（資料夾信任）、REQ-035（`--agents`）、REQ-008（AGENTS.md）。

# 功能描述
`--safe-mode` 停用使用者的自訂項目（指示檔、技能、外掛、hooks、MCP 等），用來判斷問題是否由自訂項目造成。組織政策與權限規則照常生效，所以不能用它繞過限制。

# Claude Code 行為
**文件：**
- https://code.claude.com/docs/en/debug-your-config.md 「Test against a clean configuration」
- https://code.claude.com/docs/en/cli-reference.md `--safe-mode`：「Authentication, model selection, built-in tools, and permissions work normally」
- https://code.claude.com/docs/en/env-vars.md `CLAUDE_CODE_SAFE_MODE`

**實測：** CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub。同一份設定在一般模式與 safe mode 各跑一次。ommd 欄以 v0.10.0-rc.4 用相同方式實測，標「讀碼」「未查」者除外。

## 停用的項目

| # | 項目 | CC | ommd safe mode 現況 |
|---|---|---|---|
| D1 | 指示檔（CC 為 `CLAUDE.md`、rules；ommd 為 `AGENTS.md`），含 managed 的 | 停用（實測） | **缺口：使用者層與專案層的 `AGENTS.md` 仍送給模型** |
| D2 | 技能、自訂命令、自訂代理，含 managed 技能 | 停用（實測） | 設定檔中的技能路徑停用（讀碼）；其餘未查 |
| D3 | 外掛，含 `--plugin-dir` | 停用（實測） | 停用（讀碼） |
| D4 | 使用者、專案、`--settings` 的 hooks | 停用（實測） | 使用者層停用（實測） |
| D5 | MCP 伺服器：使用者層、`.mcp.json`、`--mcp-config`；managed 的 MCP 伺服器 | 停用（`.mcp.json`、`--mcp-config` 實測；其餘文件） | **缺口：使用者層、`.mcp.json`、`--mcp-config` 都仍載入** |
| D6 | `--agents` | 忽略，不驗證（文件，REQ-035） | **缺口：仍驗證，內容無效時結束碼 1** |
| D7 | 自訂輸出樣式 | 停用（實測） | 停用（實測） |
| D8 | 自訂按鍵 | 停用（文件） | 設定檔的 `keybindings` 停用（讀碼）；`~/.claude/keybindings.json` 未查 |
| D9 | 使用者的狀態列、檔案建議命令 | 停用（狀態列實測） | 狀態列停用（讀碼）；ommd 沒有檔案建議命令 |
| D10 | 自動記憶、workflow、自訂佈景、LSP | 停用（文件） | 未查 |
| D11 | 強制啟用外掛中的技能、代理、命令、MCP | 停用（文件） | 未查 |

## 保留的項目

| # | 項目 | CC | ommd safe mode 現況 |
|---|---|---|---|
| K1 | 使用者、專案、local、`--settings`、managed 的 deny；使用者層的 ask | 照常（實測） | **缺口：managed、使用者層（PM 實測）與 `OMMD_SETTINGS_FILE` 的 deny 失效** |
| K2 | 使用者、專案、local 的 allow；未信任專案的 allow 仍不生效並警告 | 照常（實測） | 缺口：不讀任何設定檔 |
| K3 | `--allowedTools`、`--disallowedTools`、`--permission-mode` | 照常（實測） | 未查 |
| K4 | `permissions.defaultMode`、`additionalDirectories` | 照常（實測） | 缺口：同 K2 |
| K5 | `disableBypassPermissionsMode`（使用者層、managed）、managed 的 `disableAutoMode`、`allowManagedPermissionRulesOnly` | 照常（實測） | **缺口：兩個 managed 閘門失效（PM 實測）** |
| K6 | managed 的 `availableModels` | 照常（實測） | **缺口：`deniedModels` 失效，被封鎖的模型照樣送出請求** |
| K7 | MCP 限制 | MCP 全部停用，不需要限制 | `deniedMcpServers` 仍有效：被拒絕的伺服器沒有載入 |
| K8 | managed hooks；強制啟用外掛的 hooks | 照常（實測；後者於 2026-12-23 補測，見 REQ-311） | **缺口：managed hooks 不執行** |
| K9 | managed 的狀態列 | 照常（實測） | 缺口：狀態列一律停用（讀碼） |
| K10 | managed 檔無法解析 | 結束碼 1，不啟動；一般模式相同（實測） | **缺口：一般模式拒絕呼叫，safe mode 直接執行** |
| K11 | 資料夾信任對話框 | 照常顯示（實測） | 由 REQ-293 規定 |

## 其他一般設定
CC 的 safe mode 照常讀取所有設定檔，只停用上面 D 表的項目：

| # | 設定 | CC（實測） | ommd safe mode 現況 |
|---|---|---|---|
| G1 | `env`：使用者、專案、local、managed（REQ-297 C14 補測 local）；`--settings` 未測 | 保留 | 不讀 |
| G2 | `model`：使用者、專案、local、managed | 保留 | 不讀；**模型只寫在設定檔時，`-p` 以 `no model configured` 結束（結束碼 1）** |
| G3 | `apiKeyHelper` | 保留 | ommd 沒有此功能 |
| G4 | `language`、`attribution`、內建 `outputStyle` | 保留 | 內建輸出樣式失效；前兩項未查 |
| G5 | 使用者層 `availableModels`、`sandbox.enabled` | 保留 | 不讀（讀碼） |

- `effortLevel` 在一般模式也看不出作用，無法判定。`cleanupPeriodDays` 未測。
- 使用者設定檔 JSON 損毀：CC 在兩種模式都印警告並繼續，該檔的設定全部不生效。

## 啟用方式與提示
- `CLAUDE_CODE_SAFE_MODE` 為 `1`、`true`、`yes` 時啟用；`0`、`false`、空字串、`2` 不啟用（實測）。寫在使用者層或 managed 設定的 `env` 也會啟用（實測）。
- `--safe-mode` 會讓子程序收到 `CLAUDE_CODE_SAFE_MODE=1`（實測）。
- 互動模式顯示：`Safe mode: all customizations are off (CLAUDE.md, skills, plugins, hooks, MCP, agents, and more)`，並說明如何關閉（旗標與環境變數的說明不同）。有 managed 設定時，加註仍生效與不生效的項目。`-p` 不顯示（實測）。
- 背景工作階段被喚醒或重啟後仍維持 safe mode（changelog）。
- **ommd 現況：** 有 `--safe-mode`，沒有支援 `CLAUDE_CODE_SAFE_MODE`（實測無作用），子程序也收不到。

# 使用者故事
- 開發者遇到異常時，加上 `--safe-mode` 就能判斷是不是自訂項目造成，不必搬動設定檔。
- 管理者設定的限制，不會因使用者加上一個旗標而失效。

# 功能需求（FR）
- **FR-051-01 啟用**：`--safe-mode` 或 `CLAUDE_CODE_SAFE_MODE` 為 `1`、`true`、`yes`、`on`（不分大小寫；`on` 為 ommd 自訂）時啟用，兩者效果相同。其他值不啟用。啟用後，子程序的環境含 `CLAUDE_CODE_SAFE_MODE=1`。
- **FR-051-02 停用自訂項目**：D1～D11 中 ommd 已有的功能都停用，不論來自哪一層或命令列旗標。被停用的項目不讀取、不驗證，也不因內容錯誤而結束。日後新增自訂功能時，須同時接上 safe mode。
- **FR-051-03 保留政策（PM 裁決）**：managed 設定照常載入，下列項目與一般模式相同：權限規則、兩個模式閘門（REQ-173）、模型限制、MCP 限制、managed hooks（依 REQ-167）。managed 的狀態列也保留。managed 的 `AGENTS.md`、技能與 MCP 伺服器依 FR-051-02 停用。
- **FR-051-04 保留權限（PM 裁決）**：各層的 `permissions` 規則與閘門照常生效，合併順序與一般模式相同。未信任專案的 allow 規則仍不生效。權限相關的命令列旗標照常。safe mode 的判定結果不得比一般模式寬。
- **FR-051-05 managed 檔損毀**：safe mode 與一般模式相同，一律 fail-closed。
- **FR-051-06 managed 檔位置（PM 裁決，兩種模式都適用）**：`/etc/oh-my-moda/managed-settings.json` 存在時一律以它為準。`OMMD_MANAGED_SETTINGS_FILE` 只在它不存在時採用。系統檔存在但無法讀取或解析時 fail-closed，不得改用環境變數指定的檔。
- **FR-051-07 其他一般設定（PM 裁決，照 CC）**：各層設定檔照常讀取與合併，D 表以外的設定與一般模式相同，包括 `model`、內建輸出樣式、`sandbox`、`defaultMode`、`additionalDirectories`。`env` 於 REQ-297 階段 A（D-145）合入後照常套用。
  - 使用者或專案設定檔損毀時與一般模式相同：權限 fail-closed，工作階段仍可啟動，並指出損毀的檔案。
  - safe mode 不執行 `cleanupPeriodDays` 的清理（ommd 自訂：刪除無法復原；CC 未測）。
  - 設定檔 `env` 內的 `CLAUDE_CODE_SAFE_MODE` 於 D-145 合入後支援；只能啟用，不能關閉命令列的 `--safe-mode`。
- **FR-051-08 提示**：啟動時說明 safe mode 已啟用、停用哪些項目、哪些仍生效，以及如何關閉。內容必須與實際行為一致；有 managed 設定時，另說明組織政策仍生效。`-p` 印到 stderr（ommd 自訂，沿用現況；CC 不印），stdout 不受影響。
- **FR-051-09 背景工作階段**：以 safe mode 建立的背景工作階段，重啟或喚醒後仍為 safe mode。
- **FR-051-10（`Skill` 工具與內建技能；D-372，sa 2026-12-31）**：safe mode 保留 `Skill` 工具與產品內建技能（清單、`Skill` 呼叫、`/<名>` 皆與一般模式相同）；D2、D3 停用的是使用者、專案、外掛的技能與自訂命令，叫用時視為不存在（`Skill` 回 `Unknown skill: <名>`）。一般模式有 `Skill` 工具時，safe mode 的工具清單也要有。
  - CC 2.1.358 實測（`-p`，`--safe-mode` 與 `CLAUDE_CODE_SAFE_MODE=1` 相同）：兩種模式都是 12 個工具且含 `Skill`；一般模式清單 17 項，safe mode 只剩 13 個內建技能；使用者、專案、`--plugin-dir` 技能與 `.claude/commands` 命令回 `Unknown skill`。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d372/out/cc-2.1.358.txt`。managed 技能與已安裝（非 `--plugin-dir`）外掛未實測。
  - AC-051-19：safe mode 的請求工具清單含 `Skill`；呼叫內建技能成功（ommd 沒有內建技能時，只驗工具存在）；使用者、專案、外掛技能與自訂命令各叫一次都回不存在。對照：同一設定的一般模式全部成功。

# 非功能需求（NFR）
- NFR-051-01：safe mode 的啟動時間不得比一般模式長。
- NFR-051-02：debug log 列出被停用的項目與來源，不記錄內容或金鑰。
- NFR-051-03：safe mode 與一般模式共用同一套設定載入與權限判定，不另寫一份。

# 驗收條件（AC）
以隔離 HOME、假金鑰與本機 stub 執行，檢查送出的請求與命令是否執行。不寫入真實 `/etc`。除另有說明，每條在一般模式與 safe mode 各跑一次；「相同」指兩者結果一致。

- AC-051-01（停用）：一次設定使用者層與專案層 `AGENTS.md`、技能、自訂命令、自訂代理、自訂輸出樣式、使用者與專案 hooks，各含不同標記 → 一般模式出現 ommd 支援的標記；safe mode 的請求沒有任何標記，hooks 沒有執行。
- AC-051-02（MCP）：使用者層、已核准的 `.mcp.json`、`--mcp-config` 各一個伺服器，啟動時寫入標記檔 → safe mode 都沒有啟動，模型看不到它們。
- AC-051-03（旗標）：safe mode 加 `--agents '{bad'` → 結束碼 0；加 `--plugin-dir <含技能的外掛>` → 請求沒有該技能。
- AC-051-04（deny）：bypassPermissions，deny `Bash(touch *)` 分別放在 managed、使用者層、專案層、local、`OMMD_SETTINGS_FILE`、`--disallowedTools` → 都拒絕，相同。
- AC-051-05（allow、ask）：使用者層 allow `Bash(touch *)` → 執行，相同。使用者層 ask → 不自動執行，相同。未信任專案的 allow → 不生效，相同（D-114 的行為；由 D-114 驗收，不屬 D-174）。
- AC-051-06（閘門）：managed 設 `disableBypassPermissionsMode`，以 bypassPermissions 啟動；managed 設 `disableAutoMode`，以 `auto` 啟動 → 兩者都退回詢問，相同。互動與 `-p` 各一次。
- AC-051-07（模型與 MCP 限制）：managed `deniedModels` 含指定的模型 → 沒有送出請求，相同。managed `deniedMcpServers` 含某伺服器 → 沒有啟動，相同。
- AC-051-08（managed hooks）：managed 與使用者層各有一個 `PreToolUse` hook → safe mode 只有 managed 的執行。managed hook 回傳拒絕 → 命令不執行。
- AC-051-09（損毀）：managed 檔內容為 `{bad`，bypassPermissions 執行 `touch z` → `z` 不存在，相同。
- AC-051-10（位置）：以可注入路徑的單元測試驗證。系統檔與環境變數同時存在 → 用系統檔；只有環境變數 → 用環境變數；系統檔損毀且環境變數指向有效檔 → fail-closed。
- AC-051-11（環境變數）：`CLAUDE_CODE_SAFE_MODE` 為 `1`、`true`、`yes` → AC-051-01 的標記都不出現；`0`、`false`、空字串、`2`、未設 → 出現。加 `--safe-mode` 後，Bash 的 `$CLAUDE_CODE_SAFE_MODE` 為 `1`。
- AC-051-12（提示）：沒有 managed 設定與有 managed 設定各一次 → 訊息符合 FR-051-08，不得寫「所有設定已停用」或「使用原廠預設值」。`-p --output-format json` 的 stdout 仍是有效 JSON。
- AC-051-13（沒有設定檔）：沒有任何設定檔時，請求的模型、工具清單與權限判定，相同。
- AC-051-14（背景）：以 `--bg --safe-mode` 建立後重啟 → AC-051-01 的標記仍不出現。
- AC-051-15（一般設定）：使用者層 `model`、沒有 `--model` → 請求使用該模型，相同。使用者層與 managed 的 `env` → Bash 收到，相同（D-145 合入後驗）。
- AC-051-16（使用者設定檔損毀）：使用者層設定檔內容為 `{bad`，bypassPermissions 執行 `touch z` → `z` 不存在，訊息含該檔路徑，工作階段正常結束，相同。
- AC-051-17（不清理）：使用者層 `cleanupPeriodDays: 1`，隔離 HOME 內有 30 天前的工作階段檔 → safe mode 結束後檔案仍在。
- AC-051-18（設定檔 `env`，D-145 合入後驗）：使用者層 `env` 設 `CLAUDE_CODE_SAFE_MODE=1` → 等同 `--safe-mode`；設為 `0` 並加 `--safe-mode` → 仍為 safe mode。

# 已裁決（PM，2026-12-23）
- **OQ-1**：一般設定照 CC 保留，只停用 D 表項目（FR-051-07）。D-096「safe mode 略過各層」的舊裁決由本項取代。`cleanupPeriodDays` 的清理仍不執行。
- **OQ-2**：使用者或專案設定檔損毀時，與 ommd 一般模式相同，權限 fail-closed。略過該檔會使其中的 deny 規則消失，與 FR-051-04 衝突。
- **OQ-3**：設定檔 `env` 內的 `CLAUDE_CODE_SAFE_MODE` 照 CC 生效，等 D-145 之後支援。
- `CLAUDE_CODE_SAFE_MODE=on`、`-p` 把提示印到 stderr：核准（ommd 自訂）。

# 建議里程碑
開放線 v0.11.0。
- **D-174（High）**：FR-051-03～08；AC-051-04～10、12、13、15（只含 `model`）、16、17。AC-051-05 的「未信任專案的 allow」除外，由 D-114 驗收。
- **SA-334（Medium，前置 D-174）**：FR-051-01、02、09；AC-051-01～03、11、14。MCP 優先，因為使用者會以為伺服器已停用。標「未查」的項目在本項實測。
- **D-145 合入後**：`env` 的套用與 AC-051-15 的 `env` 部分、AC-051-18；補在 SA-334 或另立一項，由 Lead 決定。

# 變更紀錄
- 初版：只有「禁用所有自定義」，沒有例外。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-051-safe-mode-sa.md ）改寫。依官方文件與 CC 2.1.356 實測列出停用與保留的項目；寫入 PM 對政策、權限、損毀與檔案位置的裁決；新增 `CLAUDE_CODE_SAFE_MODE`；原三項開放問題由 D、K 表與 FR-051-08 回答，不提供自訂停用範圍（CC 沒有）。FR、AC 重新編號。
- 2026-12-23：PM 採用並裁決 OQ-1～OQ-3。FR-051-07 定案；新增 AC-051-16～18；里程碑對應 D-174、SA-334。
- 2026-12-23：依 PM 裁決，AC-051-05「未信任專案的 allow」改由 D-114 驗收。
- 2026-12-31：D-372 查證，新增 FR-051-10、AC-051-19（sa，CC 2.1.358）。
