# REQ-027：`--disable-slash-commands` 停用所有 skills 與命令

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf；backlog SA-027，v0.9.0）

## 功能描述
`--disable-slash-commands` 讓本次 session 不提供任何 skill 與斜線命令（內建命令、自訂命令、skills、外掛 skills 全部）：清單為空、模型拿不到 `Skill` 工具、使用者輸入 `/名稱` 不會被執行。session 本身照常啟動與對話，hooks、外掛載入、CLAUDE.md、其他工具都不受影響。

## 現況（ommd，main 1ef284d1a）
- 參數：`crates/oh-my-moda-cli/src/args.rs:97-99`（說明「Disable all slash commands」）。
- 互動模式：`crates/oh-my-moda-cli/src/commands/default.rs:248-251`，旗標存在時印 `Error: slash commands are disabled` 並 `exit(2)`，**session 根本不啟動**（PM DONE-NOEVID 註記屬實；rc.11 位於 `:256`）。
- `-p`：`commands/default.rs` 的 print 分支（`:140-245`）不讀此旗標；`print_debug`／`print_output_style`／`print_permissions`（`:154`）照常攔截 `/debug`、`/output-style`、`/permissions`。
- 互動迴圈：`interactive.rs:429-435` 只要輸入以 `/` 開頭就交給 `SlashCommandHandler`，沒有停用分支。
- 全 repo 只有 `args.rs:99` 與 `default.rs:248` 兩處引用 `disable_slash_commands`。
- REQ-126（slash 參數補全）FR-126-05 依賴本 REQ：停用時補全與選單 Enter 語意一併停用。

## Claude Code 行為（來源）

### 官方說明
- `claude --help`（CC 2.1.353，2026-12-20 本機執行）：
  > `--disable-slash-commands` Disable all skills and commands
- CLI reference（https://code.claude.com/docs/en/cli-reference ，2026-12-20 擷取）：
  > `--disable-slash-commands` | Disable all skills and commands for this session | `claude --disable-slash-commands`

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 本機假 Anthropic Messages API（port 18417），隔離 `CLAUDE_CONFIG_DIR`、假金鑰 `sk-ant-dummy-000`。
- 測試專案含 CLAUDE.md（標記字串）、專案 skill `xskill`、專案命令 `ycmd`（本文含 `$ARGUMENTS`）；user skill `uskill`；`--plugin-dir` 外掛 p1（skill `pskill`、hooks）；專案 settings 內 SessionStart／UserPromptSubmit command hooks。
- `-p`：`claude -p <prompt> --output-format stream-json --verbose [--disable-slash-commands]`。
- 互動：tmux 160×45 啟動 `claude --disable-slash-commands`，送鍵後擷取畫面。
- 證據：`/tmp/cc-sa017/out/<案例>/`（stdout.json、api.jsonl、hook.log），暫存、未進 repo；互動畫面以下表文字為準。

**`-p` 模式**

| # | 情境 | 未加旗標 | `--disable-slash-commands` |
|---|---|---|---|
| D01 | init `slash_commands` | 46 項（含 xskill、ycmd、compact、init…） | `[]` |
| D02 | init `skills` | 17 項（含 xskill） | `[]` |
| D03 | init `terminal_slash_commands` | `["doctor","color","focus","reload-plugins"]` | `null`（欄位為 null） |
| D04 | 工具清單中的 `Skill` | 有（init 21 項） | **移除**（init 20 項，其餘不變） |
| D05 | 送模型的請求是否提到 xskill／ycmd | 有（skill 清單） | 無 |
| D06 | prompt `/xskill` | 展開：`<command-name>/xskill</command-name>` ＋ skill 本文 | 原文 `/xskill` 當一般文字送模型，結果 `DONE`，exit 0 |
| D07 | prompt `/ycmd hello` | 展開：`<command-args>hello</command-args>` ＋ `CMDBODY… hello` | 原文 `/ycmd hello` 送模型 |
| D08 | prompt `/compact` | 結果 `Error: No messages to compact`，不送模型 | 結果 `/compact isn't available in this environment.`（`is_error:false`，`subtype:success`），不送模型 |
| D09 | prompt `/nosuch` | 原文送模型 | 原文送模型 |
| D10 | 專案 hooks（SessionStart、UserPromptSubmit） | 執行 | **執行**（旗標不影響 hooks） |
| D11 | `--plugin-dir` 外掛 | 載入，hooks 執行，skill 在清單 | 外掛照載（init `plugins` 有 p1）、hooks 執行；`skills`／`slash_commands` 仍為 `[]` |
| D12 | CLAUDE.md | 載入 | 載入 |
| D13 | exit code | 0 | 0 |

