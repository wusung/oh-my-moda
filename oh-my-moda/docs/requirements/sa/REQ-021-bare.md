# REQ-021：`--bare` 最小模式

**狀態：** PM 已採用（2026-12-20，backlog cd7d4f53c；backlog SA-021，v0.9.0）

## 功能描述
`--bare`（或環境變數 `OMMD_SIMPLE=1`／`CLAUDE_CODE_SIMPLE=1`）讓腳本化呼叫以最小環境啟動：不自動探索 hooks、skills、自訂命令、子代理、MCP 伺服器、auto memory 與 CLAUDE.md；system prompt 精簡；模型只拿到 Bash、檔案讀取、檔案編輯三個工具。需要的內容由操作者以旗標明確提供（`--append-system-prompt`、`--settings`、`--mcp-config`、`--agents`、`--plugin-dir`、`--add-dir`）。**managed 以外的 hooks 在 bare 下都不執行**，包括 `--settings` 與 `--plugin-dir` 帶進來的。設定檔的權限規則照常生效。

## 現況（ommd，main 1ef284d1a）
- 參數：`crates/oh-my-moda-cli/src/args.rs:151-156`，註解寫明「bare mode—minimal system prompt with zero extra injection」，實際只做一件事：
  - `crates/oh-my-moda-agent/src/agent.rs:529-533`：`!self.bare` 時才加入 scratchpad 說明段（REQ-197 OQ-3 裁決）。
  - `--help` 也寫明只有這個效果（`args/help.rs:70-71`）。
- 傳入點：`-p` 為 `commands/default.rs:153`，互動為 `interactive.rs:117`，都只呼叫 `with_bare(args.bare)`。
- **hooks 照常執行**（PM 註記屬實）：`agent/src/loop_.rs:237` `Hooks::new(settings…)` 不看 bare，PreToolUse／Stop 於 `loop_.rs:560,888,1101` 照常呼叫。
- AGENTS.md／CLAUDE.md 照常載入：`agent.rs:301` 無條件呼叫 `load_claude_md()`，`agent.rs:520-522` 注入 system prompt。
- 工具集合不變：`-p` 依 `get_effective_tools_tools`（`commands/default.rs:157`）、互動固定註冊 8 個工具＋MCP（`interactive.rs:121-131`），不受 bare 影響。
- 未處理：skills／自訂命令／子代理探索、專案 `.mcp.json`、auto memory、背景工作、`CLAUDE_CODE_SIMPLE` 環境變數（全 repo 無此字串）、system prompt 精簡。
- REQ-197 FR-197-03 把 bare 定義為「只管 prompt、機制照常」，與 CC 語意（停用探索與 hooks）範圍不同，見 OQ-4。

## Claude Code 行為（來源）

