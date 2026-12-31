# REQ-332：代理定義檔（`.claude/agents/*.md`）

**狀態：** 第 1、2 批已採用（PM 2026-12-24，37f7cf48f）；第 3a 批 `skills`、`omitClaudeMd`、`initialPrompt` 已由 pm 採用（SA-390），並已合入 main（PR #1049）。第 3b（isolation）、4 批待 PM 裁決。**任務：** SA-381（第 1 批）、SA-382（第 2 批）；第 3a 已 SA-390 合入。
**來源：** https://code.claude.com/docs/en/sub-agents （2026-12-24 擷取）。實測：CC 2.1.358、ommd main（2026-12-24 14:34 建置），隔離 HOME、本機 stub、假金鑰。
**相關：** REQ-035（`--agents`、`--agent`，任務 SA-035）、REQ-006（子代理執行）、REQ-333（外掛的代理）、REQ-293（資料夾信任）、REQ-165（受管鎖定）、REQ-021、REQ-051。

# 功能描述
使用者與專案可用 Markdown 檔定義子代理。模型在 `Agent` 工具的清單中看得到這些代理，並依說明自行委派。

**為什麼需要本 REQ：** REQ-035 原本寫明代理檔的載入屬於 REQ-006，但 REQ-006 沒有任何條文，SA-006 也已是 Done，所以改由本 REQ 定義。

# 使用者故事
- 我把 Claude Code 專案換成 ommd 執行，`.claude/agents/` 的代理直接可用。
- 我 clone 一個陌生的 repo，其中的代理檔不能自行執行命令或放寬權限。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224c/out/`：`p7.txt`、`p8.txt`、`p9.txt`；測試程式為上一層的同名 `.py`。第 3、4 批與 `dontAsk`、`manual` 的結果在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-381/out/`：`a1.txt`～`a4.txt`、`hkfields.txt`。標「文件」者未實測。

**ommd（2026-12-24 實測，已過時）：** 當時使用者與專案的代理檔都不載入。第 1～3a 批其後已合入，現行差距見文末「現況」節。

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
| `default` | `manual` | 需要核准，與 `default` 相同 |
| `default` | `auto`，但設定停用 `auto` | 沿用主會話，需要核准 |
| `dontAsk` | `acceptEdits`，資料夾受信任或**未受信任** | **直接執行** |
| `dontAsk` | `manual` | 需要核准 |
| `bypassPermissions`、`acceptEdits` | `default`；`bypassPermissions` 另測 `plan` | 忽略，直接執行 |
| `auto` | 任何值 | 忽略，維持 `auto`（文件） |
| `plan` | 任何值 | 維持 `plan`（文件；測試環境無法使用 `auto` 檢查，未測到） |

**第 3 批欄位：**

| # | 條件 | 結果 |
|---|---|---|
| C1 | `skills` 列出 `s1`、`s2`（YAML 清單或逗號字串） | 技能全文各成一則使用者訊息，排在委派內容之後，開頭為 `Base directory for this skill: …` |
| C2 | 技能不存在，或設 `disable-model-invocation: true` | 略過該技能，代理照常啟動，沒有提示 |
| C3 | `tools: Read` 加上 `skills` | 仍會載入；子代理沒有 `Skill` 工具 |
| C4 | deny 規則 `Skill(s1)` | **仍會載入** |
| C5 | 技能的 `allowed-tools` | 沒有作用，命令仍需核准 |
| C6 | 技能含 `` !`命令` `` | 啟動前執行；命令需要核准時，`Agent` 呼叫回傳錯誤，**代理不啟動** |
| C7 | `omitClaudeMd: true` | 子代理收不到使用者、專案、local 的指示檔；以 `--agent` 作為主會話時沒有作用 |
| C8 | `initialPrompt` | 只用於 `--agent` 主會話，內容為 `INITP\n\ngo`；值為 `/s1` 時展開技能，使用者的提示成為參數。作為子代理時沒有作用 |
| C9 | `isolation: worktree` | 在 `.claude/worktrees/agent-<id>`、分支 `worktree-agent-<id>` 執行；沒有遠端時以目前 HEAD 為起點，不含未提交的變更 |
| C10 | 同上，結束時 | 沒有變更 → worktree 與分支都移除；有未提交的檔案或新的 commit → 都保留 |
| C11 | 同上，在主工作樹執行 git，或以 Write 寫入主工作樹 | 拒絕，`bypassPermissions` 也一樣 |
| C12 | 同上，不在 git repo | `Agent` 呼叫回傳錯誤，代理不啟動 |
| C13 | `isolation` 為無效值 | 忽略，不隔離；值為 `remote` 時建立 worktree |
| C14 | `background: true`，呼叫時指定 `run_in_background: false` | 仍在背景執行 |

