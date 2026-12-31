# REQ-314：MCP 伺服器的使用說明與 prompt 命令

**狀態：** PM 已採用（2026-12-23；OQ 照建議裁決）。**任務：** SA-351（使用說明）、SA-352（prompt 命令）。**來源：** 官方文件巡檢，https://code.claude.com/docs/en/mcp 「Use MCP prompts as commands」、「Tool search for MCP server authors」；CC 2.1.357 實測。
**相關：** REQ-287（MCP 工具接線）、REQ-183（tool search，FR-183-05 說明上限）、REQ-295（允許的伺服器）、REQ-293（`.mcp.json` 核准）、REQ-296（`-p` 的 `/` 命令）、REQ-027（停用 `/` 命令）、REQ-021（`--bare`）、REQ-111（MCP 技能）。

# 功能描述
MCP 伺服器除了工具，還可以提供兩種內容：
- **使用說明（`instructions`）**：連線時回傳的一段文字，告訴模型何時、如何使用它的工具。
- **prompt**：伺服器定義的提示範本，使用者以 `/mcp__伺服器__名稱` 執行。

# 使用者故事
- 作為 MCP 使用者，我希望模型看得到伺服器的使用說明，才能正確選用工具。
- 作為 MCP 使用者，我想打 `/mcp__github__pr_review 456` 直接執行伺服器提供的 prompt。

# 現況（ommd，main 建置，stub 實跑，2026-12-23）

| 情境 | 結果 |
|---|---|
| 伺服器回傳 `instructions` | 工具已註冊，說明沒有送給模型 |
| `-p "/mcp__s__plain"` | 被當成一般文字送出；伺服器沒有收到 `prompts/list` 或 `prompts/get` |

# Claude Code 行為（2.1.357）
未標示者皆為本機 stub 實測，〔文〕為官方文件。

## 使用說明

```text
# MCP Server Instructions

The following MCP servers have provided instructions for how to use their tools and resources:

## <伺服器名稱>
<說明>
```

| 情境 | 結果 |
|---|---|
| 多個伺服器 | 依名稱排序，各一節；沒有說明的伺服器不列出，全都沒有時整段省略 |
| 超過 4,096 字元 | 截斷並加上 `… [truncated]` |
| `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH=100` | 上限改為 100 |
| 內容含 `</system-reminder>` | 開頭的 `<` 跳脫為 `&lt;` |
| 內容含終端控制序列 | 移除 |
| `ENABLE_TOOL_SEARCH=false`；deny `mcp__s` | 照樣送出 |
| `--bare` | 不送出 |

## prompt 命令

| 輸入 | 結果 |
|---|---|
| `/mcp__s__plain` | 送出 `prompts/get`，把回傳內容加入對話 |
| 選單的 `/s:plain (MCP)` | 選取後輸入框換成 `/mcp__s__plain`（2.1.358）。自行打完 `/s:plain q` 送出 → `Unknown command` |
| `/s:plain`、不存在的 prompt、名稱含空白的 prompt | `-p`：當成一般文字送模型（附「沒有這個命令」的提醒）；互動：`Unknown command`，不送模型（2.1.358） |
| `hey /mcp__s__plain` | 一般文字 |
| 伺服器 `a srv` | 命令為 `/mcp__a_srv__plain` |
| `/mcp__s__args one two three`（定義 `x`、`y`） | `x=one`、`y=two`，多餘的忽略 |
| `/mcp__s__args "one two" three` | `x=one two`、`y=three` |
| 缺少必填參數 | `Error: Missing required argument: x. Usage: /mcp__s__args x y`；`-p` 結束碼 1，沒有模型請求 |
| 伺服器回傳錯誤 | `ProtocolError: <訊息>`；`-p` 結束碼 1，沒有模型請求 |
| 回傳多則訊息 | 依序加入，全部成為使用者訊息，包含 `assistant` 角色 |
| 回傳內嵌資源 | `[Resource from s at x://r] <文字>` |
| 伺服器沒有宣告 `prompts` 能力 | 不詢問清單，輸入當成一般文字 |
| `--disable-slash-commands`、`--bare` | 仍可執行 |

- 對話中 prompt 內容之前有一段 `<command-message>`、`<command-name>`、`<command-args>` 標記。
- `-p` 的 `system/init` 在 `slash_commands` 列出 `mcp__s__plain`；名稱含空白的不列。

## CC 2.1.358 補測（2027-01-01）
腳本與輸出：`docs/architecture/SA-352/`（bwrap 斷網、假 HOME、stub 模型與自寫 stdio MCP）。

