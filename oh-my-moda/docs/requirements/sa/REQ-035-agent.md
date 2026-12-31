# REQ-035：`--agent` 與 `--agents`（自訂代理定義與以代理身分執行主會話）

**狀態：** PM 已採用（2026-12-20；OQ-1／2／5 已裁決，OQ-3／4／6 待 Lead）（SA 2026-12-20 依 CC 2.1.353 重核改寫；backlog SA-035，併入 SA-014／REQ-014；PM DONE-NOEVID 核對 23f8095e6）

## 功能描述
對標 Claude Code 的兩個啟動選項與一個設定鍵：
- `--agents <json-or-file>`：本次會話追加自訂代理（subagent）定義。值是 JSON 物件，鍵為代理名稱、值為定義；`-p` 時也可給 JSON 檔路徑。
- `--agent <agent>`：整個主會話以該代理身分執行，套用代理的系統提示、工具限制與模型。
- 設定 `agent`：專案預設的主會話代理，`--agent` 優先。

### 合併說明
- 本 REQ 為 SA-014（REQ-014）與 SA-035（REQ-035）合併後的正本；REQ-014-custom-agents.md 改為指向本檔的 stub。
- 選 REQ-035 為正本的理由：
  - REQ-014 編號與 `REQ-014-temperature.md` 重號，不宜作正本；
  - REQ-035 已有 `--agents` JSON 解析、錯誤退出的 FR 與 AC 骨架，改寫量較小；
  - README 第 170、172 列（REQ-158、REQ-160）的排程前置條件已引用 REQ-035。

### 範圍外
- `.claude/agents/*.md`、`~/.claude/agents/*.md`、managed、plugin 代理檔的載入屬 REQ-332（外掛的命名見 REQ-333）；內建代理清單（名稱、提示）屬 REQ-006。本 REQ 只要求 `--agent` 能解析到已載入的代理；ommd 目前不載入代理檔（見現況）。
- Agent 工具呼叫子代理的行為屬 REQ-006；本 REQ 只要求 `--agents` 定義的代理出現在可呼叫清單並套用其定義（FR-035-04）。
- `--bg --agent`、`claude agents --agent` 屬 REQ-104。

## 現況（ommd）
程式基準：main `c95436788`；已部署 `ommd 0.8.0-rc.11`。

- CLI 參數：`crates/oh-my-moda-cli/src/args.rs:230-240` 有 `--agent`、`--agents`、`--agents-file`。**`--agents-file` 不是 CC 選項**（CC 2.1.353：`error: unknown option '--agents-file'`）。
- `--agents` 格式與 CC 不同：`crates/oh-my-moda-agent/src/subagent.rs:153-181` `load_agent_types_from_json` 只接受「單一定義物件（含 `name` 欄位）」或「定義陣列」，欄位為 `name`／`description`／`prompt`／`tools`／`default_isolation`（`subagent.rs:28-41`）。
  - CC 格式 `{"reviewer":{...}}` 在 ommd 失敗。實測 `ommd -p go --agents '{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer"}}'` → `Error: failed to load agent types: Invalid agent type definition: missing field \`name\``（證據 `/tmp/cc-sa014/out/o01/out.txt`）。
  - 反之 ommd 格式（陣列、單一物件含 `name`）在 CC 是錯誤（下表 C-12、C-32）。
  - 不支援 CC 的 `model`、`disallowedTools`、`permissionMode`、`initialPrompt`、`effort`、`maxTurns`、`skills`、`mcpServers`、`hooks`、`memory`、`background`、`omitClaudeMd`、`isolation`、`autoCompactWindow`。
  - 檔案路徑要靠 `--agents-file` 指定，不會自動判斷；互動模式也接受檔案。
- `--agent` 語意與 CC 不同：
  - 互動模式：`crates/oh-my-moda-cli/src/interactive.rs:136-141` 載入 `--agents` 後呼叫 `set_default_agent_type`。`--agents` 載入失敗只印 `Warning: failed to load agent types` 並繼續（CC 為 exit 1）。
  - 找不到代理：`crates/oh-my-moda-agent/src/agent.rs:312-321` 印 `Warning: agent type '…' not found, falling back to 'default'` 並繼續（CC 為 exit 1）。
  - 套用方式：`agent.rs:497-500`、`agent.rs:517` 只在系統提示**追加**一段 `You are running as agent type '<name>'. <prompt>`；不取代預設系統提示、不限制工具、不換模型。未給 `--agent` 時也會追加 `default` 代理那段（非 CC 行為）。