**第 4 批欄位（`hooks`、`mcpServers`）：**

| # | 條件 | 結果 |
|---|---|---|
| H1 | `PreToolUse` | 只對該代理的工具呼叫執行，主會話的呼叫不執行；exit 2 擋下；與設定檔的 hook 都執行 |
| H2 | 輸入 | 比照一般 hook，另有 `agent_id`、`agent_type` |
| H3 | `Stop` | 子代理結束時執行，輸入的事件名稱為 `SubagentStop`；exit 2 時子代理繼續工作 |
| H4 | 以 `--agent` 作為主會話 | 執行；`Stop` 維持 `Stop`，輸入沒有 `agent_id` |
| H5 | 專案代理：資料夾未受信任、只信任上層；`--add-dir` 的資料夾未受信任 | 不執行，代理照常啟動，沒有提示 |
| H6 | 使用者的代理、`--agents`，資料夾未受信任 | 執行 |
| H7 | `disableAllHooks: true` | 不執行 |
| H8 | 事件名稱不存在 | 忽略該項；`hooks` 不是物件 → **整個代理不載入** |
| P1 | 內嵌伺服器 | 子代理啟動時連線，工具為 `mcp__q__ping`，主會話看不到；預設權限模式仍需核准 |
| P2 | `tools: Read` 加上內嵌伺服器 | 該伺服器的工具仍提供給代理 |
| P3 | 以名稱引用主會話的伺服器 | 與沒寫相同：本來就繼承。`tools: Read` 時**不提供**，須在 `tools` 寫 `mcp__ses` 或工具全名 |
| P4 | 內嵌伺服器與主會話的伺服器同名 | 工具呼叫到主會話的伺服器；內嵌的仍被啟動，但沒有作用 |
| P5 | 信任 | 同 H5、H6（`--add-dir` 與 `--agents` 為文件內容）。引用既有伺服器不受限 |
| P6 | `--strict-mcp-config`、`deniedMcpServers` 符合 | 不啟動 |
| P7 | 引用不存在的名稱、命令無法執行、寫成對應表而不是清單 | 略過，代理照常啟動，沒有提示 |
| P8 | 以 `--agent` 作為主會話 | 啟動時連線 |

# 功能需求（FR）
## 載入
- **FR-332-01 位置：** `~/.claude/agents/`、工作目錄往上到 repo 根目錄的每個 `.claude/agents/`、`--add-dir` 目錄的 `.claude/agents/`。遞迴掃描 `*.md`，區分大小寫。不在 repo 內時只看工作目錄。managed 為 `/etc/oh-my-moda/.claude/agents/`。
- **FR-332-02 優先序：** managed、`--agents`、專案（近者優先）、使用者、外掛（REQ-333）、內建。同一目錄同名時，依路徑排序取最後一個，並警告一次。
- **FR-332-03 略過：** A7 的各種檔案略過，不影響其他代理。沒有 `name` 或沒有 frontmatter 的檔案視為說明文件，不警告；其餘寫入 debug log，並由 `ommd doctor` 列出檔案與原因。
- **FR-332-04 停用：** `--bare`、`--safe-mode`、`--setting-sources`、REQ-165 的 agents 鎖定，都依各自的 REQ 套用到本功能。
- **FR-332-05 變更：** 會話中新增、修改或刪除使用者與專案的代理檔後，下一次委派使用新內容，不必重新啟動（文件）。`--add-dir` 的不監看。

## 欄位
- **FR-332-06 第 1 批欄位：** `name`、`description`（必填）、`tools`、`disallowedTools`（逗號字串或 YAML 清單）、`model`、`effort`、`maxTurns`、`permissionMode`。值的解析與 `--agents` 共用同一份程式（REQ-035 FR-035-02），`model` 依 REQ-035 OQ-2。
- **FR-332-07 其他欄位：** `hooks`、`mcpServers`、`memory`、`background`、`isolation`、`color`、`autoCompactWindow`、`experimental` 在支援前忽略並警告一次，指出檔案與欄位。`skills`、`omitClaudeMd`、`initialPrompt` 已由第 3a 批（SA-390）支援，不在此列。`hooks`、`mcpServers` 的警告須說明「不會執行」，避免使用者以為檢查有效。
- **FR-332-08 工具：** 名稱依 ommd 共用的工具對照解析，可用工具不得超出主會話。全部無法解析時依 B3 拒絕。

