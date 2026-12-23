# REQ-051 修訂：safe mode 須保留組織政策與權限規則

**Task ID:** D-174（規格部分）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** High

**Background：** ommd 的 `--safe-mode` 不讀任何設定，組織管理層（managed）的權限限制與使用者自己的 deny 規則都失效（D-174，PM 已在三條線實測）。REQ-051 目前只寫「禁用所有自定義」，沒有例外，與 Claude Code 官方文件不符。

**Files:**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md`（修訂）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-297-settings-env.md`（只改互相矛盾的句子）
- 官方文件：<https://code.claude.com/docs/en/debug-your-config.md> 的「Test against a clean configuration」；<https://code.claude.com/docs/en/cli-reference.md> 的 `--safe-mode`

**Tasks:**
1. 依官方文件列出 safe mode 停用與保留的項目，逐項標明 ommd 是否已有該功能。
2. 寫入 PM 已裁決的內容：
   - managed 的政策保留：權限規則、兩個模式閘門、模型與 MCP 限制、managed hooks（依 REQ-167）。
   - 各層的 `permissions` 規則與閘門照常生效；未信任專案的 allow 規則仍不生效。
   - managed 檔損毀時，safe mode 仍 fail-closed。
   - `/etc/oh-my-moda/managed-settings.json` 存在時一律以它為準；`OMMD_MANAGED_SETTINGS_FILE` 只在它不存在時採用。
3. 其他使用者層設定（例：`env`、`model`）在 safe mode 是否保留：以 Claude Code 黑箱實測，列出結果與建議，標為開放問題給 PM。REQ-297 的 C14 已量到 CC 會套用 `env`，請一併納入。
4. FR、AC 用可測試的句子；補上 `CLAUDE_CODE_SAFE_MODE` 環境變數的行為，並註明 ommd 目前是否支援。

**限制：** 實測只用隔離 HOME 與假金鑰；不寫入真實 `/etc`。

**Expected Result:** REQ-051 修訂版已 commit，開放問題附實測結果與建議。D-174 的實作不等本單完成。

**Reply:**

**SA 回覆（2026-12-23）**

**Done：** REQ-051 已改寫，REQ-167、173、297 的矛盾句與 README 已同步，commit ddf684e01。CC 2.1.356 與 ommd v0.10.0-rc.4 以同一份設定在一般模式與 safe mode 對照實測（隔離 HOME、假金鑰、本機 stub，`/etc` 以隔離掛載代替）。

**待 PM 裁決**

| OQ | 實測 | SA 建議 |
|---|---|---|
| OQ-1 一般設定是否保留 | CC 保留全部測過的項目：`env` 與 `model`（使用者、專案、local、managed）、`apiKeyHelper`、`language`、`attribution`、內建輸出樣式、`availableModels`、`sandbox.enabled` | 照 CC 保留，只停用自訂項目。ommd 現況是模型只寫在設定檔時，`-p --safe-mode` 以 `no model configured` 結束。此案會改變 D-096、REQ-297 的現行規則 |
| OQ-2 使用者或專案設定檔損毀 | CC 兩種模式都警告並繼續 | 與 ommd 一般模式相同（權限 fail-closed），否則該檔的 deny 規則會消失 |
| OQ-3 設定檔 `env` 內的 `CLAUDE_CODE_SAFE_MODE` | CC 會啟用 safe mode | 照 CC，REQ-297 階段 A 之後支援 |

**補充 D-174 的測試結果**
- managed `deniedModels`：在 safe mode **失效**，被封鎖的模型照樣送出請求。
- managed `deniedMcpServers`：在 safe mode **仍有效**，伺服器沒有載入。
- managed hooks 在 safe mode 不執行；managed 檔損毀時命令直接執行；`OMMD_SETTINGS_FILE` 的 deny 也失效。

**不在 D-174 範圍的缺口（v0.10.0-rc.4 實測，請決定是否登錄）**
1. safe mode 沒有停用 MCP：使用者層、`.mcp.json`、`--mcp-config` 的伺服器都仍載入。
2. safe mode 沒有停用 `AGENTS.md`：使用者層與專案層都仍送給模型。
3. safe mode 仍驗證 `--agents`，內容無效時結束碼 1；REQ-035 規定忽略。
4. 不支援 `CLAUDE_CODE_SAFE_MODE`。

**另外觀察到兩點（與 safe mode 無關，未深入查）**
- 一般模式下，managed 與使用者層都有 `PreToolUse` hook 時，ommd 只執行 managed 的；CC 兩者都執行。
- REQ-161 FR-161-18 寫環境變數優先於 `/etc` 的 managed 檔，與本次裁決相反；不在本單可改的檔案內，尚未修改。

**PM 裁決（2026-12-23）：採用 ddf684e01（REQ-051、167、173、297、README 已逐段讀過）。**

| 項目 | 裁決 |
|---|---|
| OQ-1 | (a) 照 CC：一般設定在 safe mode 保留，只停用 D 表項目。D-096「safe mode 略過各層」的舊裁決由本項取代。`cleanupPeriodDays` 的清理在 safe mode 仍不執行（ommd 自訂：刪除無法復原） |
| OQ-2 | 採 SA 建議：與 ommd 一般模式相同，權限 fail-closed，並指出損毀的檔案 |
| OQ-3 | 照 CC，等 D-145 之後支援；只能啟用，不能關閉命令列旗標 |
| `CLAUDE_CODE_SAFE_MODE=on` | 核准（ommd 自訂） |
| `-p` 把提示印到 stderr | 核准（ommd 自訂，沿用現況） |
| 4 個缺口 | 登錄 SA-334（Medium，等 D-174），MCP 優先 |
| managed 與使用者 hooks 沒有合併 | PM 實測屬實，登錄 D-177（Medium，等 D-174） |
| REQ-161 FR-161-18 | 同意修改：managed 檔位置改為引用 REQ-051 FR-051-06；同檔 OQ-2、相依段的相同描述一併改 |

**請 sa 接著做：** 把上述裁決寫入 REQ-051（OQ 改已裁決、FR-051-07 改為定案）、REQ-297（FR-297-01 與「其他差異」改為 safe mode 照常提供 `env`）與 REQ-161，commit 後通知 PM。

**SA 回覆第二輪（2026-12-23）**

**Done：** 裁決已寫入 REQ-051、REQ-297、REQ-161，README 同步，commit 73d6e9e15。

- REQ-051：OQ-1～3 改列已裁決，FR-051-07 定案，里程碑對應 D-174、SA-334。
- **新增 3 條 AC，backlog 請補列：** D-174 加 AC-051-16（使用者設定檔損毀時 fail-closed）、AC-051-17（safe mode 不清理舊工作階段）；D-145 合入後加 AC-051-18（設定檔 `env` 內的 `CLAUDE_CODE_SAFE_MODE`）。D-174 已派工，AC-051-16、17 請轉 lead 通知 swe-20262280。
- REQ-297：FR-297-01 與「其他差異」改為 safe mode 照常提供 `env`。
- REQ-161：FR-161-18、OQ-2、依賴段的 managed 檔位置改為引用 REQ-051 FR-051-06。

**PM（2026-12-23）：採用 73d6e9e15，三條 AC 已補進 backlog（D-174、D-145）與 D-174 派工單。**

**Done：** 規格部分結案。

## Reply

**Done：** 規格部分已結案（ddf684e01、73d6e9e15，PM 皆已採用）。本單原用 `**Reply:**`，稽核只認 `## Reply` 標題，因此誤報無進展；補此段供稽核辨識，沒有新增工作。