**互動模式（tmux）**

| # | 操作 | 未加旗標 | `--disable-slash-commands` |
|---|---|---|---|
| I01 | 啟動 | 正常進入輸入框 | **正常進入輸入框**（不報錯、不退出） |
| I02 | 輸入 `/` | 跳出命令選單（`/uskill`、`/ycmd`、`/xskill`、`/add-dir`…） | 不跳選單 |
| I03 | 輸入 `/help` 未按 Enter | — | 輸入框上方顯示 `No commands match "/help"` |
| I04 | `/help`、`/xskill`、`/exit`、`/nosuch` 按 Enter | `/nosuch` → `Unknown command: /nosuch` | 皆顯示 `Unknown command: /<名稱>`，**不送模型**（mock API 請求數 0） |
| I05 | `/ycmd hi` 按 Enter | — | 兩行：`Unknown command: /ycmd`、`Args from unknown skill: hi`，不送模型 |
| I06 | `/tmp/cc-sa017 what is here`（路徑開頭） | — | 當一般訊息送模型 |
| I07 | `hello` | 送模型 | 送模型，回覆 `DONE` |

**未在本機測得**
- 互動模式下鍵盤快捷鍵觸發的命令（如 Ctrl 系列綁定的命令）是否也停用：未測。
- MCP prompts（`/mcp__…`）：本 stub MCP 未提供 prompts，未測。

## 使用者故事
- 作為把使用者輸入轉給 ommd 的整合者，我加 `--disable-slash-commands` 後，使用者文字開頭的 `/` 不會觸發任何命令或 skill。
- 作為受控環境管理者，我不希望模型自行呼叫 skill，加旗標後模型拿不到 `Skill` 工具。
- 作為從 Claude Code 搬腳本的使用者，加這個旗標後 session 照常啟動，不會像現在一樣 exit 2。

## 功能需求（FR）
- **FR-027-01 照常啟動**：旗標存在時互動模式與 `-p` 都正常啟動與對話；移除 `default.rs:248-251` 的錯誤退出。
- **FR-027-02 清單為空**：內建命令、自訂命令、skills（專案、使用者、外掛、`--add-dir`）全部不註冊；`-p` stream-json init 的 `slash_commands`、`skills` 為 `[]`（ommd init 尚無這兩個欄位時，依 OQ-2 補齊）。
- **FR-027-03 移除 `Skill` 工具**：模型的工具清單不含 `Skill`（ommd 對應工具），其他工具不變；送模型的請求不含 skill 清單說明。
- **FR-027-04 `-p` 的 `/` 開頭 prompt**：
  - 一般情況：原文當一般使用者訊息送模型，不展開 skill／命令內容（D06、D07、D09）。
  - 內建命令名（如 `/compact`、`/debug`、`/output-style`、`/permissions`）：不執行、不送模型，結果文字為 `/<名稱> isn't available in this environment.`，`is_error:false`，exit 0（對標 D08；內建命令名清單的判定見 OQ-1）。**清單不含 `code-review` 與 `review`**：CC 把這兩個歸為 skill，因此加旗標時 `-p "/code-review"`、`"/review"` 以原文送模型，不執行審查，也不顯示上述訊息（PM 2026-12-24 以 CC 2.1.357 實測）。