## 委派
- **FR-332-09 清單：** 依 B1 送給模型，與內建、`--agents` 的代理同列。說明只取文字，移除控制字元。
- **FR-332-10 規則：** 支援 `Agent(<名稱>)` 的 deny、ask、allow 規則，deny 依 B5。
- **FR-332-11 找不到：** 依 B4 回傳工具錯誤，列出可用名稱，不得改用預設代理。

## 安全
- **FR-332-12 `permissionMode`：** 依主會話的模式決定。
  - 主會話為 `bypassPermissions`、`acceptEdits`、`auto`、`plan`：忽略代理的值，沿用主會話。
  - 主會話為 `default`、`dontAsk`：套用代理的值，但受 FR-332-13 限制。
  - `manual` 等同 `default`。`bypassPermissions` 一律忽略。
  - 代理設 `auto` 而 `auto` 無法使用（設定停用、模型不支援，或 managed 停用，REQ-173）時，沿用主會話。無效的值忽略並警告一次。
- **FR-332-13 未受信任的資料夾（ommd 自訂，OQ-1）：** 專案或 `--add-dir` 的代理檔只有在資料夾確切受信任（REQ-293）時，才套用 `acceptEdits`、`auto`。否則沿用主會話的模式並警告一次；主會話為 `dontAsk` 時也不得放寬。`-p` 相同。`default`、`manual`、`plan`、`dontAsk` 照常套用。
  - 信任以**代理檔所在的資料夾**判定，不看工作目錄。repo 外的 `--add-dir` 必須自己受信任。
- **FR-332-14 `hooks` 與內嵌 `mcpServers` 的信任：** 專案與 `--add-dir` 的只在代理檔所在的資料夾確切受信任後生效；上層受信任與 `-p` 都不算（「確切受信任」與「上層」依 REQ-293 的信任單位：git repo 內以 repo 根目錄為單位）。使用者、`--agents`、managed 的不受限。被略過時代理照常啟動，stderr 警告一次，指出檔案、被略過的項目與信任方法（CC 只寫 debug log，ommd 自訂：把關用的 hook 不得無聲失效）。

## 第 3 批：啟動內容與隔離
- **FR-332-15 `skills`：** 依 C1～C3、C5，取前 32 個不重複的名稱，名稱解析與 `Skill` 工具相同（REQ-291）。型別錯誤時忽略該欄位；空值視為沒有設定；同一技能只送一份；找不到、`disable-model-invocation`、已停用或被 `Skill` deny 規則擋下的技能略過並警告一次，代理照常啟動（ommd 自訂）。
  - 內嵌命令依 REQ-302 的權限規則，在代理啟動前判定。未獲允許時依 C6 回傳工具錯誤，指出技能與命令，不啟動代理。
  - 被 deny 規則 `Skill(<名稱>)` 擋下的技能不預先載入（OQ-4）。
- **FR-332-16 `omitClaudeMd`：** 依 C7。內建的 `explorer`、`plan` 不載入指示檔與 rules（`Instructions::None`）。managed 的指示檔仍載入，但 managed 的代理連它也不載入（文件）。`AGENTS.md` 與 rules 比照 `CLAUDE.md`。
- **FR-332-17 `initialPrompt`：** 依 C8，與 REQ-035 FR-035-06 共用同一份程式。恢復會話時不再送 `initialPrompt`；`-p` 目前不展開其中的斜線命令（等 SA-318 第 3 批）。
- **FR-332-18 `isolation`：** 接受 `worktree`；呼叫 `Agent` 時指定的 `isolation` 效果相同。
  - 位置、分支與清除依 C9、C10；起點依 REQ-189 的 `worktree.baseRef`；`.worktreeinclude` 依 REQ-189。
  - 寫入限制依 C11，與 REQ-189 使用同一個判定，任何權限模式與允許規則都不能放行。
  - 無法建立時依 C12 回傳錯誤，**不得改在主工作樹執行**。無效的值忽略並警告；`remote` 視為 `worktree` 並警告。
  - 保留 worktree 時，結果中寫明路徑與分支。清除不得刪除有變更或新 commit 的 worktree。
