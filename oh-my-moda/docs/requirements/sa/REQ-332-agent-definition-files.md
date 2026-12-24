# REQ-332：代理定義檔（`.claude/agents/*.md`）

**狀態：** 待 PM 裁決（OQ-1～3）。
**來源：** https://code.claude.com/docs/en/sub-agents （2026-12-24 擷取）。實測：CC 2.1.358、ommd main（2026-12-24 14:34 建置），隔離 HOME、本機 stub、假金鑰。
**相關：** REQ-035（`--agents`、`--agent`，任務 SA-035）、REQ-006（子代理執行）、REQ-333（外掛的代理）、REQ-293（資料夾信任）、REQ-165（受管鎖定）、REQ-021、REQ-051。

# 功能描述
使用者與專案可用 Markdown 檔定義子代理。模型在 `Agent` 工具的清單中看得到這些代理，並依說明自行委派。

**為什麼需要本 REQ：** REQ-035 寫明代理檔的載入屬於 REQ-006，但 REQ-006 沒有任何條文，SA-006 也已是 Done。目前沒有任何任務負責這項功能。

# 使用者故事
- 我把 Claude Code 專案換成 ommd 執行，`.claude/agents/` 的代理直接可用。
- 我 clone 一個陌生的 repo，其中的代理檔不能自行執行命令或放寬權限。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224c/out/`：`p7.txt`、`p8.txt`、`p9.txt`；測試程式為上一層的同名 `.py`。標「文件」者未實測。

**ommd：** 使用者與專案的代理檔都不載入，沒有任何提示。呼叫時回 `Invalid subagent_type: za`；`--agent za` 找不到時照常執行（後者屬 REQ-035）。`.claude/commands/` 則會載入。

**CC 的載入：**

| # | 條件 | 結果 |
|---|---|---|
| A1 | 使用者與專案有同名代理 | 用專案的 |
| A2 | `--agents` 與專案同名 | 用 `--agents` 的 |
| A3 | 專案代理名為 `Explore`（內建名稱） | 取代內建 |
| A4 | 從 `a/b` 啟動，`a/b`、`a`、repo 根目錄都有 | 全部載入；同名時用最接近工作目錄的；repo 以外的不載入 |
| A5 | 放在子資料夾 | 載入，名稱不含資料夾 |
| A6 | 同一目錄兩個檔案同名（`a.md`、`b.md`） | 只載入一個；觀察到的是 `b.md` |
| A7 | 沒有 `name`；有 `name` 但沒有 `description`；`name` 以 `-` 開頭、含 `:`、超過 256 字元；`---` 不在第一行；YAML 無法解析；副檔名是 `.txt`、`.MD` | 略過，沒有提示 |
| A8 | 名稱含空白或非 ASCII 字元；CRLF 換行；檔案是符號連結 | 載入 |
| A9 | `--safe-mode`、`--bare` | 不載入 |
| A10 | `--setting-sources user` | 只載入使用者的 |

**清單與執行：**

| # | 條件 | 結果 |
|---|---|---|
| B1 | 清單格式 | `- <名稱>: <說明> (Tools: All tools)`；有 `tools` 時列出，有 `disallowedTools` 時為 `All tools except …` |
| B2 | `tools: Read, Bash`、`model: haiku`、`effort: low` | 子代理請求只有這兩個工具，模型與 effort 依設定，檔案內文在系統提示中 |
| B3 | `tools` 沒有任何可用的工具 | 工具錯誤 `Agent 'zt' would be spawned with zero tools — refusing. …`，不送子代理請求 |
| B4 | 名稱不存在 | 工具錯誤，列出可用的代理 |
| B5 | deny 規則 `Agent(zt)` | 清單不列；呼叫時回 `Agent type 'zt' has been denied by permission rule 'Agent(zt)' from userSettings.` |

**`permissionMode`：** 子代理執行 `touch`，以檔案是否建立判定。

| 主會話 | 代理的設定 | 結果 |
|---|---|---|
| `default` | 未設，或值無效 | 需要核准 |
| `default` | `acceptEdits` | 直接執行 |
| `default` | `acceptEdits`，資料夾**未受信任** | **仍直接執行** |
| `default` | `bypassPermissions`（使用者、專案都測過；加 `--allow-dangerously-skip-permissions` 也相同） | 忽略，需要核准 |
| `default` | `dontAsk` | 拒絕 |
| `bypassPermissions`、`acceptEdits` | `default`；`bypassPermissions` 另測 `plan` | 忽略，直接執行 |

**代理檔的 `hooks`：** 資料夾確切受信任時執行；未受信任時不執行，代理照常啟動。內嵌的 `mcpServers` 規則相同（文件）。

# 功能需求（FR）
## 載入
- **FR-332-01 位置：** `~/.claude/agents/`、工作目錄往上到 repo 根目錄的每個 `.claude/agents/`、`--add-dir` 目錄的 `.claude/agents/`。遞迴掃描 `*.md`，區分大小寫。不在 repo 內時只看工作目錄。managed 的代理目錄位置見 OQ-3。
- **FR-332-02 優先序：** managed、`--agents`、專案（近者優先）、使用者、外掛（REQ-333）、內建。同一目錄同名時，依路徑排序取最後一個，並警告一次。
- **FR-332-03 略過：** A7 的各種檔案略過，不影響其他代理。沒有 `name` 或沒有 frontmatter 的檔案視為說明文件，不警告；其餘寫入 debug log，並由 `ommd doctor` 列出檔案與原因。
- **FR-332-04 停用：** `--bare`、`--safe-mode`、`--setting-sources`、REQ-165 的 agents 鎖定，都依各自的 REQ 套用到本功能。
- **FR-332-05 變更：** 會話中新增、修改或刪除使用者與專案的代理檔後，下一次委派使用新內容，不必重新啟動（文件）。`--add-dir` 的不監看。

## 欄位
- **FR-332-06 第 1 批欄位：** `name`、`description`（必填）、`tools`、`disallowedTools`（逗號字串或 YAML 清單）、`model`、`effort`、`maxTurns`、`permissionMode`。值的解析與 `--agents` 共用同一份程式（REQ-035 FR-035-02），`model` 依 REQ-035 OQ-2。
- **FR-332-07 其他欄位：** `skills`、`hooks`、`mcpServers`、`memory`、`background`、`omitClaudeMd`、`isolation`、`initialPrompt`、`color`、`autoCompactWindow`、`experimental` 在支援前忽略並警告一次，指出檔案與欄位。`hooks`、`mcpServers` 的警告須說明「不會執行」，避免使用者以為檢查有效。
- **FR-332-08 工具：** 名稱依 ommd 共用的工具對照解析，可用工具不得超出主會話。全部無法解析時依 B3 拒絕。

## 委派
- **FR-332-09 清單：** 依 B1 送給模型，與內建、`--agents` 的代理同列。說明只取文字，移除控制字元。
- **FR-332-10 規則：** 支援 `Agent(<名稱>)` 的 deny、ask、allow 規則，deny 依 B5。
- **FR-332-11 找不到：** 依 B4 回傳工具錯誤，列出可用名稱，不得改用預設代理。

## 安全
- **FR-332-12 `permissionMode`：** 依上表。代理檔的 `bypassPermissions` 一律忽略；主會話為 `plan` 時，子代理維持 `plan`（文件）。managed 停用的模式不得由代理檔開啟（REQ-173）。
- **FR-332-13 未受信任的資料夾（ommd 自訂，OQ-1）：** 專案或 `--add-dir` 的代理檔只有在資料夾確切受信任（REQ-293）時，才套用會放寬權限的 `permissionMode`（`acceptEdits`、`auto`）。否則沿用主會話的模式並警告一次。`-p` 相同。收緊的值（`plan`、`dontAsk`）照常套用。
- **FR-332-14 日後支援 `hooks`、`mcpServers`：** 專案與 `--add-dir` 的只在確切受信任後執行；上層受信任與 `-p` 都不算。使用者的不受限。

# 非功能需求（NFR）
- NFR-332-01：100 個代理檔的啟動載入不超過 50 ms；單一檔案上限 1 MB，超過時略過並記錄。
- NFR-332-02：符號連結迴圈不得造成無限掃描。

# 驗收條件（AC）
**環境：** 隔離 HOME、stub。以 stub 收到的請求判定。

- AC-332-01（FR-01、02）：A1～A5 各一次，結果與表格相同。
- AC-332-02（FR-02）：A6 → 清單只有一筆，內容為 `b.md`，stderr 有一行警告。
- AC-332-03（FR-03）：A7 每種一個檔案，加上一個正常的代理 → 清單只有正常的那一個，exit 0。`ommd doctor` 列出 YAML 錯誤、缺 `description` 與名稱無效的檔案。
- AC-332-04（FR-01）：A8 各一次 → 都在清單中。
- AC-332-05（FR-04）：A9、A10 → 結果相同。
- AC-332-06（FR-06、09）：B1、B2 → 清單文字、工具、模型、effort 相同，內文在子代理的系統提示中，不在主會話的請求中。
- AC-332-07（FR-08、10、11）：B3～B5 → 工具錯誤，沒有子代理請求。
- AC-332-08（FR-12）：`permissionMode` 表的每一列（「未受信任」除外）→ 檔案是否建立與表格相同。
- AC-332-09（FR-13）：未受信任的資料夾，專案代理設 `acceptEdits`，`-p` 執行 `touch` → 檔案不存在，stderr 有警告。同一檔案放在使用者層 → 檔案建立。只信任上層 → 同未受信任。
- AC-332-10（FR-07）：代理檔含 `hooks`，命令為建立標記檔 → 標記檔不存在，stderr 說明不會執行；代理可正常委派。
- AC-332-11（FR-05）：互動會話中修改 `description` 與內文 → 5 秒後的下一次委派使用新內容。
- AC-332-12（NFR-02）：代理目錄內有指向上層的符號連結 → 正常啟動。

# 開放問題（待 PM 裁決）
| 編號 | 問題 | 建議 |
|---|---|---|
| OQ-1 | CC 在未受信任的資料夾仍套用專案代理的 `acceptEdits`，陌生 repo 可藉此讓子代理不經核准就改檔。是否比 CC 嚴格？ | 是，採 FR-332-13。理由是安全；只影響未受信任的資料夾 |
| OQ-2 | 是否等 SA-035 完成 | 是。兩者共用欄位解析與註冊，SA-035 先做，本 REQ 緊接其後 |
| OQ-3 | managed 代理目錄的位置 | `/etc/oh-my-moda/.claude/agents/`，對應 CC 的「managed 設定目錄內的 `.claude/agents/`」 |

# 相依與建議
- 前置：SA-035。
- 分批：① 載入、第 1 批欄位、清單、規則、安全（FR-01～04、06～13）；② 會話中更新（FR-05）；③ `skills`、`background`、`isolation`、`omitClaudeMd`、`initialPrompt`；④ `hooks`、`mcpServers`（FR-14）。
- 建議 P1、M。`.claude/agents/` 是 Claude Code 專案常見的設定，現在會無聲失效。
- REQ-035 的「代理檔載入屬 REQ-006」下次修訂時改為引用本 REQ。