- **FR-027-05 互動模式的 `/` 開頭輸入**：
  - 輸入 `/` 不顯示命令選單或補全；輸入中顯示 `No commands match "/<輸入>"`。
  - Enter 後顯示 `Unknown command: /<名稱>`；有參數時再顯示 `Args from unknown skill: <參數>`；不送模型（I04、I05）。
  - 包含 `/exit`、`/quit`；離開改用 Ctrl-C／Ctrl-D（ommd 的無斜線 `exit`／`quit` 字詞照常可用，PM 裁決 OQ-3）。
  - 以 `/` 開頭但為路徑的輸入（第一個詞含第二個 `/`）照一般訊息送模型（I06；判定規則與未加旗標時相同）。
- **FR-027-06 不影響其他機制**：hooks、外掛載入（除其 skills／命令外）、CLAUDE.md／AGENTS.md、MCP 工具、權限、`--tools` 都不受影響（D10～D12）。
- **FR-027-07 REQ-126 連動**：停用時 slash 參數補全與選單 Enter 語意一併停用（REQ-126 FR-126-05）。
- **FR-027-08 說明文字**：`--help` 改用 CC 原文 `Disable all skills and commands`（PM 裁決 OQ-4）。

## 非功能需求（NFR）
- NFR-027-01：旗標只在啟動時決定，session 內不可由其他命令恢復（因為命令全停用）。
- NFR-027-02：`-p` 的 stdout（json／stream-json）只有合法 JSON 行，不混入提示文字。
- NFR-027-03：停用時不讀取 skills／commands 目錄（啟動不因 skill 檔數量變慢）。

## 驗收條件（AC）
皆以 mock Messages API 記錄請求；測試專案含專案 skill `xskill`（本文標記 SKILLBODY）、命令 `ycmd`（本文標記 CMDBODY ＋ `$ARGUMENTS`）、SessionStart command hook（寫入標記檔）。
- AC-027-01：`ommd --disable-slash-commands -p go --output-format stream-json` → exit 0；init `slash_commands` 與 `skills` 為 `[]`；init `tools` 不含 Skill，且與不加旗標時相比只少 Skill；SessionStart 標記檔存在。
- AC-027-02：`-p "/xskill"` 加旗標 → 送模型的 user 文字為 `/xskill` 原文，請求不含 SKILLBODY；不加旗標 → 含 SKILLBODY。
- AC-027-03：`-p "/ycmd hello"` 加旗標 → 送模型原文 `/ycmd hello`，不含 CMDBODY。
- AC-027-04：`-p "/compact"` 加旗標 → mock API 收到 0 個請求；結果 `result` 為 `/compact isn't available in this environment.`，`is_error:false`，exit 0。
- AC-027-05：互動模式（pty／tmux）以 `ommd --disable-slash-commands` 啟動 → 出現輸入提示，process 未退出；輸入 `/xskill` Enter → 畫面含 `Unknown command: /xskill`，mock API 請求數 0；輸入 `/ycmd hi` Enter → 畫面含 `Unknown command: /ycmd` 與 `Args from unknown skill: hi`；輸入 `hello` Enter → mock API 收到 1 個請求。
- AC-027-06：互動模式加旗標，輸入 `/` 後 1 秒內畫面不出現命令選單列（不含任何 `/compact`、`/xskill` 字樣）。
- AC-027-07：不加旗標時，互動與 `-p` 的斜線命令行為與現行相同（回歸）。
- AC-027-08：加旗標，`-p "/code-review"`、`-p "/review"` 各一次 → 送模型的 user 文字為原文，結果不含 `isn't available in this environment.`。現有測試 `d138_print_code_review.rs` 不改。