- `-p` 不套用 `--agent`：`crates/oh-my-moda-cli/src/commands/default.rs:156` 只呼叫 `load_print_agent_types`（`default.rs:313-320`，載入失敗 exit 1），整個 `-p` 路徑沒有呼叫 `set_default_agent_type`。實測 `ommd -p go --agent nosuch` 沒有任何警告，直接往模型端點送（`/tmp/cc-sa014/out/o02/out.txt`）。
- 設定 `agent`：`crates/oh-my-moda-config/src` 沒有 `agent` 設定鍵（rg 無結果）。
- 代理檔：crates 內沒有 `.claude/agents/*.md` 載入程式（rg 無結果），只有 `crates/oh-my-moda-agent/src/subagent/builtin.rs` 的內建清單（`default`、`explorer`、`plan`…，名稱與 CC 的 `Explore`、`Plan` 不同，屬 REQ-006）。
- 列出可用代理：stream-json `system/init` 是否含 `agents` 欄位、`/agents` 指令，均不在本 REQ 實測範圍；PM DONE-NOEVID 記錄 `/agent list` 只列執行中子代理。

## Claude Code 行為（來源）

### `claude --help`（CC 2.1.353，2026-12-20）
```
--agent <agent>                       Agent for the current session. Overrides
                                      the 'agent' setting.
--agents <json-or-file>               JSON object defining custom agents, or
                                      with --print the path to a file that
                                      holds one (e.g. '{"reviewer":
                                      {"description": "Reviews code",
                                      "prompt": "You are a code reviewer"}}')
```
`--bare` 的說明另寫：`Explicitly provide context via: … --settings, --agents, --plugin-dir.`（`--bare` 仍讀 `--agents`）。

### 官方文件（2026-12-20 讀取）
來源 https://code.claude.com/docs/en/cli-reference：
> | `--agent` | Specify an agent for the current session (overrides the `agent` setting) | `claude --agent my-custom-agent` |
>
> | `--agents` | Define custom subagents dynamically via JSON. Accepts the fields listed for CLI-defined subagents. With `--print`, the value can instead be the path to a JSON file holding the object; the file form requires Claude Code v2.1.281 or later. Claude Code validates the value at startup and exits on an invalid one; see `Invalid --agents configuration` for the message and for the flags and environment variable that skip the validation. Validation requires Claude Code v2.1.242 or later |

來源 https://code.claude.com/docs/en/sub-agents（Choose the subagent scope）：
> | `--agents` CLI flag | Current session | 2 | Pass JSON when launching Claude Code |
>
> When multiple subagents share the same name, Claude Code uses the one from the higher-priority location.
>
> In non-interactive mode, `--agents` also accepts the path to a JSON file holding the same object, for definitions too large to pass on the command line. … In an interactive session, Claude Code refuses a file path.
>
> Each top-level key in the JSON is an agent's name, and its value is that agent's definition. Don't start a name with `-`. A definition takes these fields:
> * **`prompt`**: the agent's system prompt, equivalent to the markdown body in file-based subagents. `prompt` may be empty. If you select an agent with an empty `prompt` and no `memory` field as the session's agent with `--agent`, the session's system prompt is left unchanged.
> * **Frontmatter fields**: `description`, `tools`, `disallowedTools`, `model`, `permissionMode`, `mcpServers`, `hooks`, `maxTurns`, `autoCompactWindow`, `skills`, `initialPrompt`, `memory`, `effort`, `background`, `omitClaudeMd`, and `isolation`.
> * **Ignored fields**: `color` and `experimental` aren't accepted here and are ignored rather than rejected.

（優先序表：Managed 1、`--agents` 2、`.claude/agents/` 3、`~/.claude/agents/` 4、plugin 5。）

同頁（Invoke subagents explicitly）：
> **Run the whole session as a subagent.** Pass `--agent <name>` to start a session where the main thread itself takes on that subagent's tool restrictions and model
>
> Unless the agent's prompt is empty, a custom subagent's system prompt replaces the default Claude Code system prompt entirely, the same way `--system-prompt` does. `CLAUDE.md` files and project memory still load through the normal message flow, even when the agent's definition sets `omitClaudeMd`. If you run the session with `-p` as a custom agent that has its own prompt, it also starts without the git status snapshot.
>
> The agent name appears as `@<name>` in the startup header so you can confirm it's active.
>
> You can also pass a built-in subagent, such as `Explore`.
>
> To make a subagent the default for sessions in a project, set `agent` in `.claude/settings.json` … The CLI flag overrides the setting if both are present.

同頁 frontmatter 表：`initialPrompt`：`Auto-submitted as the first user turn when this agent runs as the main session agent (via --agent or the agent setting). … Prepended to any user-provided prompt.`