- **FR-332-19 `background`：** 依 C14。ommd 的 `Agent` 工具尚不能在背景執行，也沒有對應的 REQ；在那之前依 FR-332-07 忽略並警告，不列入第 3 批。

## 第 4 批：`hooks` 與 `mcpServers`
- **FR-332-20 hook 的範圍：** 依 H1、H4，只在該代理執行期間有效，同時執行的其他代理與主會話不受影響。巢狀子代理的呼叫不觸發外層代理的 hook（未測，ommd 自訂）。
- **FR-332-21 hook 的執行：** 事件、輸入、判定、逾時、環境與失敗處理沿用 REQ-004、REQ-309，不另寫一套；另加 H2 的欄位。與設定檔的 hook 合併判定，任一擋下即擋下。
  - `Stop` 依 H3 轉為 `SubagentStop`。代理的 `Stop` 不看 matcher，寫了也一律執行（https://code.claude.com/docs/en/hooks：`Stop` "no matcher support"、"always fires on every occurrence"）。連續擋下的次數上限與主會話的 `Stop` 相同。
  - ommd 尚未支援的事件依 D-201 警告。`hooks` 的結構無效時，整個代理不載入（H8），並依 FR-332-03 列出。
  - `disableAllHooks`、`allowManagedHooksOnly`、REQ-165 的 hooks 鎖定都適用。
- **FR-332-22 內嵌伺服器：** 格式與 `.mcp.json` 的項目相同，依 P1、P2、P8。最後一個使用它的代理結束後斷線並結束行程。變數依 REQ-299，環境依 D-116 移除金鑰。
  - 與主會話的伺服器同名時使用主會話的，**不啟動**內嵌的，並警告（OQ-5）。
- **FR-332-23 引用：** 依 P3。引用不改變 `tools` 的限制。`tools`、`disallowedTools` 支援 `mcp__<伺服器>` 與工具全名。
- **FR-332-24 政策與失敗：** `--strict-mcp-config`、`--bare`、允許與拒絕清單（REQ-115、REQ-295）、managed MCP 都適用；`--strict-mcp-config` 不影響 `--agents` 內嵌的伺服器（文件）。被政策擋下或依 P7 略過時警告一次，代理照常啟動。

## 巢狀委派（子代理再委派，D-331 驗證補充；以 Claude Code 為目標）
- **FR-332-25 巢狀可見代理：** 子代理再委派時，可用的代理與主會話相同（內建、使用者 `~/.claude/agents`、專案 `.claude/agents`、`--agents`、managed、外掛 `agents/`），被 deny 的代理除外；同名代理依 scopes 優先序取高優先的一個（managed > `--agents` > 專案 > 使用者 > 外掛）。
  來源：官方文件 https://code.claude.com/docs/en/subagents.md，「Define a nested subagent in the same scopes as a top-level one」與 scopes priority table（managed 1，`--agents` 2，專案 3，使用者 4，外掛 5）；「By default, a subagent can spawn subagents of its own」（CC 原文）。
- **FR-332-26 巢狀深度上限：** 預設子代理可再委派，最多達主對話下三層；上限由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 環境變數調整（只接受正整數的純數字；`0` 與其他無效值忽略，用預設 3，見 https://code.claude.com/docs/en/env-vars："Accepts a positive whole number in plain digits; anything else is ignored"；設定 `1` 關閉巢狀；例如 `2` 限兩層，第二層不能再委派）。到達上限時，`Agent` 工具從子代理收回（fork 除外；fork 保留 `Agent` 在其繼承的工具清單，但呼叫回錯誤而不建立子代理）。
  來源：官方文件「By default, a subagent can spawn subagents of its own, up to three layers below the main conversation」；「To change the limit, set CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH ... Set 1 to turn nesting off」；「At the depth limit, Claude Code withholds the Agent tool from every subagent except a fork ... A fork at the limit keeps Agent in its inherited tool list, but the tool returns an error instead of spawning.」（CC 原文）。