## 相依
- REQ-126（slash 參數補全）FR-126-05。
- REQ-016-tools（`Skill` 工具在工具清單中的處理）。
- REQ-021（`--bare`）：skill 載入開關可共用。
- ommd `-p` 對 `/skill` 展開的支援（目前 `-p` 只特別處理 `/debug`、`/output-style`、`/permissions`，`commands/default.rs:154`）：FR-027-04 的「不展開」在 ommd 現況天然成立，但 AC-027-02 的對照組（不加旗標時展開）依賴該功能另案落地；未落地前 AC-027-02 只驗加旗標那半。

## 建議里程碑
開放線（v0.9.0 起，依 backlog SA-027；SPRINT-FOCUS 期間不派）。FR-027-01（不再 exit 2）可單獨先做。

## 優先序與規模
P2／S～M：FR-027-01、FR-027-04 屬 S；清單與 `Skill` 工具移除、互動畫面文字屬 M（需在 slash handler 與 skill 載入處加總開關）。

## 依賴關係圖
```mermaid
graph LR
  R027[REQ-027 停用斜線命令 SA-027] --> R126[REQ-126 slash 參數補全]
  R016[REQ-016-tools Skill 工具] --> R027
  R021[REQ-021 bare 共用載入開關] --- R027
  PSK[ommd -p skill 展開 另案] -.-> R027
```

## 開放問題
- **OQ-1（Lead）`-p` 中哪些名稱算「內建命令」**
  - CC 對 `/compact` 回 `isn't available in this environment.`，對 `/xskill`（使用者 skill）與 `/nosuch` 則原文送模型。
  - 建議：以 ommd 內建 slash 命令註冊表的名稱為準（含 `-p` 特別攔截的 `/debug`、`/output-style`、`/permissions`）；自訂命令與 skills 不算內建，原文送模型。
- **OQ-2（Lead）ommd init 欄位**
  - ommd `-p` init 目前只有 session_id／model／cwd／tools／claude_code_version（`commands/default.rs:185-193`），沒有 `slash_commands`／`skills`。
  - 建議：本 REQ 只要求在欄位存在時為 `[]`；補欄位併入 stream-json init 對齊的另案（REQ-031 範圍），AC-027-01 在欄位補齊前改驗「請求不含 skill 清單、tools 不含 Skill」。
- **OQ-3（PM）ommd 無斜線 `exit`／`quit` 字詞**
  - ommd 互動模式接受無斜線的 `exit`／`quit`（`interactive.rs:372` 註解）；CC 無此行為（CC 會把 `exit` 當訊息送模型，未在本 REQ 實測）。
  - 建議：本 REQ 不改，停用旗標下仍可用 `exit`／`quit` 離開；是否對標 CC 另案處理。
- **OQ-4（PM）說明文字**
  - 現行說明「Disable all slash commands」比 CC「Disable all skills and commands」範圍窄，易誤解為只影響斜線輸入。建議改用 CC 文字。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-3：不改；無斜線的 `exit`／`quit` 照常可用。
  - OQ-4：`--help` 改為 CC 文字（FR-027-08 已改）。
  - OQ-1、OQ-2：交 Lead。

## 變更紀錄
- 初版：依 `claude --help` 建立（AC-027-01 為「Desktop mode requested…」佔位）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：CC 旗標語意為「停用所有 skills 與命令」而非「`/` 輸入轉一般文字」；補 `--help` 與 CLI reference 引文；`-p` 黑箱實測 D01～D13（清單為空、移除 Skill 工具、`/skill` 原文送模型、內建命令回 `isn't available in this environment.`、hooks 照常）與互動 tmux 實測 I01～I07（照常啟動、無選單、`Unknown command:` 不送模型）；確認 ommd 互動模式 exit 2 缺陷（`commands/default.rs:248-251`）與 `-p` 未處理；新增 OQ-1～4。
- 2026-12-20：PM 採用（d5db65cdf），OQ-3／OQ-4 裁決寫入，FR-027-04、FR-027-08 同步。
- 2026-12-24：FR-027-04 註明內建命令名清單不含 `code-review`、`review`，新增 AC-027-08（PM 裁決 a013fe6e1）。