來源 https://code.claude.com/docs/en/errors（Invalid `--agents` configuration）：
> The value you passed to `--agents` is invalid, so `claude` exits with code 1 instead of starting the session. When you pass `--safe-mode` or set `CLAUDE_CODE_SAFE_MODE`, Claude Code ignores `--agents` entirely. With `--resume` or `--continue`, an inline JSON value isn't checked and the session starts; a value read from a file is checked on every launch.
>
> 1. When the value begins with `{` but doesn't parse as JSON, or the contents of an `--agents` file don't parse, Claude Code prints one `invalid JSON:` line carrying the JSON parser's own message
> 2. When it parses but an agent definition doesn't match the schema for CLI-defined subagents, Claude Code prints one line per problem
> 3. When an agent name starts with `-`, Claude Code prints `<name>: agent names must not start with '-'`
>
> When there are more than 20 problem lines, Claude Code prints the first 20 and replaces the rest with `…and N more`.
>
> * **`Error: --agents takes a JSON object, or a file path only with --print (-p)`**: Claude Code read the value as a file path in an interactive session.
> * **`Error: --agents file not found: <path>`**: no file exists at that path. A value that doesn't begin with `{` and isn't valid JSON is read as a path

同頁（Session agent no longer available）：resume 時找不到原 `--agent` 代理，印警告後以預設工具與系統提示續接，不退出。

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Messages API（`/tmp/cc-sa014/bin/fake_api.py`，port 18414），隔離 `CLAUDE_CONFIG_DIR=/tmp/cc-sa014/cfg`，假金鑰；專案目錄 `/tmp/cc-sa014/proj`（非 git repo）。
- 指令基底：`claude -p go --output-format stream-json --verbose <args>`（`/tmp/cc-sa014/run.sh`）。
- 判讀：stream-json `system/init` 的 `model`、`tools`、`agents`；假 API 收到的請求（`api.jsonl`）的 `system`、`tools`、`model`、`messages`。
- 共用定義 `A` = `{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"haiku"}}`。
- 證據：`/tmp/cc-sa014/out/<編號>/`（stdout.json、stderr.txt、api.jsonl），暫存、未進 repo。

**A. `--agents` 載入與驗證**

| 編號 | 參數 | 結果 |
|---|---|---|
| t01 | （無） | exit 0；init `agents`＝`claude, Explore, general-purpose, Plan, statusline-setup` |
| t02 | `--agents "$A"` | exit 0；init `agents` 多出 `reviewer`；主模型系統提示與工具不變；可用代理清單（user message 內的 system-reminder）含 `- reviewer: Reviews code (Tools: Read, Grep)` |
| t10 | `--agents ./agents.json --agent reviewer`（檔內容＝A） | exit 0；與 t03 相同（`-p` 讀檔） |
| t05 | `--agents '{bad'` | exit 1；stderr `Error: Invalid --agents configuration:` 換行 `invalid JSON: JSON Parse error: Expected '}'` |
| t06 | `--agents '{"x":{"prompt":123,"tools":"Read"}}'` | exit 1；每個問題一行：`x.description: Invalid input: expected string, received undefined`、`x.tools: Invalid input: expected array, received string`、`x.prompt: Invalid input: expected string, received number` |
| t07 | `--agents '{"-x":{"description":"d","prompt":"p"}}'` | exit 1；`-x: agent names must not start with '-'` |
| t08 | 缺 `description` | exit 1；`x.description: Invalid input: expected string, received undefined` |
| t09 | 缺 `prompt` | exit 1；`x.prompt: Invalid input: expected string, received undefined` |
| t11 | `--agents ./nope.json` | exit 1；`Error: --agents file not found: /tmp/cc-sa014/proj/nope.json (a value that is not a JSON object is read as a file path)`（路徑轉為絕對路徑） |
| t12 | `--agents '["a"]'` | exit 1；`Error: Invalid --agents configuration:` 換行 `Invalid input: expected record, received array` |
| t31 | ommd 陣列格式 `[{"name":"demo",…}]` | exit 1；同 t12（陣列不接受） |
| t32 | ommd 單一物件 `{"name":"demo","description":"…","prompt":"…"}` | exit 1；`name: Invalid input: expected object, received string` 等三行（頂層每個鍵都被當成代理名） |
| t24 | 定義含 `bogus`、`color`、`experimental` | exit 0；三個欄位都靜默忽略，代理正常套用 |
| t29 | `--safe-mode --agents '{bad'` | exit 0；`--agents` 整個被忽略（init `agents` 無自訂項） |
| t30 | `--agents-file` | exit 1；`error: unknown option '--agents-file'` |
| t27 | 互動模式（`script` 模擬 TTY）`claude --agents ./agents.json` | stderr `Error: --agents takes a JSON object, or a file path only with --print (-p). Pass the agents as inline JSON, or run with -p to read them from a file.`（`script` 吃掉 exit code，未取得） |