- **FR-332-27 `Agent(名稱)` 允許清單：** 允許清單只對以 `claude --agent` 執行的主執行緒生效；子代理定義內列 `Agent` 讓該子代理在深度允許下自行 spawn，但括弧內的類型清單被忽略；`Agent` 無括弧＝可 spawn 任何類型；從 `tools` 完全省略 `Agent`＝不能 spawn 任何子代理；或在 `disallowedTools` 加入 `Agent` 阻擋。
  來源：官方文件「The Agent(agent_type) allowlist syntax applies only to an agent running as the main thread with claude --agent. In a subagent definition, listing Agent in tools lets that subagent spawn subagents of its own while the depth limit allows it, but any type list inside the parentheses is ignored.」；「If you omit Agent from the tools list entirely, the agent can't spawn any subagents with the Agent tool.」；「omit Agent from its tools list or add it to disallowedTools」（CC 原文）。
- **FR-332-28 巢狀權限規則：** deny 規則 `Agent(<名稱>)` 讓被擋代理不在該層清單（B5）；`disallowedTools`/`tools` 導致零可用工具時依 B3 拒絕，不送子代理請求；巢狀層同樣套用。
  來源：REQ-332 第 1 批（ommd 自訂，對齊 CC 拒絕語意）；官方文件「omit Agent from its `tools` list or add it to `disallowedTools`」（CC 原文）。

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
- AC-332-08（FR-12）：`permissionMode` 表的每一列（「未受信任」除外）→ 檔案是否建立與表格相同，包含 `manual`、停用 `auto`、主會話為 `dontAsk`。主會話為 `auto`、`plan`，代理設 `acceptEdits` → 子代理的模式與主會話相同。
- AC-332-09（FR-13）：未受信任的資料夾，專案代理設 `acceptEdits`，`-p` 執行 `touch` → 檔案不存在，stderr 有警告。同一檔案放在使用者層 → 檔案建立。只信任上層 → 同未受信任。主會話改為 `dontAsk` → 檔案不存在。
  - 工作目錄受信任，`--add-dir` 指向 repo 外未受信任的資料夾，其中的代理設 `acceptEdits` → 檔案不存在；信任該資料夾後 → 檔案建立。
- AC-332-10（FR-07，第 4a 批完成後作廢）：代理檔含 `hooks`，命令為建立標記檔 → 標記檔不存在，stderr 說明不會執行；代理可正常委派。
- AC-332-11（FR-05）：互動會話中修改 `description` 與內文 → 5 秒後的下一次委派使用新內容。
- AC-332-12（NFR-02）：代理目錄內有指向上層的符號連結 → 正常啟動。

**第 3 批：**
- AC-332-13（FR-15）：C1～C3、C5 → 請求內容與工具相同；C2 有警告。列出 33 個技能 → 只有前 32 個。
- AC-332-14（FR-15）：C6，技能內嵌 `touch <標記檔>`。預設模式 → 工具錯誤、沒有子代理請求、標記檔不存在；allow 規則允許後 → 標記檔存在，輸出在子代理的請求中。
- AC-332-15（FR-15）：C4 → 請求中沒有該技能的內容，有警告。
- AC-332-16（FR-16）：使用者、專案、local 指示檔與 managed 指示檔各放標記 → 子代理只有 managed 的標記，主會話四個都有。C7 的主會話情況 → 四個都有。
- AC-332-17（FR-17）：C8 三種情況 → 請求內容相同。`-p` 不展開斜線命令、恢復會話不送 `initialPrompt`（等 SA-318 第 3 批）。
- AC-332-18（FR-18）：C9、C10 → 路徑、分支、檔案內容相同；主工作樹有未提交的變更時不出現在 worktree。有變更的 worktree 在會話結束後仍存在，結果含路徑與分支。
- AC-332-19（FR-18）：C11 以 `bypassPermissions` 執行，並加上 `Write` 的 allow 規則 → 都拒絕，主工作樹不變。C12 → 工具錯誤，沒有子代理請求。C13 → 結果相同並有警告。