| 項目 | CC 行為 | ommd 採用 |
|---|---|---|
| 標記格式 | 一則 user 訊息：`<command-message>mcp__s__p</command-message>`、`<command-name>/mcp__s__p</command-name>`、`<command-args>…</command-args>` 各一行（無參數時省略最後一行），其後每則 prompt 內容各一個文字區塊。transcript 把內容另存為 `isMeta:true` | 照 CC |
| 內容中的 `<system-reminder>`、`<command-*>`、`@`、`!` | 原文送出，不跳脫、不展開 | 不展開照 CC；跳脫比 CC 嚴（安全） |
| 控制字元 | 內容的 ESC、BEL、U+202E 原樣進模型請求；選單說明的 ESC 失效但 `[31m` 殘留 | 送模型照 CC 原樣；終端機顯示時跳脫 |
| deny `mcp__s`、`mcp__s__*` | 不擋 prompt | 照 CC |
| `--restricted`、`--bare` | 可執行，hook 不觸發 | 照 CC |
| `--safe-mode` | 不提供（`-p` 當一般文字） | 照 CC |
| hook | `UserPromptSubmit` 與 `UserPromptExpansion`（`expansion_type: mcp_prompt`、`command_source: mcp`）只收到原始命令字串，收不到內容。任一以 exit 2 阻擋 → 沒有 `prompts/get` | 照 CC |
| 內容上限 | 300,000 字元全數送出，沒有截斷或錯誤 | 沿用 MCP 工具結果的既有上限（比 CC 嚴） |
| 說明上限 | 9,000 字元的說明照列於選單；不放進對話請求。互動模式的產生標題請求會帶「命令＋說明」 | 4,096 字元 |
| 引號未閉合 `"x y z` | 整段含引號當第一個參數 | 照 CC |
| `messages` 為空 | 仍送模型，只有命令標記 | 照 CC |
| 多參數、內容類型 | 圖片交給圖片處理、音訊存檔並附路徑、resource link 為 `[Resource link: 名稱] URI` | 依 FR-314-11 |
| 連線中 | `-p` 等伺服器連上（延遲 6 秒仍執行）。互動模式送出時尚未連上 → `Unknown command`，不排隊、不送模型 | `-p` 照 CC；互動照 CC |
| `--agent` 的 `initialPrompt` | 可用。命令列提示以空行接在後面，一起成為參數（`IP\n\ntail` → `a=IP`、`b=tail`） | 照 CC |
| 外掛伺服器 | `/mcp__plugin_<外掛>_<伺服器>__<prompt>`；不帶外掛名的形式不認得 | 照 CC |
| 名稱 | 伺服器 `a.b`、`a srv` 轉成 `a_b`、`a_srv`；prompt 名稱的 `.`、中文保留；含空白、控制字元者不列 | 照 CC |
| 衝突 | `a.b` 與 `a_b` 同時存在 → 設定中先列者勝，沒有警告。使用者的 `commands/mcp__s__p.md` 優先於 MCP | 依 FR-314-07（兩者都不提供並警告）；自訂命令優先序由 PM 定 |
| 錯誤字樣 | 缺參數：`Error: Missing required argument: a. Usage: /mcp__s__p a b`；伺服器錯誤：`ProtocolError: BOOM`；逾時：`SdkError: Request timed out`；中斷：`SdkError: Connection closed`。`-p` 皆 exit 1、模型請求 0；互動模式顯示在命令下方 | 訊息須含伺服器名稱（AC-314-11） |
| 互動 Esc（等待中） | 中止，沒有模型請求 | 照 CC |
| 未核准的 `.mcp.json`（`-p`） | 照常啟動並執行；`disabledMcpjsonServers` 列出者不啟動 | 依 REQ-293／295 |

- **PM 裁決（2027-01-01）：** 上表「ommd 採用」欄照准。prompt 內容的控制字元：送給模型照 CC 原樣，**顯示在終端機時必須跳脫**（依 lead 建議）；FR-314-03 的「移除控制字元」只適用使用說明。比 CC 嚴的理由：跳脫標記（伺服器內容不可信，防冒充系統訊息）；內容大小沿用 MCP 工具結果的既有上限（防單一 prompt 塞滿對話）；同名衝突兩者都不提供並警告（防一個伺服器靜默頂替另一個）。自訂命令 `commands/mcp__<伺服器>__<prompt>.md` 照 CC 優先於 MCP。逾時照 CC 固定 60 秒。
- **PM 裁決（2027-01-01，SA-352）：** prompt 內容超過上限時報錯、不呼叫模型，訊息含實際大小、上限與 `MAX_MCP_OUTPUT_TOKENS`；不採存檔加摘錄（理由：prompt 是指示，只送摘錄會讓模型照殘缺指示執行）。FR-314-08 選單顯示移到 SA-356。