**B. `--agent` 與設定 `agent`（主會話以代理身分執行）**

| 編號 | 參數／設定 | 送給模型的 model | tools | 系統提示（billing header 之後） |
|---|---|---|---|---|
| t03 | `--agents "$A" --agent reviewer` | `claude-haiku-5-5`（init `model` 同） | `Read, Grep` | `You are a Claude agent, built on Anthropic's Claude Agent SDK.` ＋ `You are a code reviewer SENTINEL-R`（預設 CC 系統提示整段被取代） |
| t13 | 設定 `{"agent":"reviewer"}` ＋ `--agents "$A"` | haiku | `Read, Grep` | 同 t03（設定生效） |
| t14 | 設定 `agent: reviewer` ＋ `--agent Explore` | 預設（opus） | 去掉 `Agent, Edit, NotebookEdit, Write` 的預設工具 | 預設系統提示（`--agent` 蓋過設定） |
| t15 | `--agent Explore`（內建） | 預設 | 同 t14 | 預設系統提示（內建代理只限工具） |
| t28 | `--agent claude`（內建） | 預設 | 全部預設工具 | 預設系統提示 |
| t16 | `--agent pa`（`.claude/agents/pa.md`，tools: Read） | 預設 | `Read` | `PROJECT-FILE-PROMPT` |
| t17 | 同上專案檔 ＋ `--agents '{"pa":{…"prompt":"CLI-PA-PROMPT"}}' --agent pa` | 預設 | 全部預設工具 | `CLI-PA-PROMPT`（`--agents` 優先於專案檔） |
| t18 | `prompt: ""`、`tools: ["Read"]` | 預設 | `Read` | 預設系統提示不變（空 prompt） |
| t19 | `prompt: "IP-SYS"`、`initialPrompt: "INITIAL-XYZ"` | 預設 | 全部 | `IP-SYS`；最後一則 user message 為 `INITIAL-XYZ\n\ngo`（initialPrompt 前置於使用者 prompt） |
| t23 | `disallowedTools: ["Bash","Write"]` | 預設 | 去掉 `Bash`、`Write`（`Monitor` 也一併消失） | `DIS-SYS` |
| t20／t25 | `permissionMode: "plan"`／`"acceptEdits"` | 預設 | 全部 | init `permissionMode` 仍為 `default`；t25 模型 Write cwd 內檔案被拒（`… you haven't granted it yet.`），與無 permissionMode 的 t26 相同 → **`-p` 主會話不套用代理的 `permissionMode`** |
| t04 | `--agent nosuch` | — | — | exit 1；stderr `--agent 'nosuch' not found. Available agents: claude, Explore, general-purpose, Plan, statusline-setup` |
| t21 | 設定 `{"agent":"nosuch"}` | 預設 | 全部 | exit 0，stderr 無訊息，靜默以預設會話執行 |

**C. `--agents` 代理作為子代理**

| 編號 | 參數 | 結果 |
|---|---|---|
| t22 | `--agents "$A"`，主模型呼叫 `Agent {"subagent_type":"reviewer",…}` | 子代理請求 model `claude-haiku-5-5`、tools `Read, Grep`、系統提示以 `You are a code reviewer SENTINEL-R` 開頭；主會話 model／tools 不變 |

**未在本機實測（只依文件）**
- 互動模式 header 顯示 `@<name>`（需完整 TUI）。
- `-p` 搭配有 prompt 的自訂代理時不帶 git status snapshot（本實測專案非 git repo）。
- `--resume`／`--continue` 時 inline JSON 不驗證、檔案每次驗證；resume 時代理不存在的警告。
- 超過 20 行問題時的 `…and N more`。
- managed 與 plugin 代理、`plugin:name` 範圍名稱（屬 REQ-332、REQ-333）。

## 使用者故事
- 作為 CI 維護者，我在 `ommd -p` 用 `--agents ./agents.json --agent reviewer` 跑審查，期望只給模型 Read／Grep、用指定模型、用代理提示取代預設提示，與 CC 相同指令結果一致。
- 作為從 CC 搬過來的使用者，我把 CC 文件範例 `--agents '{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer"}}'` 原封不動用在 ommd，應該能載入。
- 作為專案維護者，我在 `.claude/settings.json` 設 `"agent": "reviewer"`，讓團隊每次開 session 都以該代理執行，臨時要換時用 `--agent` 蓋過。
- 作為使用者，代理定義打錯時，我要在啟動當下看到逐欄位錯誤並結束，而不是靜默退回預設代理。

