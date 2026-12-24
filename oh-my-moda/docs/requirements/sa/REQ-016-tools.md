# REQ-016：`--tools` 限定可用的內建工具

**狀態：** PM 已採用（2026-12-20，backlog e45f4129a；backlog SA-017）

## 功能描述
`--tools <tools...>` 決定本次 session 模型拿得到哪些**內建**工具：`""` 為全部移除，`default` 為預設集合，或列出工具名。它只管「工具在不在模型的工具清單裡」，不管權限；權限由 `--allowedTools`／`--disallowedTools`／`permissions.*` 決定（REQ-013、REQ-153）。MCP 工具不受 `--tools` 影響。

## 現況（ommd，main 1ef284d1a）
- 參數：`crates/oh-my-moda-cli/src/args.rs:88-90`，`value_parser = crate::tools::parse_tools`。
- 解析：`crates/oh-my-moda-cli/src/tools.rs:197-220` `parse_tools`
  - `""` → 錯誤 `--tools requires at least one tool name`（`tools.rs:203-205`）。CC 為「移除全部內建工具」。
  - 未知名稱 → 錯誤 `unknown tool '…'; valid tools: …`，程式結束（`tools.rs:211-216`）。CC 靜默忽略。
  - 名稱不分大小寫（`eq_ignore_ascii_case`，`tools.rs:208,211`）；CC 大小寫敏感。
  - 合法名稱是 ommd 小寫內部名（`bash`、`read`、`create_subagent`、`mcp`…，`tools.rs:185-191`），不是 CC 名稱（`Bash`、`Read`、`Agent`…）；ommd 工具本身的 `name()` 也是小寫（`agent/src/tool/bash.rs:46`、`read.rs:20`）。
- 展開：`tools.rs:46-77` `base_effective_tools`
  - `default` 在清單任何位置都會展開（`tools.rs:51`）；CC 只認單獨的 `default`（`Read,Read,default` 只得到 Read）。
  - `default` 展開集合含 `mcp`（`tools.rs:52`）：ommd 把 MCP 當成一個內建工具，`--tools` 不列 `mcp` 時 MCP 工具消失；CC 的 MCP 工具不受 `--tools` 影響。
  - 未給 `--tools` 時 `-p` 預設 bash-only 加子代理工具（`tools.rs:63-75`，REQ-204 遺留）；REQ-204 已於 2026-12-10 作廢（改採 CC 預設全組），此處未同步。
- 套用位置不一致：
  - `-p`：`commands/default.rs:157` 取 `get_effective_tools_tools`，`:161` 註冊，`:191` 寫入 init `tools`。
  - 互動模式：`interactive.rs:121-131` 固定註冊 Read／Write／Edit／Bash／Fs／Glob／Grep／WebFetch＋MCP，**完全不看 `--tools`**。
  - `agent/src/agent.rs:257-297` 另有一套依 `settings.tools` 決定的註冊邏輯（`default` 只在單獨出現時展開，含 `sendmessage`）。
- 設定檔 `tools` 鍵：`config/src/settings.rs:899` 讀 `settings.tools`，與 `--tools` 同效；CC 無此鍵（見實測 T14）。
- 與允許清單互動：`tools.rs:13-20` 在**沒有** `--tools` 時，`--allowedTools` 點名的內建工具會被加進清單；CC 的 `--allowedTools` 從不加工具（實測 T09）。
- 既有 REQ 衝突：REQ-250 AC-250-R04 寫「`--tools "bogus"` ＝stderr 列有效名稱、exit 2」，與 CC 不符（CC 靜默忽略、exit 0），須隨本 REQ 修正。

## Claude Code 行為（來源）

### 官方說明
- `claude --help`（CC 2.1.353，2026-12-20 本機執行）：
  > `--tools <tools...>` Built-in tools to make available: "" for none, "default" for the default set, or tool names (e.g. "Bash,Edit,Read")
- CLI reference（https://code.claude.com/docs/en/cli-reference ，2026-12-20 擷取）：
  > `--tools` | Restrict which built-in tools Claude can use. Use `""` to disable all, `"default"` for the default set, or tool names like `"Bash,Edit,Read"`. On macOS, Linux, and WSL, the default set leaves out `Glob` and `Grep`, as described under Glob tool behavior. If you name one of the task-tracking tools here, Claude Code also opts the session in. The flag doesn't affect MCP tools; to deny those too, use `--disallowedTools "mcp__*"`. A list that omits `EndConversation` doesn't remove it; `""` removes it only when no MCP tools remain