### 官方說明
- `claude --help`（CC 2.1.353，2026-12-20 本機執行）全文：
  > `--bare` Minimal mode: skip hooks (those defined in settings and by installed plugins; features built into Claude Code and the hooks of your organization's managed plugins are unaffected), LSP, plugin sync, attribution, auto-memory, background prefetches, keychain reads, and CLAUDE.md auto-discovery. Sets CLAUDE_CODE_SIMPLE=1. Anthropic auth is strictly ANTHROPIC_API_KEY or apiKeyHelper via --settings (OAuth and keychain are never read). Third-party providers (Bedrock/Vertex/Foundry) use their own credentials. Skills still resolve via /skill-name. Explicitly provide context via: --system-prompt[-file], --append-system-prompt[-file], --add-dir (CLAUDE.md dirs), --mcp-config, --settings, --agents, --plugin-dir.
- 同一 `--help` 的 `--system-prompt-snapshot`：
  > on (the default, except under --bare outside cloud and background sessions)
- CLI reference（https://code.claude.com/docs/en/cli-reference ，2026-12-20 擷取）：
  > `--bare` | Minimal mode: skip auto-discovery of your hooks and of skills, custom commands, subagents, MCP servers, auto memory, and CLAUDE.md so scripted calls start faster. Skills in a directory you pass with `--add-dir` still load. Claude has access to Bash, file read, and file edit tools. Sets `CLAUDE_CODE_SIMPLE`.
- Headless「Start faster with bare mode」（https://code.claude.com/docs/en/headless ，2026-12-20 擷取）節錄：
  > In bare mode, Claude Code still reads settings files and their permission rules, but a hook in `~/.claude/settings.json` or an MCP server in the project's `.mcp.json` won't run. A directory you name with `--add-dir` is a special case: bare mode loads skills from its `.claude/skills/` folder, but still skips its `.claude/commands/` and `.claude/agents/` folders.

  > Hooks still don't run in bare mode when you pass them with `--settings`, or in the `hooks/hooks.json` or `hooks` manifest key of a plugin you load with a flag. Agent SDK hook callbacks don't run either. Don't use bare mode for a run that needs these hooks.

  > **MCP servers**: only servers supplied on the command line connect, for example with `--mcp-config`. … **System reminders**: Claude receives your prompts and the tool results without the system reminders Claude Code would add alongside them. … **Background tasks**: Claude can't run background commands or background subagents …

  > `--bare` is the recommended mode for scripted and SDK calls that don't need hooks, and will become the default for `-p` in a future release.

  > To use the Anthropic API in bare mode, set `ANTHROPIC_API_KEY` in the environment, … or supply an `apiKeyHelper` in the `--settings` JSON. In this mode, Claude Code doesn't use your claude.ai login, your Console login, or the `CLAUDE_CODE_OAUTH_TOKEN` variable.

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 本機假 Anthropic Messages API（port 18417），隔離 `CLAUDE_CONFIG_DIR`、假金鑰 `sk-ant-dummy-000`。
- 測試專案含：`CLAUDE.md`（標記字串）、專案 skill `.claude/skills/xskill`、專案命令 `.claude/commands/ycmd.md`；user skill `$CLAUDE_CONFIG_DIR/skills/uskill`；`--plugin-dir` 外掛 p1（skill `pskill`、`hooks/hooks.json` 的 SessionStart／UserPromptSubmit）；`--add-dir` 目錄 extra（`.claude/skills/askill`）；stub stdio MCP 伺服器（工具 `ping`）。
- hooks：SessionStart、UserPromptSubmit、PreToolUse command hook，各自 append 到標記檔。
- 指令基底：`claude -p <prompt> --output-format stream-json --verbose <參數>`。
- 證據：`/tmp/cc-sa017/out/<案例>/`（stdout.json、api.jsonl、hook.log），暫存、未進 repo。

| # | 情境 | 非 bare | `--bare` |
|---|---|---|---|
| B01 | 專案設定 hooks（3 種事件） | 全部執行 | **全部不執行** |
| B02 | 同樣 hooks 改由 `--settings <file>` 提供 | — | **不執行** |
| B03 | `--plugin-dir` 外掛的 hooks/hooks.json | 執行（PluginSessionStart、PluginUPS） | **不執行** |
| B04 | 專案設定 `permissions.allow: ["Bash(touch *)"]`，模型呼叫 `touch probe.txt` | 執行 | **執行**（設定的權限規則照常讀取）；`--settings` 提供的 allow 同樣生效 |
| B05 | init `tools` | 21 個（見 REQ-016 T01） | **Bash, Edit, Read** |
| B06 | `--bare --tools default` | — | Bash, Edit, Read |
| B07 | `--bare --tools Read,Write,Glob,Grep` | — | **只有 Read**（bare 的工具上限是 Bash／Edit／Read，`--tools` 只能再縮小） |
| B08 | CLAUDE.md 內容進入請求 | 有 | **無** |
| B09 | system prompt | 約 7.3k 字元 | 只有三段：計費標頭、`You are a Claude agent, built on Anthropic's Claude Agent SDK.`、`CWD: <cwd>\nDate: <日期>`（共 330 字元）；第一則 user 訊息不帶任何 system-reminder |
| B10 | init `memory_paths` | 有 auto 路徑 | `null`（auto memory 關閉） |
| B11 | init `skills`／`slash_commands` 中的專案 xskill、ycmd 與 user uskill | 都在 | **都不在**；內建命令（`compact`、`init`…）仍在（46 → 44 項） |
| B12 | prompt `/xskill`、`/ycmd hello`、`/uskill` | 展開 skill／命令內容送模型 | **不展開**，原文 `/xskill` 等當一般文字送模型 |
| B13 | `--plugin-dir` 外掛 skill `/p1:pskill`、`--add-dir` 目錄 skill `/askill` | 展開 | **仍展開**（init `skills` 列出 askill、p1:pskill） |
| B14 | `Skill` 工具 | 有 | 無（B05） |
| B15 | `--mcp-config` 提供的 MCP | 連線 | **連線**，init `tools` 為 Bash, Edit, Read, mcp__t__ping |
| B16 | 專案 `.mcp.json`＋`enableAllProjectMcpServers:true` | 連線（source `project`） | **不連線** |
| B17 | 模型對 Bash 傳 `run_in_background:true` | — | InputValidationError（訊息：An unexpected parameter run_in_background was provided，參數名原文帶反引號）；bare 下 Bash schema 只有 command／dangerouslyDisableSandbox／description／timeout |
| B18 | Bash 子程序 `printenv CLAUDE_CODE_SIMPLE` | — | `1` |
| B19 | 不給 `--bare`、只設環境變數 `CLAUDE_CODE_SIMPLE=1` | — | 與 `--bare` 相同：hooks 不執行、tools 為 Bash/Edit/Read、system prompt 330 字元 |
| B20 | `/compact`（內建命令） | `Error: No messages to compact` | 同左（內建命令照常） |
| B21 | init `plugins` | 內建外掛＋p1 | 同左（外掛照載，只是 hooks 不跑） |
| B22 | init `apiKeySource` | `ANTHROPIC_API_KEY` | `ANTHROPIC_API_KEY` |
| B23 | （CC 2.1.357，2026-12-24）只在 settings 的 `env` 設 `CLAUDE_CODE_SIMPLE: "1"`；輸出：`ommd-sandbox/sa-tmp/sa-oq/p21.txt` | — | 使用者層、`--settings`：**啟用** bare。專案層、local 層：不啟用，hooks 與 CLAUDE.md 照常，子程序也沒有這個變數。啟動環境為 `1` 而專案層設 `0`：仍是 bare |

**未在本機測得**
- OAuth／keychain 不讀取：本環境沒有 OAuth 登入（隔離設定目錄），無法對照；依官方文字。
- LSP、plugin sync、attribution、background prefetches：黑箱無可觀察輸出，依官方文字。
- managed plugins 的 hooks 不受影響：本機無 managed 設定，未測。
- 互動模式 `--bare`：未測，以 `-p` 結果與文件為準。
- `--add-dir` 目錄的 CLAUDE.md：非 bare 下本機也未載入（需另設環境變數），未能比較。

## 使用者故事
- 作為 CI 維護者，我在別人的 repo 跑 `ommd --bare -p …`，repo 內的 hooks、MCP 伺服器、CLAUDE.md 都不會被執行或注入，結果可預測。
- 作為腳本作者，我用 `--bare --append-system-prompt … --mcp-config …` 只帶入我明確提供的內容，啟動更快。
- 作為從 Claude Code 搬腳本的使用者，`CLAUDE_CODE_SIMPLE=1` 在 ommd 有相同效果。

## 功能需求（FR）
- **FR-021-01 啟用方式**：`--bare` 旗標、環境變數 `OMMD_SIMPLE=1`（主變數）或 `CLAUDE_CODE_SIMPLE=1`（CC 相容）任一皆啟用 bare；`-p` 與互動模式皆適用。啟用後在 Bash 子程序與 hook 環境**兩個變數都設為 `1`**（PM 裁決 OQ-2）。
  - **settings 的 `env`（2026-12-24）：** 專案層與 local 層設這兩個變數不得啟用 bare，也不傳給子程序。使用者層與 `--settings` 設為 `1` 時啟用。兩者都照 CC（B23）。理由：專案檔由 repo 內容控制，不能讓它關掉使用者的防護 hook。
  - 任何層都不能關閉已由旗標或啟動環境啟用的 bare。
  - 是否啟用在啟動時決定一次並保存；會話中重新載入設定不改變結果。
- **FR-021-02 hooks 全部不執行**：settings（user／project／local）、`--settings`、`--plugin-dir`／已安裝外掛的 hooks，所有事件（SessionStart、UserPromptSubmit、PreToolUse、PostToolUse、Stop 等）一律不執行。例外：managed 設定與組織 managed plugin 的 hooks 照常執行（Lead 裁決 OQ-3）。CC `--help` 只寫 managed plugin 的 hooks 不受影響；managed 設定檔的 hooks 照常執行是 ommd 的決定，沒有 CC 實測。
  - managed 設 `disableAllHooks: true` 時，managed hooks 也不執行。
  - managed 的 `disableAllHooks` 或 `allowManagedHooksOnly` 不是布林時，bare 下仍啟動失敗（AC-167-07、AC-167-14）。
- **FR-021-03 設定照讀**：settings 檔的權限規則、模型等非 hooks、非 MCP 設定照常讀取與生效（對標 B04）。
- **FR-021-04 不載入 CLAUDE.md／AGENTS.md**：自動探索的專案與使用者層都不載入。
- **FR-021-05 不探索 skills／命令／子代理**：
  - 專案與使用者層的 skills、`.claude/commands/`、`.claude/agents/` 不載入；`/名稱` 不展開，原文當一般文字送模型（B12）。
  - `--plugin-dir` 外掛的 skills 與 `--add-dir` 目錄 `.claude/skills/` 照常載入並可 `/名稱` 呼叫（B13）；`--add-dir` 的 commands／agents 不載入。
  - `--agents` 提供的子代理照常。
  - 內建斜線命令照常。
- **FR-021-06 MCP**：只連 `--mcp-config` 提供的伺服器；專案 `.mcp.json`、使用者設定的 MCP 不連線（B15、B16）。
- **FR-021-07 工具上限**：bare 下內建工具上限為 Bash、Edit、Read；`--tools` 只能從中再挑（B06、B07）；MCP 工具另計。`Skill`、`Agent` 等不提供。
- **FR-021-08 精簡 system prompt**：system prompt 只含身分句與 `CWD:`／`Date:` 兩行（對標 B09），再加上 `--system-prompt`／`--append-system-prompt` 內容；不加 scratchpad、輸出風格、工具使用指引、環境區塊等其他段落；user 訊息不附加 system-reminder。身分句固定為 `You are ommd, an AI assistant running in the terminal.`，其後接 `CWD:`、`Date:` 兩行（Lead 裁決 OQ-5）。
- **FR-021-09 auto memory 與背景工作關閉**：不載入 auto memory；Bash 不接受 `run_in_background`，背景子代理不可用（B10、B17）。
- **FR-021-10 system prompt snapshot**：bare 下 snapshot 預設 off（對標 `--help` `--system-prompt-snapshot` 說明；依 REQ-155）。
- **FR-021-11 認證**：CC bare 只認 `ANTHROPIC_API_KEY` 或 `--settings` 的 `apiKeyHelper`。ommd 走 moda 端點，見 OQ-1。
- **FR-021-12 輸出**：`-p` stream-json init 反映 bare 結果：`tools` 為 bare 集合、`skills`／`slash_commands` 不含被略過的項目、`memory_paths` 為 null。
- **FR-021-13 文件**：`--help` 的 `--bare` 說明改寫為上述範圍（取代 `args/help.rs:70-71` 現行「只省略 scratchpad 說明」）。

## 非功能需求（NFR）
- NFR-021-01：bare 啟動不得讀取被略過的來源（不開檔、不啟動 hook 子程序、不啟動專案 MCP 子程序），以 strace 或 stub 標記檔可驗證。
- NFR-021-02：bare 下的 `-p` 啟動時間不高於非 bare（同環境、同參數，取 5 次中位數）。
- NFR-021-03：bare 不改變權限判定結果（同一設定，bare 與非 bare 對同一工具呼叫的放行／拒絕一致，hooks 造成的差異除外）。

## 驗收條件（AC）
皆以 mock Messages API 記錄請求；測試專案含 CLAUDE.md（標記字串）、AGENTS.md（標記字串）、專案 skill `xskill`、命令 `ycmd`、專案 settings 內 SessionStart／UserPromptSubmit／PreToolUse command hooks（寫入標記檔）。
- AC-021-01：`ommd --bare -p go --output-format stream-json`，mock 模型呼叫一次允許的 Bash → 標記檔不存在（三種 hook 都沒跑）；不加 `--bare` 時三種都跑。
- AC-021-02：同 AC-021-01，hooks 改放 `--settings <file>`，或放在 `--plugin-dir` 外掛的 `hooks/hooks.json` → `--bare` 下都不執行。
- AC-021-03：專案 settings `permissions.allow:["Bash(touch *)"]`，`--bare` 下模型呼叫 `touch probe.txt` → probe.txt 建立。
- AC-021-04：`--bare` 的請求 body 不含 CLAUDE.md／AGENTS.md 標記字串；system prompt 不含 scratchpad 說明、輸出風格段，含 `CWD:` 與 `Date:`。
- AC-021-05：`--bare` 的 init `tools` 為 Bash、Edit、Read（名稱依 REQ-016 FR-016-02）；`--bare --tools Read,Write` 只有 Read。
- AC-021-06：`--bare -p "/xskill"` → 送模型的 user 文字為 `/xskill` 原文、不含 skill 內容；`--bare --plugin-dir <p1> -p "/p1:pskill"` 與 `--bare --add-dir <extra> -p "/askill"` → 送模型的內容含該 skill 本文。
- AC-021-07：專案 `.mcp.json`（stub MCP），核准寫在使用者層設定（`enableAllProjectMcpServers: true`），不寫在專案層；先確認不加 `--bare` 時會連線作為對照：`--bare` 下 init 無該伺服器、stub 未被啟動；改用 `--mcp-config` 提供 → init 有該 MCP 工具。
- AC-021-08：`--bare` 下 mock 模型呼叫 Bash `printenv OMMD_SIMPLE CLAUDE_CODE_SIMPLE > probe.txt`（bypassPermissions）→ 檔案內容為兩行 `1`。
- AC-021-09：不給 `--bare`，分別只設 `OMMD_SIMPLE=1`、只設 `CLAUDE_CODE_SIMPLE=1` → 兩種情況結果都與 AC-021-01、AC-021-04、AC-021-05 相同。
- AC-021-10：`--bare` 下 mock 模型對 Bash 傳 `run_in_background:true` → 不執行，tool_result `is_error:true`。
- AC-021-11：`--bare -p "/compact"` 的結果與非 bare 相同（內建命令照常）。
- AC-021-12（managed hooks）：managed 與使用者層各有一個 PreToolUse hook。`--bare` → 只有 managed 的執行。managed 再加 `disableAllHooks: true` → 兩個都不執行。
- AC-021-13（settings `env`）：不加 `--bare`，`OMMD_SIMPLE=1` 與 `CLAUDE_CODE_SIMPLE=1` 各測一次：
  - 寫在 `.claude/settings.json` 或 `.claude/settings.local.json` → 使用者層的 hook 仍執行，工具清單不變，子程序沒有該變數；
  - 寫在使用者層或 `--settings` → 結果同 AC-021-09。
- AC-021-14（身分句）：`--bare` 的 system prompt 為身分句、`CWD:`、`Date:` 三行，不含其他段落。

## 相依
- REQ-016-tools（工具名稱、`--tools` 交集）。
- REQ-197（scratchpad）：FR-197-03 的 bare 語意須依 OQ-4 調整。
- REQ-155（system prompt snapshot）：bare 預設 off。
- REQ-030（hooks）：需要一個集中開關讓所有 hook 事件可整體停用。
- REQ-008（AGENTS.md 階層）、REQ-005（MCP）、skills／commands 載入相關 REQ。
- REQ-027（`--disable-slash-commands`）：skill 載入開關可共用。

## 建議里程碑
開放線（v0.9.0 起，依 backlog SA-021；SPRINT-FOCUS 期間不派）。可拆兩步：第一步 FR-021-01～04（hooks、CLAUDE.md、環境變數），第二步其餘探索與 prompt 精簡。

## 優先序與規模
P2／M：hooks 停用、CLAUDE.md 略過、環境變數屬 S；skills／MCP 探索過濾、工具上限、system prompt 精簡、背景工作關閉屬 M。hooks 停用是安全面（不在陌生 repo 執行指令），建議優先。

## 依賴關係圖
```mermaid
graph LR
  R030[REQ-030 hooks 集中開關] --> R021[REQ-021 bare SA-021]
  R016[REQ-016-tools 工具集合] --> R021
  R197[REQ-197 scratchpad bare 語意] --> R021
  R155[REQ-155 prompt snapshot] --> R021
  R008[REQ-008 AGENTS 載入] --> R021
  R005[REQ-005 MCP 載入] --> R021
```

## 開放問題
- **OQ-1（PM）認證**
  - CC bare 只認 `ANTHROPIC_API_KEY`／`apiKeyHelper`，不讀 OAuth 與 keychain。ommd 對 moda 端點用自己的 token 來源。
  - 建議：bare 下 ommd 的 moda 認證照常（moda 平台需要的例外，記理由：ommd 沒有 claude.ai OAuth 概念）；若 ommd 有 keychain／OAuth 類來源，bare 下不讀，只讀環境變數與 `--settings` 的 helper。
- **OQ-2（PM）環境變數名稱**
  - 建議：讀寫 `CLAUDE_CODE_SIMPLE`（對標 CC，搬來的腳本可用）；是否另加 ommd 專屬別名（如 `OMMD_SIMPLE`）由 PM 決定，SA 建議不加。
- **OQ-3（Lead）managed hooks 例外**
  - CC 的 managed 設定／組織 managed plugin hooks 在 bare 下照跑。ommd 若有 managed settings 層（`settings.rs:1258` 附近有 managed 合併），其 hooks 是否照跑由 Lead 確認實作層級；建議照 CC。
- **OQ-4（PM）REQ-197 bare 語意衝突**
  - REQ-197 OQ-3（Lead 2026-12-05）定義 bare＝「只管 prompt、機制照常」，並保留 hook `scratchpad_dir` 欄位。本 REQ 讓 bare 停用 hooks，hook 欄位自然無作用；scratchpad 目錄與 `OMMD_SCRATCHPAD_DIR` 可照常（CC 無對應，屬 ommd 機制）。
  - 建議：本 REQ 取代 REQ-197 對「bare 範圍」的描述，scratchpad 機制維持；請 PM 採用時於 REQ-197 加註。
- **OQ-5（Lead）bare system prompt 身分句**
  - CC 用 `You are a Claude agent, built on Anthropic's Claude Agent SDK.`。ommd 應用自己的身分句（不宣稱為 Claude），格式維持「身分句＋`CWD:`＋`Date:`」。建議 Lead 定一句 ommd 版本。

- **PM 裁決（2026-12-20，backlog cd7d4f53c）**
  - OQ-1：核准 moda 平台例外。bare 下 moda 認證照常，因為 ommd 沒有 claude.ai OAuth 概念；若 ommd 有 keychain 類來源，bare 下不讀。
  - OQ-2：主變數為 `OMMD_SIMPLE`，同時接受 `CLAUDE_CODE_SIMPLE`（CC 相容）；子程序與 hook 環境兩者都設為 1。
    - 理由：SA-184 使用者指示，ommd 使用者可見的設定以 `OMMD_*` 命名，舊名作為後備。
    - 與 SA 原建議（只用 `CLAUDE_CODE_SIMPLE`）不同，FR-021-01、AC-021-08／09 已依此修訂。
  - OQ-4：本 REQ 取代 REQ-197 對 bare 範圍的描述，scratchpad 機制維持；REQ-197 已加註。
  - OQ-3（managed hooks 例外）、OQ-5（ommd 身分句）：交 Lead。
- **Lead 裁決（2026-12-24）**
  - OQ-3：managed hooks 照常執行。理由：使用者不應以旗標或環境變數關掉組織的防護 hook。實作沿用 `HookScope::ManagedOnly`，另加「bare」原因。
  - OQ-5：身分句定案，見 FR-021-08。
  - settings 的 `env` 不得啟用 bare。實測後依 CC 縮小為專案層與 local 層（FR-021-01），待 Lead 確認。

## 變更紀錄
- 初版：依 `claude --help` 建立（佔位 AC）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：補 `--help` 全文、CLI reference 與 headless 文件引文；黑箱實測 B01～B22（hooks 含 `--settings`／`--plugin-dir` 都不跑、權限規則照讀、工具上限 Bash/Edit/Read、CLAUDE.md 與專案 skills／命令／`.mcp.json` 不載入、`--plugin-dir`／`--add-dir` skills 照載、`CLAUDE_CODE_SIMPLE=1` 等效、背景工作關閉）；確認 ommd `--bare` 只省略 scratchpad 說明（`agent.rs:529`）、hooks 照常（`loop_.rs:237`）；新增 OQ-1～5。
- 2026-12-20：PM 採用（cd7d4f53c），OQ 裁決寫入開放問題段；依 OQ-2 修訂 FR-021-01、AC-021-08／09（`OMMD_SIMPLE` 主變數＋`CLAUDE_CODE_SIMPLE`）；REQ-197 加註。
- 2026-12-24：寫入 Lead 對 OQ-3、OQ-5 的裁決；FR-021-01 補 settings `env` 的規則與實測 B23，新增 AC-021-12～14；AC-021-07 的核准改放使用者層（SA）。
- 2027-01-01（PM）：`--bare` 下是否執行 statusline 原條文未寫。裁決照 CC，由 sa 實測；測不到時預設不執行（與略過 hooks 一致）。缺口登錄 D-380。

## `--bare` 與 statusline（D-380；sa 2027-01-01）

CC 2.1.358 互動模式實測：`--bare` 與 `CLAUDE_CODE_SIMPLE=1` 下 **statusLine 照常執行並顯示**，使用者、專案、`--settings` 三個來源皆同；同一批執行中的 `SessionStart` hook 在 `--bare` 下不執行（對照：不加 `--bare` 有執行），證明 `--bare` 有生效。信任已接受的資料夾。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d380/out/`（`cc.txt`、`cc2.txt`）。

- 結論：照 CC，`--bare` 不應停用 statusLine。若本檔其他條文與此衝突，以本實測為據請 PM 裁決。
- 未測：未信任資料夾、`--safe-mode`。
- **PM 裁決（2027-01-01）：** 照實測，`--bare` 不停用 statusline；ommd 現行行為正確，D-380 作廢。