## 功能需求（FR）
- **FR-035-01 `--agents` 值的判讀**
  - 值以 `{` 開頭或可解析為 JSON → 當作 inline JSON。
  - 否則當作檔案路徑（相對路徑以 cwd 解析，錯誤訊息印絕對路徑）：
    - 只有 `-p` 接受；互動模式 exit 1，訊息對標 t27。
    - 檔案不存在 → exit 1，`Error: --agents file not found: <絕對路徑> (a value that is not a JSON object is read as a file path)`。
  - `--safe-mode`（REQ-051）時整個忽略 `--agents`，不驗證。
- **FR-035-02 `--agents` 格式與驗證**（對標 A 表）
  - 頂層必須是 JSON 物件（record）：鍵為代理名，值為定義物件。陣列、非物件值為錯誤。
  - 每個定義：`description`（字串）與 `prompt`（字串，可為空字串）必填；其餘欄位依 CC 列表（`tools`、`disallowedTools`、`model`、`permissionMode`、`mcpServers`、`hooks`、`maxTurns`、`autoCompactWindow`、`skills`、`initialPrompt`、`memory`、`effort`、`background`、`omitClaudeMd`、`isolation`），型別不符為錯誤。
  - 不認得的欄位（含 `color`、`experimental`）靜默忽略。
  - 代理名以 `-` 開頭為錯誤。
  - 錯誤時 exit 1，stderr 第一行 `Error: Invalid --agents configuration:`，之後依序：JSON 解析錯誤一行 `invalid JSON: <parser 訊息>`；否則每個 schema 問題一行 `<name>.<field>: <說明>`；再來是名稱問題。超過 20 行時印前 20 行再加 `…and N more`。第一類錯誤存在時不檢查後兩類。
  - 驗證在啟動時、送出任何模型請求前完成；互動模式與 `-p` 相同。
- **FR-035-03 代理註冊與優先序**
  - `--agents` 定義只存在於本次會話，不寫檔。
  - 同名時優先序：managed ＞ `--agents` ＞ 專案 `.claude/agents/` ＞ 使用者 `~/.claude/agents/` ＞ plugin（代理檔載入屬 REQ-332，本項只要求 `--agents` 能蓋過已載入的同名代理，含內建代理）。
  - `--agents` 代理出現在 `-p` stream-json init 的 `agents` 清單，以及送給模型的可用代理清單（對標 t02）。
- **FR-035-04 `--agents` 代理作為子代理**：Agent 工具以 `subagent_type` 呼叫時，子代理使用該定義的 `prompt`、`tools`、`model`（對標 t22）。其餘子代理行為依 REQ-006。
- **FR-035-05 `--agent` 選擇主會話代理**
  - 適用互動模式與 `-p`（含 json／stream-json），兩者行為一致。
  - 解析順序：`--agent` ＞ 設定 `agent` ＞ 無（一般會話）。
  - `--agent` 指定的名稱不存在 → 啟動時 exit 1，stderr `--agent '<name>' not found. Available agents: <逗號分隔的可用代理名>`，不送任何模型請求。
  - 設定 `agent` 指定的名稱不存在 → 靜默忽略，以一般會話執行（對標 t21）。
  - 可指定內建代理（名稱依 REQ-006 的內建清單）。
- **FR-035-06 主會話代理的套用內容**（對標 B 表）
  - 系統提示：代理 `prompt` 非空時，整段取代 ommd 預設系統提示（與 `--system-prompt` 相同的取代範圍）；CLAUDE.md／AGENTS.md 與專案記憶照常經訊息載入；`prompt` 為空且無 `memory` 時，系統提示不變。
  - 工具：`tools` 有給時只提供清單內工具；`disallowedTools` 從清單移除；兩者都沒給時為預設工具。
  - 模型：`model` 有給時改用該模型（別名解析依 ommd 模型設定，見 OQ-2）；`--model` 與代理 `model` 同時給時的優先序見 OQ-3。
  - `initialPrompt`：作為第一個 user turn，前置於使用者 prompt，中間空一行（`<initialPrompt>\n\n<prompt>`）。
  - `permissionMode`：`-p` 主會話不套用（對標 t20／t25），互動模式依 OQ-4。
  - 內建代理作為主會話時：只限制工具，不改系統提示與模型（對標 t15）。
  - 未選代理時不得在系統提示加入任何代理區塊（移除現行 `default` 區塊）。