- 同頁 `--allowedTools`：
  > Tools that execute without prompting for permission, … To restrict which tools are available, use `--tools` instead.
- 同頁 `--disallowedTools`：
  > Deny rules. A bare tool name removes the matching tools from Claude's context: `"Edit"` removes Edit, `"*"` removes every tool, and `"mcp__*"` removes every MCP tool. A scoped rule such as `Bash(rm *)` leaves the tool available and denies only calls that match as written.

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 本機假 Anthropic Messages API（port 18417，記錄每個請求的 `tools` 與 body），隔離 `CLAUDE_CONFIG_DIR`、假金鑰 `sk-ant-dummy-000`、`ENABLE_TOOL_SEARCH=false`。
- 指令基底：`claude -p go --output-format stream-json --verbose <參數>`，在測試專案目錄執行。
- 判讀：stream-json `system/init.tools`（init）與送往模型的請求 `tools[].name`（API）。
- 證據：`/tmp/cc-sa017/out/<案例>/`（stdout.json、api.jsonl），暫存、未進 repo。

| # | 參數 | init `tools` | API `tools` | 備註 |
|---|---|---|---|---|
| T01 | （無） | 21 個：Task, Bash, CronCreate, CronDelete, CronList, Edit, EnterWorktree, ExitWorktree, ListAgents, Monitor, NotebookEdit, Read, ReportFindings, ScheduleWakeup, SendMessage, Skill, TaskStop, WebFetch, WebSearch, Workflow, Write | 同左，但 Task 送 `Agent` | 預設集合不含 Glob／Grep |
| T02 | `--tools default` | 同 T01 | 同 T01 | |
| T03 | `--tools ""` | `[]` | `[]`（請求不帶工具） | exit 0，模型照常回覆 |
| T04 | `--tools "Bash,Edit,Read"` | Bash, Edit, Read | 同 | |
| T05 | `--tools Bash Read`（空白分隔、多個引數） | Bash, Read | 同 | |
| T06 | `--tools " Read , Bash "` | Bash, Read | 同 | 去頭尾空白；輸出依 CC 內部順序，不依輸入順序 |
| T07 | `--tools "bash,read"` | `[]` | `[]` | **大小寫敏感**，小寫名不認 |
| T08 | `--tools Bogus`／`--tools "Read,Bogus"`／`--tools "Bash(git *)"` | `[]`／Read／`[]` | 同 | 未知名稱與規則語法**靜默忽略**：stderr 空、exit 0 |
| T09 | `--tools "Read,Read,default"` | Read | Read | 重複去重；`default` 只有單獨出現才展開 |
| T10 | `--tools "Task,Read"` 或 `"Agent,Read"` | Task, Read | Agent, Read | `Task` 與 `Agent` 同一工具 |
| T11 | `--tools "Write,Glob,Grep,TodoWrite,LS,WebFetch,Skill,PowerShell,NotebookEdit"` | Glob, Grep, NotebookEdit, Skill, WebFetch, Write | 同 | 預設集合外的 Glob／Grep 可明列開啟；本平台不存在的名稱忽略 |
| T12 | `--tools Read --allowedTools Bash` | Read | Read | `--allowedTools` **不會**加工具 |
| T13 | `--tools Bash,Read --disallowedTools Bash` | Read | Read | 裸名 deny 再移除 |
| T13b | `--tools Bash,Read --disallowedTools "Bash(rm *)"` | Bash, Read | 同 | 帶規則的 deny 不移除工具 |
| T13c | 專案設定 `permissions.deny:["Read"]` ＋ `--tools Bash,Read` | Bash | Bash | 設定的裸名 deny 同樣移除 |
| T14 | 專案設定 `{"tools":["Read"]}`、無旗標 | 21 個（同 T01） | 同 | CC **沒有** `tools` 設定鍵 |
| T15 | `--tools "" --mcp-config <一個 MCP 伺服器>` | mcp__t__ping | 同 | MCP 工具不受 `--tools` 影響 |
| T16 | `--tools Read --mcp-config …` | Read, mcp__t__ping | 同 | |
| T17 | `--tools mcp__t__ping --mcp-config …` | mcp__t__ping | 同 | 寫 MCP 名稱不影響結果（內建部分為空） |
| T18 | `--tools Read --disallowedTools mcp__t__ping --mcp-config …` | Read | Read | 要移除 MCP 工具只能靠 deny |
| T19 | `--tools Read`，模型仍呼叫 `Bash`（`touch probe.txt`，設定 allow `Bash(touch *)`） | Read | Read | 未執行；tool_result `is_error:true`：`<tool_use_error>Error: No such tool available: Bash. Bash is disabled for this session, in subagents as well as here.</tool_use_error>` |
| T20 | `--tools ""` ＋ SessionStart／UserPromptSubmit hooks | `[]` | `[]` | hooks 照常執行；`--tools` 與 hooks 無關 |
| T21 | `--tools "" `，init 的 `slash_commands`／`skills` | 不變（仍列 xskill／ycmd） | — | `--tools` 不影響斜線命令清單（但 Skill 工具不在，模型無法呼叫 skill） |