**第 4 批（標記檔由 hook 或伺服器建立）：**
- AC-332-20（FR-20、21）：H1～H4 → 執行與否、輸入欄位、擋下的結果相同。兩個代理先後執行，只有一個有 hook → 另一個的呼叫沒有觸發。設定檔的 hook 允許、代理的 hook 擋下 → 擋下。
- AC-332-21（FR-14）：H5 三種情況、H6 兩種情況 → 標記檔的有無相同；H5 的 stderr 有警告，代理仍完成工作。內嵌伺服器各重做一次。
- AC-332-22（FR-21）：H7、`allowManagedHooksOnly` → 沒有標記檔。`hooks: hello` → 代理不在清單，`ommd doctor` 列出該檔。`Stop` hook 每次都 exit 2 → 達到上限後結束。
- AC-332-23（FR-22）：P1、P2、P8 → 工具清單與權限結果相同。代理結束後、主會話仍在時 → 伺服器行程已結束。環境設定 `OMMD_API_KEY=fake-key` → 伺服器收不到。
- AC-332-24（FR-22）：P4 → 呼叫到主會話的伺服器，內嵌的沒有啟動紀錄，有警告。
- AC-332-25（FR-23）：P3，以及 `tools` 為 `Read, mcp__ses`、`Read, mcp__ses__ping` → 子代理的工具清單相同。
- AC-332-26（FR-24）：P6、P7 → 沒有啟動紀錄（P7 的引用除外）、有警告、代理完成工作。

## 巢狀委派（D-331 驗證補充；以 Claude Code 為目標）
- AC-332-27（FR-25）：主會話委派使用者層 `other` → 子代理建立（`other` 在主會話清單）；同一條件但由子代理 `zt` 再委派 `subagent_type: "other"` → 依 CC 行為應建立（同層級自訂代理可用），改前實測（已修，D-331）：/tmp/lead-392b/nest/out.txt，stderr `Invalid subagent_type: other. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]`。
- AC-332-28（FR-26）：主對話下三層（深度 1～3）可建立（主對話不計入一層；PM 2026-12-31 依 FR-332-26 更正）；深度 3 的子代理再呼叫 `Agent` → 依 CC 行為，到達上限時 `Agent` 被收回（fork 除外；fork 呼叫回錯誤），不建立子代理。ommd 沒有 fork 型子代理，fork 例外不適用。對照：`CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=0` 時結果與未設定相同。
- AC-332-29（FR-27）：子代理定義 `tools: Agent(other)`（括弧清單）→ 依 CC 行為，括弧內清單被忽略，仍可 spawn（深度允許）；同一條件但 `tools: Read, Bash` 完全省略 `Agent` → 不能 spawn 任何子代理。ommd：見 `handoff/D-331-swe-20262754.md`；本次未逐項實跑。
- AC-332-30（FR-28）：巢狀子代理的 `subagent_type` 被 `Agent(zt)` deny 規則擋下時不列於該層清單（與主會話一致）；`tools` 解析後無可用工具依 B3 拒絕，不送子代理請求。

## 現況（ommd 自評；非需求條文；2026-12-31 讀 main）
- D-331 已合入：層數上限預設 3，可由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 調整，到上限時收回 `Agent`（`crates/oh-my-moda-agent/src/tool/agent/depth.rs:19,49-70`、`tool/agent.rs:508-511`）；子代理沿用主會話的代理類型（`tool/agent.rs` 的 `share_subagent_types`）。
- ommd 沒有 fork 型子代理。
- 與 CC 的差距：`parse_limit` 會去空白並接受 `+2`（`depth.rs:49-62`），CC 只接受純數字。

# 已裁決（PM 2026-12-24，照建議）
| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | CC 在未受信任的資料夾仍套用專案代理的 `acceptEdits`，陌生 repo 可藉此讓子代理不經核准就改檔。是否比 CC 嚴格？ | 是，採 FR-332-13（安全例外） |
| OQ-2 | 是否等 SA-035 完成 | 是。共用欄位解析與註冊 |
| OQ-3 | managed 代理目錄的位置 | `/etc/oh-my-moda/.claude/agents/`。測試以專用路徑代替，不寫真實 `/etc` |
| OQ-5 | 內嵌伺服器與主會話同名時，CC 會啟動一個沒有作用的行程（P4）。是否照做？ | 不照做，採 FR-332-22（不啟動內嵌的並警告；main 已如此實作） |

# 開放問題（第 3、4 批，待 PM 裁決）
| 編號 | 問題 | 建議 |
|---|---|---|

**OQ-4（已定案）：** deny 規則 `Skill(<名稱>)` 擋下的技能不預先載入（安全例外），見 FR-332-15；第 3a 批已合入。