- **FR-035-07 設定鍵 `agent`**：接受 user／project／local 設定的字串值 `agent`，語意見 FR-035-05。
- **FR-035-08 非 CC 選項 `--agents-file`**：處理依 OQ-1。
- **FR-035-09 可見性**：
  - `-p` stream-json `system/init` 的 `model`、`tools` 反映 FR-035-06 套用後的值。
  - 互動模式啟動 header 顯示 `@<name>`（文件依據，未實測，見 OQ-5）。
- **FR-035-10 `--bare`（D-345）**：`--bare` 不影響本次命令列給的 `--agents`、`--agent`：代理照常套用，系統提示含代理內文，工具取代理的 `tools`（仍受 `--bare` 可用工具限制）。名稱不存在照 FR-035-05 報錯，不得靜默忽略。代理定義檔依 REQ-332 FR-332-04 不載入。
  - 實測 CC 2.1.357：`--agents` 定義 `tools:["Read"]` 加 `--agent`，有無 `--bare` 請求都含代理內文、工具只有 `Read`（`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-d344/out/bare_on.txt`、`bare_off.txt`）。`tools` 含 `--bare` 以外工具時的行為未實測。
  - ommd 現況：`--bare` 下代理內文與工具限制都沒有套用，也沒有訊息（`docs/acceptance/SA-394.md`，部署版 `f6b02cfa8`）。

## 非功能需求（NFR）
- NFR-035-01：`--agents` 解析與驗證為純本地運算，不發網路請求；驗證失敗時不得送出任何模型請求。
- NFR-035-02：錯誤訊息全部寫 stderr；`-p` 的 stdout（json／stream-json）不混入錯誤或警告文字。
- NFR-035-03：`--agents` 檔案只讀一次，不追蹤變更（CC 未提供熱重載）。
- NFR-035-04：代理選擇與套用邏輯放 agent crate 新模組（例：`oh-my-moda-agent/src/subagent/session_agent.rs`），`-p` 與互動模式共用同一個函式，不在兩條路徑各寫一份（避免再出現 `-p` 漏套用）。

## 驗收條件（AC）
以下用假 Messages API（記錄每個請求 body）＋ `ommd -p go --output-format stream-json --verbose`；`A` = `{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"<moda 可用模型 M>"}}`（M 依 OQ-2 選定的一個 moda 模型 id）。

- AC-035-01（CC 格式）：`--agents "$A"` → exit 0；init `agents` 含 `reviewer`；第一個模型請求的 tools 與不加 `--agents` 時相同。
- AC-035-02（`-p` 套用 `--agent`）：`--agents "$A" --agent reviewer` → exit 0；第一個模型請求 `model` 為 M、tools 恰為 `Read`、`Grep` 對應的 ommd 工具（名稱依 REQ-006 工具名對照）、系統提示含 `SENTINEL-R` 且**不含** ommd 預設系統提示的開頭句；init `model` 為 M。
- AC-035-03（檔案）：把 `A` 寫入 `./agents.json`，`--agents ./agents.json --agent reviewer` → 結果同 AC-035-02。
- AC-035-04（檔案不存在）：`--agents ./nope.json` → exit 1，stderr 含 `Error: --agents file not found:` 與 `nope.json` 的絕對路徑；假 API 沒收到請求。
- AC-035-05（無效 JSON）：`--agents '{bad'` → exit 1，stderr 第一行 `Error: Invalid --agents configuration:`，第二行以 `invalid JSON:` 開頭。
- AC-035-06（schema 錯誤）：`--agents '{"x":{"prompt":123,"tools":"Read"}}'` → exit 1，stderr 含三行 `x.description:`、`x.tools:`、`x.prompt:`。
- AC-035-07（陣列與 ommd 舊格式）：`--agents '[{"name":"demo","description":"d","prompt":"p"}]'` → exit 1，stderr 含 `Invalid --agents configuration`（舊格式過渡依 OQ-1 裁決補寫）。
- AC-035-08（名稱）：`--agents '{"-x":{"description":"d","prompt":"p"}}'` → exit 1，stderr 含 `-x: agent names must not start with '-'`。
- AC-035-09（忽略欄位）：定義加 `"color":"red","bogus":1` → exit 0，代理照常套用。
- AC-035-10（找不到 `--agent`）：`--agent nosuch` → exit 1，stderr `--agent 'nosuch' not found. Available agents: ` 後接可用代理名；假 API 沒收到請求。互動模式同樣 exit 1。
- AC-035-11（設定 `agent`）：專案設定 `{"agent":"reviewer"}` ＋ `--agents "$A"` → 結果同 AC-035-02；再加 `--agent <內建代理名>` → 模型請求不含 `SENTINEL-R`。
- AC-035-12（設定不存在的代理）：專案設定 `{"agent":"nosuch"}` → exit 0，stderr 無 agent 相關訊息，模型請求為一般會話。
- AC-035-13（空 prompt）：`--agents '{"e":{"description":"d","prompt":"","tools":["Read"]}}' --agent e` → 系統提示與不加參數時相同；tools 只有 Read。
- AC-035-14（initialPrompt）：`--agents '{"i":{"description":"d","prompt":"IP","initialPrompt":"INITIAL-XYZ"}}' --agent i` → 第一個請求最後一則 user message 文字為 `INITIAL-XYZ\n\ngo`。
- AC-035-15（disallowedTools）：`--agents '{"d":{"description":"d","prompt":"P","disallowedTools":["Bash","Write"]}}' --agent d` → tools 不含 bash 與 write 工具，其餘預設工具都在。
- AC-035-16（優先序）：`--agents '{"<內建代理名>":{"description":"d","prompt":"OVERRIDE-P"}}' --agent <同名>` → 系統提示含 `OVERRIDE-P`。
- AC-035-17（子代理）：`--agents "$A"`，假 API 讓主模型呼叫 Agent 工具 `subagent_type: "reviewer"` → 子代理請求 model 為 M、tools 只有 Read／Grep、系統提示含 `SENTINEL-R`；主會話後續請求的 tools 不變。
- AC-035-18（互動拒絕檔案）：互動模式 `ommd --agents ./agents.json` → 非零結束，stderr 含 `--agents takes a JSON object, or a file path only with --print (-p)`。
- AC-035-19（safe mode）：`--safe-mode --agents '{bad'` → exit 0，init `agents` 無自訂代理。
- AC-035-20（未選代理）：不給 `--agent` 與設定 → 系統提示不含 `You are running as agent type` 字樣。
- AC-035-21（`--bare`，D-345）：`--bare --agents '{"zt":{"description":"d","prompt":"ZT-PROMPT","tools":["Read"]}}' --agent zt` → 請求的系統提示含 `ZT-PROMPT`、tools 只有 `read`。對照：拿掉 `--agent zt` → 系統提示不含 `ZT-PROMPT`。