**未在本機測得**
- 文件所述 `EndConversation` 例外與 task-tracking 工具 opt-in：本機 2.1.353 預設清單沒有這兩類工具出現，無法黑箱驗證。
- 互動模式下 `--tools` 的畫面呈現：未測；以 `-p` 結果為準（同一工具註冊路徑）。
- Windows 預設集合含 Glob／Grep：本機為 Linux，未測。

## 使用者故事
- 作為 CI 維護者，我用 `--tools "Read"` 跑唯讀審查，模型拿不到 Bash／Write，錯誤呼叫也不會執行。
- 作為從 Claude Code 搬腳本的使用者，`--tools "Bash,Edit,Read"`、`--tools ""` 原封不動在 ommd 得到相同工具清單，未知名稱不會讓腳本失敗。
- 作為整合 MCP 的使用者，`--tools ""` 關掉內建工具後仍保有 MCP 工具；要一併關掉時用 `--disallowedTools "mcp__*"`。

## 功能需求（FR）
- **FR-016-01 值域與解析**
  - 接受多個引數，每個引數再以逗號或空白切分，去頭尾空白、去重。
  - 單獨一個 `default`（切分後只有這一項）＝預設集合；與其他名稱混用時 `default` 視為未知名稱。
  - `""`（切分後為空）＝移除所有內建工具，合法，不報錯。
- **FR-016-02 工具名稱**
  - 以 CC 工具名比對，大小寫敏感（`Bash`、`Read`、`Edit`、`Write`、`Glob`、`Grep`、`WebFetch`、`WebSearch`、`NotebookEdit`、`Agent`／`Task`、`Skill`、`SendMessage`… 以 ommd 實際具備且與 CC 同名者為準，見 REQ-250）。
  - `Task` 為 `Agent` 的別名。
  - ommd 小寫內部名（`bash`、`read`、`create_subagent`、`mcp` 等）的處置見 OQ-1。
- **FR-016-03 未知名稱**：未知名稱、ommd 尚未實作的 CC 工具名、權限規則語法（如 `Bash(git *)`）一律靜默忽略：不報錯、exit 不變、stdout 不混入訊息。是否另印 stderr 提示見 OQ-2。
- **FR-016-04 預設集合**：`default` 與未給 `--tools` 相同，為 ommd 的預設內建工具集合，對標 CC 預設（不含 Glob／Grep，見 OQ-3）。`-p` 與互動模式一致；移除 `tools.rs:63-75` 的 bash-only 遺留預設。
- **FR-016-05 MCP 不受影響**：`--tools` 只過濾內建工具；`--mcp-config`／設定載入的 MCP 工具（`mcp__<伺服器>__<工具>`）不論 `--tools` 為何都保留。只有 `--disallowedTools`（例：`mcp__*`、`mcp__stub__ping`）能移除 MCP 工具。
  - **資源工具歸類（2026-12-25 CC 2.1.358 實測，`ommd-sandbox/sa-tmp/sa-017/out/run-2.json`）：** `ListMcpResourcesTool`、`ReadMcpResourceTool`、`ReadMcpResourceDirTool` 不是 MCP 工具，是內建工具。它們只在有伺服器宣告 resources 能力時出現；`--tools ""` 與 `--tools Read` 會過濾掉它們；`--disallowedTools mcp__*` 不會移除它們，只有裸名（`--disallowedTools ListMcpResourcesTool ReadMcpResourceTool`）才能移除。