# 相依與建議
| 批次 | 內容 | 前置 | 建議 |
|---|---|---|---|
| 1（SA-381） | FR-332-01～04、06～13 | SA-035 | P1、M |
| 2（SA-382） | FR-332-05 | 第 1 批 | P3、S |
| 3a | `skills`、`omitClaudeMd`、`initialPrompt`：FR-332-15～17；AC-332-13～17 | 第 1 批、D-103、REQ-302；`initialPrompt` 的斜線命令另需 SA-318 | P2、M |
| 3b | `isolation`：FR-332-18；AC-332-18、19 | 第 1 批、SA-213（REQ-189） | P2、M |
| 4a | `hooks`：FR-332-14、20、21；AC-332-20～22 | 第 1 批；`Stop` 的部分另需 SA-346（`SubagentStop`） | P2、M |
| 4b | `mcpServers`：FR-332-14、22～24；AC-332-21、23～26 | 第 1 批、D-151 | P2、M |

- `background` 要等 `Agent` 工具支援背景執行，需另立 REQ。`memory`、`color`、`autoCompactWindow`、`experimental` 尚無條文，維持 FR-332-07 的警告。
- 各批完成時移除 FR-332-07 對應欄位的警告。
- `.claude/agents/` 是 Claude Code 專案常見的設定，現在會無聲失效，所以第 1 批為 P1。

# 變更紀錄
- 2026-12-31：更正過時的「現況與 Claude Code 行為」開頭；OQ-4 自待裁決移除（lead 指示）。
- 2026-12-31：依 main 回寫（SA）：深度 `0`／無效值用預設 3（FR-332-26、AC-332-28）、ommd 沒有 fork 型子代理、代理的 `Stop` 不看 matcher（FR-332-21）、OQ-5 移至已裁決、更新「現況」與 AC-332-27、29 的過時註記。

# CC 2.1.358 實測：`isolation: worktree` 起點（SA-391 第 1 點；sa 2027-01-01，`docs/architecture/SA-391/`）

| 情境 | 未設定／`fresh` | `head` |
|---|---|---|
| 無遠端、功能分支領先 `main` | **HEAD**（功能分支） | HEAD |
| 無遠端、在 `main` | HEAD | HEAD |
| 無遠端、detached HEAD | HEAD（detached commit） | HEAD |
| 有遠端、本機 `main` 領先 `origin/main`、人在 `main` | **`origin/main`**（不含本機領先的 commit） | HEAD |
| 有遠端、人在功能分支 | **`origin/main`** | HEAD |
| 有遠端但無 `origin/HEAD`、功能分支 | `origin/main` | HEAD |

`EnterWorktree` 與代理 `isolation: worktree` 六種情境結果相同；未提交的檔案都不帶入。

C9 成立。AC-332-18 在無遠端功能分支上應以 HEAD 為起點；依 REQ-189 現行 `fresh`（本機 `main`）實作會不符 CC。

## SA-391 第 2～5 點（CC 2.1.358 實測；`rest.py`、`plan.py`）

| 題目 | 結果 |
|---|---|
| 2. 子代理結束後的清除 | 無變更、**只有 ignored 檔**、只有 ignored 目錄 → 移除（分支一併刪除）；有 untracked 檔或新 commit → 保留。派工取「ignored 保留」比 CC 保守 |
| 3. 子目錄啟動 | 建在 repo 根的 `.claude/worktrees/`；子代理 cwd 是 worktree 根（不是對應子目錄） |
| 3. 主會話在 linked worktree | 建在**主 repo** 根的 `.claude/worktrees/`，起點為 linked worktree 的 HEAD |
| 4. plan 模式 | **仍建立** worktree（`useAutoModeDuringPlan: false`；預設值下自訂端點因 auto 分類器不可用，Agent 整個不執行） |
| 4. `--agent` 主會話的 `isolation: worktree` | **不生效**（cwd 仍是原目錄）；同一定義經 Agent 工具呼叫有生效 |
| 5. 指示檔 | 子代理帶的是**主會話的**指示檔（含未提交修改的 `CLAUDE.md`、rules、`CLAUDE.local.md`），不是 worktree 內已 commit 的版本 |
| 5. 內嵌 MCP 行程 | cwd 與 `CLAUDE_PROJECT_DIR` 都是主工作樹，不是 worktree |

第 5 點與派工「沿用主會話」一致。

**PM 裁決（2027-01-01）：** 只有 ignored 檔／目錄時**保留** worktree（偏離 CC，避免刪除檔案）。其餘照 CC：建在主 repo 根、子代理 cwd 為 worktree 根、plan 模式仍建立、`--agent` 主會話不套用、指示檔與內嵌 MCP 沿用主會話與主工作樹。