## 相依
- REQ-332：代理檔載入（`.claude/agents/`、`~/.claude/agents/`），與本 REQ 共用欄位解析及註冊；本 REQ 先完成。
- REQ-006：內建代理清單與名稱、Agent 工具子代理行為、CC 工具名對照。
- REQ-213：`--agents-file`（非 CC 選項），處置依本 REQ OQ-1。
- REQ-051：`--safe-mode` 忽略 `--agents`。
- 系統提示取代（`--system-prompt`）相關 REQ：FR-035-06 取代範圍與其一致。
- REQ-104：`--bg`／`ommd agents` 傳遞 `--agent`（範圍外，但共用 FR-035-05 的解析）。
- REQ-158、REQ-160：排程前置條件引用本 REQ 落地狀態。

## 建議里程碑
開放線（v0.9.0 起，依 backlog SA-014／SA-035；SPRINT-FOCUS 期間不派）。可分兩段派工：
1. `--agents` 格式、判讀、驗證、錯誤訊息（FR-035-01～04、08）。
2. `--agent`／設定 `agent` 在 `-p` 與互動模式的套用（FR-035-05～07、09）。

## 優先序與規模
P2／M：格式與驗證屬 S～M（新 schema、逐欄錯誤訊息）；主會話套用（取代系統提示、工具過濾、換模型、兩條路徑共用）屬 M。

## 依賴關係圖
```mermaid
graph LR
  R006[REQ-006 內建代理] --> R035[REQ-035 agent 與 agents 正本 SA-035]
  R051[REQ-051 safe-mode] --> R035
  R213[REQ-213 agents-file 非 CC] -.OQ-1.-> R035
  R014[REQ-014 已併入] -.合併.-> R035
  R035 --> R104[REQ-104 bg 與 agents 子命令]
  R035 --> R158[REQ-158 agent teams]
  R035 --> R160[REQ-160 dynamic workflows]
```

## 開放問題
- **OQ-1（PM）`--agents-file` 與 ommd 舊 JSON 格式**
  - `--agents-file` 不是 CC 選項（t30 `unknown option`），REQ-213 依據的文件敘述在 CC 文件中找不到；ommd 舊格式（陣列、單一物件含 `name`、欄位 `default_isolation`）在 CC 全部是錯誤。
  - 選項：A 直接移除、改照 CC；B 保留一版作為別名並在 stderr 印 deprecation，下一個 minor 移除。
  - SA 建議 B，與 REQ-289 OQ-1 同一過渡策略；REQ-213 改 Rejected（只保留過渡期別名說明）。
  - **PM 裁決（2026-12-20）：採 B。** `--agents-file` 與 ommd 舊 JSON 格式（陣列、含 `name` 的單一物件、`default_isolation`）保留一個 minor，使用時 stderr 印一次 deprecation 指向 CC 格式 `--agents`；下一個 minor 移除。AC-035-07 補寫：過渡期舊格式 exit 0＋deprecation，移除後 exit 1。backlog SA-215（--agents-file，已 Done）加註棄用。