- **FR-016-06 與權限旗標的順序**：最終工具清單＝（`--tools` 過濾後的內建工具 ∪ MCP 工具）− 裸名 deny（`--disallowedTools`、`permissions.deny`）。`--allowedTools`／`permissions.allow` 只影響是否提示，**從不新增工具**（移除 `tools.rs:13-20` 的加工具行為）。帶規則的 deny（`Bash(rm *)`）不移除工具。
- **FR-016-07 不在清單的工具呼叫**：模型呼叫不在清單的工具時不執行，回 `is_error:true` 的 tool_result，文字對標 T19：`No such tool available: <Name>. <Name> is disabled for this session, in subagents as well as here.`
- **FR-016-08 子代理繼承**：被 `--tools` 移除的工具，子代理同樣拿不到（對標 T19 文字「in subagents as well as here」）。
- **FR-016-09 輸出**：`-p --output-format stream-json` 的 `system/init.tools` 列出最終清單（含 MCP 工具），名稱用 CC 名稱；與送往模型的工具名稱一致（`Task`／`Agent` 的對應見 OQ-4）。
- **FR-016-10 套用範圍**：`-p`、互動模式、`agent`／`session`／`plugin`／`forward_subagent` 子命令共用同一個解析與過濾函式（現有 `commands/*/mod.rs` 各自呼叫 `get_effective_tools_tools` 可保留，但互動模式 `interactive.rs:121-131` 必須改走同一函式）。
- **FR-016-11 設定鍵 `tools`**：CC 無此鍵，處置見 OQ-5。
- **FR-016-12 與 hooks、斜線命令無關**：`--tools` 不改變 hooks 執行與 `slash_commands`／`skills` 清單；但 `Skill` 不在清單時模型無法呼叫 skill。

## 非功能需求（NFR）
- NFR-016-01：解析為純本地字串處理，不連網、不讀額外檔案。
- NFR-016-02：`-p` 的 stdout（json／stream-json）不得混入任何 `--tools` 相關警告。
- NFR-016-03：工具清單只在 session 啟動時決定一次，同一 session 內不變。

## 驗收條件（AC）
皆以 mock Messages API 記錄請求，指令 `ommd -p go --output-format stream-json --verbose <參數>`。
- AC-016-01：`--tools ""` → exit 0；init `tools` 為 `[]`；送模型的請求沒有內建工具；有結果訊息。
- AC-016-02：`--tools default` 與不給 `--tools` 的 init `tools` 完全相同，且互動模式啟動後（以 `/context` 或 debug 傾印）工具集合相同。
- AC-016-03：`--tools "Bash,Edit,Read"` 與 `--tools Bash Edit Read` 的 init `tools` 都只有 Bash、Edit、Read。
- AC-016-04：`--tools "bash,read"` → exit 0，init `tools` 為 `[]`（大小寫敏感；OQ-1 若裁決保留小寫別名，改為斷言別名期間結果為 Bash、Read 且 stderr 有一行 deprecation）。
- AC-016-05：`--tools Bogus` → exit 0，init `tools` 為 `[]`，stdout 只有合法 JSON 行；`--tools "Read,Bogus"` → init 為 Read。
- AC-016-06：`--tools "Read,Read,default"` → init 只有 Read。
- AC-016-07：`--tools Read --allowedTools Bash` → init 只有 Read。
- AC-016-08：`--tools Bash,Read --disallowedTools Bash` → init 只有 Read；`--disallowedTools "Bash(rm *)"` → Bash、Read 都在。
- AC-016-09：以一個 stub MCP 伺服器（stdio，提供 `ping` 工具，並宣告 resources 能力、提供一筆 resource）加 `--mcp-config --strict-mcp-config`。以 init 請求的 `tools` 名稱清單判定：
  - `--tools ""` → 只有 `mcp__stub__ping`；三個資源工具都不出現（內建工具被 `--tools` 過濾）。
  - `--tools Read --disallowedTools "mcp__*"` → 只有 `Read`（`ping` 與資源工具都不出現）。
  - `--tools Read --disallowedTools ListMcpResourcesTool ReadMcpResourceTool mcp__stub__ping` → 只有 `Read`（資源工具以裸名移除）。
  - 不加 `--tools`，只加 `--disallowedTools "mcp__*"` → 沒有 `mcp__stub__ping`，但 `ListMcpResourcesTool`、`ReadMcpResourceTool`、`ReadMcpResourceDirTool` 仍在（實測）；ommd 必須與此一致，資源工具不得因 `mcp__*` 被移除。