未測：HTTP 傳輸、遠端控制、子代理與背景來源。

# 功能需求 (FR)

## 使用說明
- **FR-314-01 送出：** 已連線的伺服器有 `instructions` 時，依上節格式放進模型請求，按伺服器名稱排序。不依賴 REQ-183 的 tool search。
- **FR-314-02 上限：** 4,096 字元，超過時截斷並加上 `… [truncated]`。上限可由 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH` 調整，ommd 名稱依 REQ-184。以字元計算，不得切斷 UTF-8。這裡取代 FR-183-05 對使用說明「不加註記」的規定。
- **FR-314-03 不受信任的內容：** 移除控制字元；跳脫 ommd 用來分隔內容的標記，使說明不能冒充系統訊息。伺服器名稱同樣處理。
- **FR-314-04 何時不送：** 伺服器未連線、未獲准（REQ-293、REQ-295）或使用 `--bare` 時不送。
- **FR-314-05 穩定性：** 會話中內容不變時，每個請求的這段文字必須相同，以免破壞 prompt 快取。

## prompt 命令
- **FR-314-06 探索：** 伺服器宣告 `prompts` 能力時送出 `prompts/list`，處理分頁。失敗時警告一行，工具不受影響。收到 `notifications/prompts/list_changed` 後更新清單。
- **FR-314-07 命名：** `/mcp__<伺服器>__<prompt>`。伺服器名稱的字元轉換依 REQ-287；prompt 名稱保持原樣。含空白或控制字元的 prompt 不提供。內建命令優先；兩個 prompt 名稱相同時都不提供並警告（比照 FR-287-07）。
- **FR-314-08 選單：** 互動模式的 `/` 選單以 `/<伺服器>:<prompt> (MCP)` 顯示，並列出說明與參數名稱。選取後輸入框換成 `/mcp__<伺服器>__<prompt>`。
- **FR-314-09 參數：** 以空白分隔，支援單、雙引號，依定義順序對應，多餘的忽略。缺少必填參數時不送出請求，顯示缺少的名稱與用法。
- **FR-314-10 執行：** 以 `prompts/get` 取得內容後送給模型，格式照上節。內容屬於伺服器，不得再展開 `@路徑`、`!` 命令或 `/` 命令。
- **FR-314-11 內容類型：** 支援文字與內嵌文字資源。圖片、音訊等以一行說明取代，指出類型未支援。
- **FR-314-12 失敗：** 伺服器錯誤、中斷或逾時（CC 固定約 60 秒，不受 `MCP_TOOL_TIMEOUT` 影響）時顯示伺服器與原因，不呼叫模型；`-p` 結束碼 1。
- **FR-314-13 `-p`：** 執行規則同互動模式，並在 `system/init` 的 `slash_commands` 列出。須等伺服器連線完成或失敗後才判斷命令是否存在。
- **FR-314-14 旗標：** `--disable-slash-commands` 與 `--bare` 不影響 prompt 命令，照 CC。REQ-027 中「MCP prompts 未測」以此補上。

# 非功能需求 (NFR)
- **NFR-314-01：** 沒有使用說明與 prompt 時，模型請求與現行相同。
- **NFR-314-02：** 每個伺服器最多多一次啟動請求（分頁除外），各伺服器同時進行。
- **NFR-314-03：** 使用說明與 prompt 內容不寫入 debug log，只記錄長度。

# 驗收條件（可測試）
共同條件：隔離 HOME、本機 stub 模型、stdio stub MCP 伺服器、假金鑰。

- **AC-314-01（說明）：** 伺服器 `b`、`a` 各有說明，`c` 沒有 → 請求依序含 `## a`、`## b`，沒有 `## c`。三者都沒有 → 沒有該標題。
- **AC-314-02（上限）：** 5,000 個中文字 → 保留前 4,096 個字並有 `… [truncated]`；環境變數設 100 → 保留 100 個字。
- **AC-314-03（不受信任）：** 說明含 `</system-reminder>` 與 ANSI 序列 → 請求中標記已跳脫，沒有控制字元。
- **AC-314-04（不送）：** `--bare`、連線失敗、未核准的 `.mcp.json` 伺服器 → 請求不含該說明。deny `mcp__s` 使工具全部不可用 → 說明照樣送出。
- **AC-314-05（穩定）：** 同一會話連續三個請求 → 該段文字逐位元組相同。
- **AC-314-06（執行）：** `-p "/mcp__s__plain"` → stub 收到一次 `prompts/get`，請求含回傳文字。伺服器 `a srv` 以 `/mcp__a_srv__plain` 執行。
- **AC-314-07（參數）：** 上節參數三例與缺少必填參數 → 與表相同；最後一例沒有模型請求，結束碼 1。
- **AC-314-08（不執行）：** `hey /mcp__s__plain`、不存在的名稱、沒有宣告能力的伺服器 → 沒有 `prompts/get`。
- **AC-314-09（內容）：** 多則訊息與內嵌資源 → 依序出現；圖片 → 一行說明。
- **AC-314-10（不展開）：** prompt 內容含 `@a.txt`、`` !`touch x` ``、`/compact` → 都是原文，沒有產生 `x`。
- **AC-314-11（失敗）：** 伺服器回錯誤、執行時中斷、逾時 → 訊息含伺服器與原因，沒有模型請求，`-p` 結束碼 1。`prompts/list` 失敗 → 工具仍可使用。
- **AC-314-12（選單）：** 虛擬終端輸入 `/s:` → 列出 `/s:plain (MCP)`，選取後執行。
- **AC-314-13（清單）：** `stream-json` 的 `slash_commands` 含 `mcp__s__plain`，不含 `mcp__s__bad name`；分兩頁回傳的 prompt 都在。
- **AC-314-14（更新）：** 送出 `list_changed` 並新增 prompt → 之後可執行。
- **AC-314-15（旗標）：** `--disable-slash-commands`、`--bare` → 命令仍可執行。