- **OQ-2（PM）代理 `model` 欄位的值域（moda 例外候選）**
  - CC 接受別名（`sonnet`／`opus`／`haiku`／`inherit`）與完整 model id；ommd 模型清單來自 moda 端點。
  - SA 建議：接受 moda 端點清單內的 id 與 ommd 既有別名，`inherit`＝沿用主會話模型；別名對不到時的行為由 Lead 定（建議啟動時 exit 1 並列出可用模型）。此為 moda 平台例外，需 PM 核准。
  - **PM 裁決（2026-12-20）：核准為 moda 平台例外。** 理由：模型清單來自 moda 端點，CC 的 `sonnet`／`opus`／`haiku` 別名在 moda 不一定對得到。值域＝moda 端點清單內的 model id＋ommd 既有別名＋`inherit`（沿用主會話模型）；對不到時的行為由 Lead 定（PM 同意 SA 建議：啟動時 exit 1 並列出可用模型）。
- **OQ-3（Lead 裁決，2026-12-28）：`--model` 優先於代理的 `model`。** 同時給時用 `--model`，代理的提示與工具限制照常套用。
- **OQ-4（Lead 裁決，2026-12-28）：互動模式不套用 `permissionMode`**，與 `-p` 一致。Claude Code 的互動模式尚未實測，PR 說明照實寫「未套用」。
- **OQ-5（PM）互動模式 header `@<name>` 與「列出可用代理」**
  - CC 以 header `@<name>` 顯示目前代理，列出可用代理靠 `/agents` 指令與 init `agents`；舊 REQ-014 AC-014-04／05 要求的「顯示目前代理、列出可用代理的指令」在 CC 對應 `/agents`。
  - SA 建議：本 REQ 只納入 header `@<name>` 與 init `agents`；`/agents` 指令另立 REQ（或併入 REQ-006），避免範圍擴大。
  - **PM 裁決（2026-12-20）：採 SA 建議。** 本 REQ 只做 header `@<name>` 與 init `agents`；`/agents` 指令另立 REQ，SPRINT-FOCUS 結束（2026-12-22 03:00）後由 SA 提交，不併入本 REQ。
- **OQ-6（Lead 裁決，2026-12-28，`--resume <id>`；`--continue` 未測，照同一規則）：**
  - 原代理仍可用（這次又給了相同的 `--agents`）：自動沿用該代理的提示、工具與模型，不必再給 `--agent`，無警告。會話紀錄要存代理名稱。
  - 原代理不在了：exit 0，stderr 一行警告，工具改回預設；模型與系統提示沿用該會話原本的值。警告原文：`This session was running agent '<name>', which is no longer available (no agent by that name in <cwd>). Continuing with the default tools and system prompt — the agent's tool restrictions no longer apply. To restore it, re-create the agent, or resume with an explicit --agent <name>.` 這句寫著 default system prompt，但 Claude Code 實際送出的系統提示仍是原代理的。照實際行為做，文字照抄。
  - 行內 `--agents` 無效（JSON 壞掉或欄位錯）：不報驗證錯誤，視為沒給，exit 0。
  - `--agents` 指向的檔案無效：exit 1，不送請求。

## 變更紀錄
- 2026-12-31：D-345 查證後新增 FR-035-10、AC-035-21（`--bare` 仍套用 `--agents`／`--agent`）。
- （原版，日期未記）初版：`--agent`／`--agents` 基本 FR、AC 以 `Agent type: demo` placeholder 判定。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）。合併 REQ-014（SA-014）為本 REQ 正本；黑箱實測 A～C（`/tmp/cc-sa014/out/`）；改寫 FR／AC 對標 CC 的 record 格式、逐欄驗證錯誤、`-p` 檔案路徑、`--agent` 不存在 exit 1、主會話取代系統提示／限制工具／換模型、設定鍵 `agent`；移除 `Agent type: …` placeholder AC 與 `default` 代理 fallback；`--agents-file` 列為非 CC 選項（OQ-1）。
- 2026-12-20：PM 裁決 OQ-1＝B（舊格式與 --agents-file 別名一版＋deprecation）、OQ-2 核准 moda 例外（moda 端點 id＋ommd 別名＋inherit）、OQ-5 採 SA 建議（/agents 另立 REQ）；OQ-3／4／6 待 Lead。