- AC-016-10：`--tools Read`，mock 模型呼叫 `Bash {"command":"touch probe.txt"}`（另設 allow `Bash(touch *)`）→ probe.txt 不存在；tool_result `is_error:true`，含 `No such tool available: Bash`。
- AC-016-11：`--tools ""` 加 SessionStart command hook → hook 照常執行（寫入標記檔）。
- AC-016-12：REQ-250 AC-250-R04 改寫為與 AC-016-01、AC-016-05 一致（PM 隨本 REQ 採用時一併修訂）。

## 相依
- REQ-013（`--allowedTools`／`--disallowedTools`）：FR-016-06 移除「allow 加工具」行為，需同步修 REQ-013 相關敘述。
- REQ-250（CC 全部內建工具）：工具名稱表與 AC-250-R04 修正。
- REQ-204（已作廢）：預設集合遺留程式碼清除。
- REQ-153（權限模式）：deny 規則語意。
- REQ-027（`--disable-slash-commands`）：`Skill` 工具的移除邏輯共用。
- 編號撞號：`REQ-016-debug.md`、`REQ-016-run.md` 同用 REQ-016，程式碼註解 `REQ-016 FR-016-06`（`commands/default.rs:154`）指的是 debug 那份；引用本檔時請寫檔名 `REQ-016-tools`。

## 建議里程碑
開放線（v0.9.0 起，依 backlog SA-017；SPRINT-FOCUS 期間不派）。

## 優先序與規模
P2／M：解析與錯誤處理屬 S；互動模式改走同一函式、工具改用 CC 名稱、MCP 從「內建工具」拆出屬 M。

## 依賴關係圖
```mermaid
graph LR
  R250[REQ-250 CC 工具名稱表] --> R016[REQ-016 tools 旗標 SA-017]
  R013[REQ-013 allowed 與 disallowed] --> R016
  R204[REQ-204 作廢 預設清除] --> R016
  R016 --> R027[REQ-027 停用斜線命令 Skill 工具]
  R016 --> R021[REQ-021 bare 工具集合]
```

## 開放問題
- **OQ-1（PM）ommd 小寫工具名（`bash`、`read`、`create_subagent`、`mcp`…）**
  - CC 大小寫敏感，`bash` 不認（T07）。ommd 現有使用者與測試（boot2 `--tools default`）用小寫。
  - 建議：比照 REQ-289 OQ-1，小寫名保留一版作為對應 CC 名稱的別名並在 stderr 印 deprecation，下一個 minor 移除；ommd 專有工具（`create_subagent` 等）若 CC 無對應，列入 OQ-3 預設集合討論，不作為 `--tools` 可選名。
- **OQ-2（PM）未知名稱是否提示**
  - CC 完全靜默（T08）。靜默容易讓拼錯的名稱默默變成「沒有工具」。
  - 建議：照 CC，stdout／exit 不變；只在互動模式或 stderr 是終端機時印一行 `--tools: ignored unknown tool 'X'`（moda 例外，須 PM 核准）。若要嚴格對標則完全靜默。
- **OQ-3（PM）預設集合內容**
  - CC 預設 21 項（T01），ommd 有多項 CC 工具未實作、另有 ommd 專有工具（`fs`、`memory`、`create_subagent` 系列）。
  - 建議：預設集合＝ommd 已實作且與 CC 同名的工具（依 REQ-250 進度），不含 Glob／Grep（對標 Linux 行為）；ommd 專有工具是否保留在預設集合由 PM 裁決並記理由。