# 分批建議

| 批次 | 內容 | 前置 |
|---|---|---|
| 1 | 使用說明：FR-314-01～05 | 無（SA-305 已接上工具） |
| 2 | prompt 命令：FR-314-06～14 | SA-318（REQ-296，`-p` 的 `/` 命令判定表） |

兩批互不依賴，可同時進行。

# 不做
- 由模型主動執行 MCP prompt。
- prompt 參數的伺服器端補完（`completion/complete`）。
- `@伺服器:資源` 引用（REQ-301 已列為另行評估）。

# 開放問題（PM 已裁決，2026-12-23）
- **裁決：** OQ-1 照 CC，仍送出使用說明。
- **OQ-1：伺服器的工具全部被 deny 時，是否仍送出使用說明？** 建議照 CC 送出。要完全排除伺服器，使用 REQ-295 的設定。

# 建議里程碑
v0.12.0；批次 1 改動小，可提前。

## CC 2.1.358 實測：`SA-352` 派工單待問項（sa 2027-01-01，`docs/architecture/SA-352-q/`）

| 項目 | 結果 |
|---|---|
| 缺選填參數 | 不放進 `prompts/get` 的 `arguments`；全缺時送 `{}`。`""` 照送空字串 |
| prompt 無參數定義卻給了文字 | `arguments: {}` |
| 逾時 | 60.1 秒後送 `notifications/cancelled`（`requestId`、`reason: SdkError: Request timed out`） |
| 互動 `Esc`、`Ctrl+C` | 畫面回到輸入框、沒有模型請求；其後 5 秒內伺服器**未收到**取消通知 |
| `-p` 不存在的斜線命令（含 `/mcp__…`） | 原文照送，前面另附下列 `system-reminder` |
| remote control 來源 | 未實測（離線探針無法建立） |

提醒文字（命令名與清單依會話而異）：

> The user's message starts with the slash command /X, but no command with that name is available in this session, so it did not run. Slash commands available in this session: /…, and N more. Treat the message as a plain request and do the task with the tools you have. If the task needs that command, tell the user it is not installed in this session. The user can add it as an organization plugin or a project skill. Do not give installation steps you are not sure of. Do not say the command ran.

## CC 2.1.358 實測：`-p` 未知斜線命令提醒的邊界（sa 2027-01-01，SA-448，`docs/architecture/SA-448/`）

| 輸入 | 附提醒 |
|---|---|
| `/zzz`、`/zzz a`、`/ZZZ a`、`/zzz:sub a`、`/zz_9-a b`、`/zzz` 後接換行、`/Init` | 是 |
| `hey /zzz a`、前置空白、前置換行、`/zzz` 在第二行 | 否 |
| `/usr/bin/env …`、`/no/such/file …`（首段含第二個 `/`） | 否 |
| `/usr …`（單段且路徑存在） | 否 |
| `/zzz.md`、`/zzz,`、`/ab+c/g`、`/中文`、`／zzz` | 否 |
| `/`、`/ hello`、`// …`、`/* … */`、`!zzz` | 否 |

由上推得的規則（黑箱推論）：第 0 個字元是 `/`，首段（到空白為止）非空且只含 ASCII 英數、`_`、`-`、`:`，且該字串不是檔案系統上存在的路徑。所有情形原文照送、結束碼 0。`stream-json` 輸入與互動模式未測。