- **OQ-4（Lead）`Task` 與 `Agent` 名稱**
  - CC init 顯示 `Task`、送模型為 `Agent`（T01、T10）。建議 ommd init 與 API 都用 `Agent`，`--tools` 兩者皆接受；若要對標 init 字面則 init 顯示 `Task`。由 Lead 依 stream-json 消費端需求決定。
- **OQ-5（PM）設定檔 `tools` 鍵**
  - CC 無此鍵（T14）；ommd 現有（`settings.rs:899`）。
  - 建議：保留一版並印 deprecation、改用 `--tools` 或 `permissions.deny`；或直接移除。屬 moda 例外時須記理由。

### Lead 裁決（2026-12-20）
- **OQ-4：照 CC 實測字面對標。** `system/init.tools` 顯示 `Task`；送模型的工具定義、模型回的 `tool_use.name`、stream-json 的 tool_use／tool_result 事件、hook `tool_name` 一律 `Agent`（同 CC T01／T10）。`--tools`／`--allowed-tools`／`--disallowed-tools`／權限規則同時接受 `Task` 與 `Agent`（同一工具）。理由：產品原則對標 CC；SDK／stream-json 消費端是照 CC 輸出寫的，init 用 `Task`、事件用 `Agent` 才不失配。init 字面與實際工具名不同屬 CC 既有行為，在 FR-016-09 註明，不視為缺陷。
- 實作提醒：init 清單產生處只做這一個顯示對應（`Agent`→`Task`），不改工具註冊名；與 D-069（CC 工具名）同單或先後派時，對應表放在 D-069 的工具名常數旁，避免兩處各寫一份。

- **PM 裁決（2026-12-20，backlog e45f4129a）**
  - OQ-1：小寫名保留一版，作為 CC 名稱的別名，並在 stderr 印 deprecation，下一個 minor 移除。與 D-069（工具改用 CC 名稱）同策略，建議同單或先後派。AC-016-04 依別名期間斷言（結果為 Bash、Read，stderr 一行 deprecation）。
  - OQ-2：未知名稱完全靜默（對標 CC，不印提示；沒有平台需求，不設例外）。
  - OQ-3：預設集合＝ommd 現行實際註冊的完整內建工具（`Agent::new` 預設）。
    - 含 Glob／Grep：沿用 SA-202 OQ-3 PM 裁決；ommd 沒有 bfs／ugrep 綁定，所以全平台註冊。
    - ommd 專有的 fs／memory／mcp／subagent 系列暫時保留，以免既有工作流回歸；要縮減另立 REQ。
    - 移除 `tools.rs` 的 bash-only 遺留（同 D-068）。
  - OQ-4（`Task`／`Agent` 名稱）：交 Lead。
  - OQ-5：設定檔 `tools` 鍵保留一版並印 deprecation（改用 `--tools` 或 `permissions.deny`），下一個 minor 移除。
  - AC-016-12：REQ-250 AC-250-R04 已隨本 REQ 修訂（SA 2026-12-20）。

## 變更紀錄
- 初版：依 `claude --help` 建立（佔位 AC）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：補 CC 官方文件引文與黑箱實測 T01～T21；確認 `""` 合法、未知名稱靜默忽略、大小寫敏感、MCP 不受影響、`--allowedTools` 不加工具、CC 無 `tools` 設定鍵；列出 ommd 缺口（`tools.rs:197-220`、互動模式不套用、預設 bash-only 遺留）；新增 OQ-1～5；標註 REQ-250 AC-250-R04 須修正。
- 2026-12-20：PM 採用（e45f4129a），OQ 裁決寫入開放問題段；REQ-250 AC-250-R04 同步修訂。
- 2026-12-25：SA-017 第二次 review FAIL（需求待釐清）：以 CC 2.1.358 實測資源工具歸類，定義為內建工具，改寫 FR-016-05 與 AC-016-09。實測：stub MCP 與腳本在 `ommd-sandbox/sa-tmp/sa-017/srv/`，結果在 `ommd-sandbox/sa-tmp/sa-017/out/run-2.json`（六案；`run-1.json` 為首輪，stub 未宣告 resources，資源工具不出現）。
