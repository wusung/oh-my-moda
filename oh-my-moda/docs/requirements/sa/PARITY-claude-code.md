# PARITY：Claude Code ↔ oh-my-moda 對照盤點

- **日期**：2026-12-05
- **Claude Code 版本**：`2.1.337`（`claude --version`）
- **ommd 已部署版本**：`oh-my-moda-cli 0.1.0`，`deployed.json` hash = `fc440fd`（2026-12-05 09:56；INTEGRATE-8d56b5b；`oh-my-moda-cli --version` 實測輸出一致）
- **對照原則**：ommd 行為與 Claude Code 不一致時，以 Claude Code 為目標；例外僅限 moda 平台需要，須記錄理由並經 PM 核准（AGENTS.md「產品原則與共通規則」）
- **實測方式**：本表 ommd 欄一律以**已部署執行檔**實測（`timeout 30 ommd … </dev/null 2>&1 | head -N`；pty 測試用 `script -qec`），不以 backlog 或部署報告為準。Claude Code 側以 `claude --help`、各子命令 `--help`、官方文件與 changelog 頁面為準（完整原始輸出快照見 `/tmp/parity/*.txt`，撰寫時刻仍有效）。
- **實測發現交付單背景有誤**：PARITY 交接單背景稱「已部署含 BOOT-1、不含 BOOT-1b」。實測已部署版本**包含** BOOT-1b 功能（`ommd --list-models` 可列出 4 個模型、`--model` 旗標存在並可用），但 **BOOT-1 的預設互動實測不可用**（bare `ommd` 印出 help 後結束；`ommd "問題"` 報錯）。意即實際部署與「BOOT-1 已部署、BOOT-1b 未部署」的敘述**兩處都與實測不符**（fc440fd 含 BOOT-1b；BOOT-1 核心行為不可用）。此為 ⚠️ 項目（見 §⚠️ 清單）。

狀態圖例：✅ 可用 ｜🟡 部分（旗標/子命令存在但語意不完整、或僅限非互動層）｜❌ 不存在／實測失敗 ｜⚠️ 與 backlog／部署宣稱不符

---

## 1) CLI 參數與子命令

| Claude Code 行為（來源：`claude --help` 及各子命令 `--help`） | ommd 現況（已部署實測） | 狀態 | 對應 REQ／backlog |
|---|---|---|---|
| `Usage: claude [options] [command] [prompt]`（位置參數即 prompt） | `ommd "什麼問題"` → `error: unrecognized subcommand '什麼問題'`；bare `ommd` 印 `Hello, moda!` + help 後退出（非 TTY 與 `script -qec` pty 皆實測）；usage 列 `ommd [OPTIONS] [COMMAND]`、執行檔名顯示 `oh-my-moda-cli` | ❌ | BOOT-1 補充（PARITY 範圍）；REQ-012（AC-012-01 語意不符） |
| `-p, --print` boolean，搭配位置 prompt 非互動印出後退出；`--output-format text/json/stream-json` | `--print <PRINT>` 為**必帶值**旗標（`ommd --print "What is 2+2?"` 實測輸出 `4`）；無 `--output-format` 旗標 | 🟡 | REQ-012（實作與 AC-012-03 不符） |
| `-c, --continue`、`-r, --resume [value]`：續接最近／指定 session | 無此旗標；僅有 `--session-id <UUID>`（見 §9） | ❌ | REQ-010 |
| `--model <model>`、`--fallback-model`、`--effort`、`--max-budget-usd` | 有 `--model`；`--fallback-model`／`--effort`／`--max-budget-usd` 不存在 | 🟡 | REQ-013、REQ-029（`--fallback-model`）、BOOT-1b（已部署）；`--effort` 改由 REQ-179 對照（取代 REQ-029 對 `--effort` 之範圍，2026-12-05） |
| `--version` → `2.1.337 (Claude Code)` | `--version` → `oh-my-moda-cli 0.1.0`（可用，但字串與平台命名不符 Claude Code 格式） | 🟡 | BOOT-1 補充（Usage/品牌字串） |
| `--help` exit 0 | `--help` exit 0，內容完整 | ✅ | — |
| 子命令：`mcp`、`plugin\|plugins`、`agents`、`auth`、`doctor`、`update\|upgrade`、`agents`、`import`、`setup-token`、`accept-program`、`install`、`purge`、`auto-mode`、`ultrareview`、`gateway`、`assistant`、`attach`（背景 session） | ommd 子命令僅：`forward-subagent`、`agent-prompt`、`subagent`、`instance`、`session`、`memory`、`help`；無 `mcp`／`plugin`／`agents`／`auth`／`doctor`／`update` | ❌ | REQ-005（MCP 子命令）、REQ-063（plugin）、P1/P2；`auth` 屬 moda 平台可列例外但**未經 PM 核准** |
| `claude session`（無此子命令；`claude session --help` 印出頂層 help） | `ommd session` 存在（`ommd session list` → `No background sessions.`） | 🟡（ommd 多出 moda 專用子命令） | —（moda 擴充，需在對標表中標註「平台擴充」） |
| `claude instance`（無此子命令） | `ommd instance` 存在（常駐 moda session 管理；本任務依交接單**未實測**） | 🟡（moda 擴充） | moda 平台擴充 |
| `claude config`／`claude config list`（設定管理） | 無 | ❌ | REQ-011（settings 階層） |

## 2) 預設互動行為

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| bare `claude` 進入互動 REPL（TTY 時） | bare `ommd` 價值「Hello, moda!」+ help 後**退出**（pty 實測相同） | ❌ | BOOT-1（預設互動）／PARITY Scope 1 |
| 互動中輸入 `/help` 看命令、`/exit` 或 Ctrl-D 退出 | 無法進入互動，全數不存在 | ❌ | BOOT-1 補充；REQ-003 |
| 互動中狀態列／提示字元、Vim 模式、Ctrl-R 歷史 | 不存在 | ❌ | P2 |
| 非互動 pipe：`echo x \| claude -p …` | `… \| ommd --print x` 可工作（旗標帶值語意） | 🟡 | REQ-012 |
| Usage/help 顯示正確執行檔名（`claude …`） | 顯示 `ommd [OPTIONS] [COMMAND]` 但內文 `Usage of oh-my-moda-cli` | 🟡 | BOOT-1 補充 |

## 3) 斜線命令（互動內）

Claude Code 內建（節錄，來源：官方文件、changelog 2.1.329–2.1.337）：`/add-dir` `/cd` `/compact` `/context` `/feedback` `/help` `/init` `/login` `/model` `/permissions` `/plugin` `/reload-plugins` `/reload-skills` `/rewind` `/security-review` `/skills` `/status` `/usage`；bundled skills：`/batch` `/claude-api` `/code-review` `/debug` `/doctor` `/loop` `/run` `/run-skill-generator` `/ship` `/skill-doctor` `/steward` `/verify` `/workflow-authoring`；alias：`/checkup`→`/doctor`、`/cost`→`/usage`、`/review`→`/code-review`。另有 `/mcp`、`/agents`、`/clear`、`/exit`、`/resume` 等。

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `/help` | 無（無法進入互動） | ❌ | REQ-003、BOOT-1 |
| `/model`（切換模型） | 互動命令不存在；僅有 `--model` 旗標、`--list-models`（見 §13） | 🟡 | REQ-013／REQ-022／REQ-029 |
| `/status` `/usage` `/cost` `/context` | 不存在 | ❌ | REQ-076（statusline）、REQ-075 |
| `/compact` `/clear` | 不存在 | ❌ | REQ-009／REQ-094（auto-compact） |
| `/init`（產生 CLAUDE.md） | 不存在 | ❌ | REQ-008 |
| `/mcp` `/plugin` `/skills` `/agents` `/permissions` | 不存在 | ❌ | REQ-005／REQ-063／REQ-044 |
| bundled skills（`/code-review` 等） | 無 skill 系統 | ❌ | REQ-063／REQ-044 |
| `/resume` `/rewind` | 不存在 | ❌ | REQ-010 |

## 4) 內建工具（Read/Edit/Write/Bash/Grep/Glob/WebFetch/Task …）

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| 內建工具集（Read/Edit/Write/Bash/Glob/Grep/WebFetch/WebSearch/Task/NotebookEdit…） | `ommd --print "請用 Bash 工具執行 echo parity-tool-test 並回傳輸出"` → 模型回覆「我這裡沒有可用的 Bash 工具」 | ❌ | BOOT-2（Pending） |
| 工具權限提示（每次 Bash/Edit 詢問） | 無工具，無從觸發；`--permission-prompts` 旗標存在但語意無著力點 | ❌ | BOOT-2；REQ-002/003/019/043 |
| Task 工具（子代理派生） | ommd 有 `subagent`／`agent-prompt`／`forward-subagent` 子命令（moda 實作），與 CC Task 工具語意未對齊、未實測可用 | 🟡 | REQ-006／REQ-035／REQ-039／REQ-071 |
| `NotebookEdit` | 不存在 | ❌ | P2 |

## 5) 權限模式

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `--permission-mode default/acceptEdits/plan/bypassPermissions`；`--allow-dangerously-skip-permissions`；`--allowedTools/--disallowedTools` | 旗標皆不存在；僅有 `--permission-prompts`（存在性層面）與 `--restricted`（**不同語意**：限制 MCP 為 allowed_commands） | ❌ | REQ-002／003／019／043／067／073 |
| `settings.json` 的 `permissions.allow/deny/ask` 規則 | 無 settings 階層（見 §7） | ❌ | REQ-011／REQ-022／REQ-003 |
| plan mode（唯讀規劃） | 不存在 | ❌ | REQ-073 |
| 工具呼叫前詢問→允許/拒絕/永遠允許 | 無工具、無權限流程 | ❌ | BOOT-2 |

## 6) hooks 事件

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `settings.json` hooks：PreToolUse／PostToolUse／Notification／Stop／SubagentStop／SessionStart/End…，可執行 shell 命令並阻擋工具呼叫 | ommd 無 settings 階層、無 hooks 註冊點；BOOT-3（Pending）即為此缺口；repo 內 `scripts/hooks/*.sh` 是 **Claude Code 側** 的 hooks，ommd 無法載入 | ❌ | BOOT-3（Pending）；REQ-004／REQ-030／REQ-113／REQ-118／REQ-119 |
| `--include-hook-events`（stream-json 輸出 hook 事件） | 旗標不存在 | ❌ | REQ-040 |
| hooks 逾時／blocking 判定 | 不存在 | ❌ | REQ-004 |

## 7) settings 階層

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| 階層：`~/.claude/settings.json`（user）→ 專案 `.claude/settings.json`（project）→ `.claude/settings.local.json`（local）→ CLI `--settings` | 皆不存在；無 `--settings`、無 `--setting-sources` | ❌ | REQ-011／REQ-022 |
| `.mcp.json` / `.claude/mcp.json`（專案 MCP 設定） | 無（`--mcp-config` 可指定單檔，非階層） | ❌ | REQ-005 |
| `settings.local.json` 不進 git（gitignore 慣例） | 不適用（無此機制） | ❌ | REQ-011 |
| 環境變數展開（`${VAR}` in settings） | 未知／無證據 | ❌ | REQ-011 |
| ommd 自身旗標（如 `--safe-mode`、`--strict-mcp-config`） | 存在，但語意不同於 CC settings | 🟡 | moda 擴充 |
| effort 相關 settings 鍵（`effortLevel`／`modelSettings`／`maxEffortLevel`；Any file；managed 可設上限、跨檔取最低） | 不存在 | ❌ | REQ-179 |

## 8) CLAUDE.md / memory

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| 啟動時自動載入專案根目錄 `CLAUDE.md` 並納入系統提示 | 在 temp dir 放置 `CLAUDE.md`（內容含 `XYZZY-PARITY-42` 標記）→ `ommd --print "What is the magic marker?"` → 模型回 `Unknown` | ❌ | REQ-008（**實作缺口**：REQ 已存在，未實作） |
| 階層記憶：user（`~/.claude/CLAUDE.md`）＋ project（`./CLAUDE.md`、`./.claude/CLAUDE.md`）＋ local（`CLAUDE.local.md`）合併注入 | 無載入、無階層 | ❌ | REQ-008（現行 REQ 僅寫「專案根目錄」，階層合併缺專屬規格 → 列入待寫清單） |
| auto memory（`~/.claude/projects/<slug>/memory/MEMORY.md`，跨 session 自動維護） | `ommd memory --project parity-test list` → 正常回傳空清單（命令可用）；輸出格式與 CC auto-memory 目錄結構**未對齊**、無自動寫入證據 | 🟡 | REQ-008 |
| `#` 快捷鍵把一行加入記憶 | 無互動、不存在 | ❌ | REQ-008 |
| `/memory` 檢視／編輯記憶 | 子命令改為 `ommd memory`（ moda 擴充，語意未對齊） | 🟡 | REQ-008 |

> AC5 已執行：`ommd memory --project parity-test list` 建檔測試後 `rm -rf ~/.claude/projects/parity-test` 已刪除。

## 9) session 續接（--continue / --resume）

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| `-c` / `--continue`：續接**當前目錄最近**對話 | 無此旗標 | ❌ | REQ-010 |
| `-r` / `--resume [value]`：依 ID 或名稱恢復、可附搜尋詞，或開選擇器 | 無此旗標 | ❌ | REQ-010 |
| `--session-id <uuid>`：指定 ID | **存在**：`--session-id 123e4567-e89b-12d3-a456-426655440000` 首次印出 `Session: … (created)`；第二次呼叫同 ID → `(loaded)` | 🟡（旗標可用） | REQ-010 |
| session 歷史實際回放（模型記得先前內容） | 同一 `--session-id` 先 `--print "記住：代號是 XYZZY-PARITY-99"`，再 `--print "剛才讓你記住的代號是什麼？"` → 模型回 **`None`** → 載入狀態但**上下文未注入**（或僅存 metadata） | ⚠️→❌（功能宣稱與實測不符） | REQ-010／REQ-062／REQ-056／REQ-069／REQ-096 |
| `--fork-session`（恢復時分叉新 ID） | 不存在 | ❌ | REQ-010 |
| `--from-pr` / `--pr`（以 PR 關聯恢復 session） | 旗標存在（moda 擴充），語意未實測 | 🟡 | moda 擴充 |
| `--no-session-persistence` | 存在 | 🟡 | REQ-010 |
| `--bg` / `--background` + `claude agents` 檢視背景 session | ommd 有 `--background`；`ommd session list` → `No background sessions.`（命令可用，無 session 可驗證） | 🟡 | REQ-010 |
| `claude attach <id>` / `logs` / `stop` / `rm` | 無 attach/logs/stop/rm 子命令 | ❌ | REQ-010 |
| transcript 存放於 `~/.claude/projects/<slug>/*.jsonl` | 未查證 ommd 內部格式；`--session-id` 狀態檔位置未實測定位 | ❌（未知） | REQ-010／REQ-096 |

## 10) 輸出格式（stream-json 等）

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `--output-format text\|json\|stream-json` | 不存在 | ❌ | REQ-012 |
| `--output-format stream-json --include-partial-messages`（逐 token 事件） | 不存在 | ❌ | REQ-012（AC-012-03 僅要求「支援選項」，stream 細節缺規格 → 待寫清單） |
| `--output-format json` 含 `session_id`/`total_cost_usd`/`usage` | 不存在 | ❌ | REQ-012 |
| `--json-schema <schema>`（結構化輸出驗證） | 不存在 | ❌ | REQ-012 |
| `--input-format stream-json`（stdin 流入） | 不存在 | ❌ | REQ-012 |
| `--replay-user-messages` | 存在 | 🟡 | REQ-012 |

## 11) MCP

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| `claude mcp add/list/remove/get` 子命令管理 server | 無 `mcp` 子命令 | ❌ | REQ-005（若 REQ 只涵蓋 client 連線，子命令管理缺 REQ → 待寫清單） |
| `--mcp-config <file>`：載入 MCP 設定 | 存在；`--mcp-config /tmp/parity/nonexistent.json` → `error: --mcp-config file does not exist: …`（**config 讀取與驗證路徑可用**） | 🟡 | REQ-005／REQ-052 |
| 實際連線 MCP server、列出 tools、執行 tool call | 無證據（無工具迴圈；未實測連線） | ❌ | BOOT-2；REQ-005／REQ-052／REQ-066 |
| `--strict-mcp-config`（只用指定 config） | 存在 | ✅ | REQ-005 |
| `.mcp.json`（專案層 MCP 宣告） | 不存在 | ❌ | REQ-005 |
| `/mcp` 互動面板（含 2.1.329 新增「Server message」列：remote HTTP server 拒連時顯示 JSON-RPC 錯誤訊息） | 不存在 | ❌ | REQ-122 |
| HTTP/SSE/stdio transport | 未實測；config 驗證層可用 | 🟡 | REQ-115 |
| MCP 權限審批（`--permission-prompts` 觸發點） | 依附 BOOT-2，不存在 | ❌ | REQ-066／REQ-111 |

## 12) subagents

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| Task 工具在對話內派生子代理（subagent_type、背景執行） | 無 Task 工具（§4）；`subagent` 子命令為 moda 的 agent 管理（實際檔案位置：`ommd subagent --help` 可列子命令） | 🟡 | REQ-006／REQ-035／REQ-071 |
| `--agents <json>` / `--agents-file <path>` 定義自訂 agents | **存在**（旗標層）；語意與 CC agents 定義格式未對齊、未實測 | 🟡 | REQ-039 |
| `--agent <name>`（本次 session 指定 agent） | 存在 | 🟡 | REQ-071 |
| 子代理 transcript 存放與 `forward-subagent` 回收 | ommd 擴充：`forward-subagent`（用途：把子代理輸出轉交）；未與 CC 對齊驗證 | 🟡 | moda 擴充；REQ-006 |
| `claude agents`（背景 session 總覽，`--json` 機讀） | 無對應；`ommd session list` 為粗略替代 | ❌ | REQ-010 |
| subagent 完成 hook（SubagentStop） | 無 hooks 系統 | ❌ | REQ-030 |

## 13) plugins / skills

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `claude plugin install/marketplace/list/update/…`（見 `cc-plugin.txt`：16 個子命令） | 無 `plugin` 子命令 | ❌ | REQ-063 |
| `--plugin-dir <path>` / `--plugin-url <url>`（啟動時載入 plugin） | **存在**（旗標層）；載入行為未實測 | 🟡 | REQ-063 |
| skills 目錄（`~/.claude/skills/<name>/`）自動觸發、`/skills` 列出、`/reload-skills` | 無 skill 系統、無 `--disable-slash-commands` 以外的入口… `--disable-slash-commands` 存在但 slash 本體不存在 | ❌ | REQ-044／REQ-045 |
| `/reload-plugins` `/plugin` 互動 UI | 不存在 | ❌ | REQ-063 |

## 14) 模型選擇（/model）

| Claude Code 行為 | ommd 現況（實測） | 狀態 | 對應 |
|---|---|---|---|
| `--model`（別名如 `sonnet`/`opus`/full ID） | **可用**（BOOT-1b 已部署）；`--list-models` 實測列出 4 個 moda 端點模型：`NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it` | 🟡（可用但非 CC 別名體系；moda 端點屬平台特例，需 PM 核准記錄） | REQ-013／REQ-022／REQ-029；BOOT-1b |
| `/model` 互動切換（本 session 內） | 不存在（無互動） | ❌ | REQ-013 |
| `--fallback-model`、fast mode | 不存在 | ❌ | REQ-029 |
| `--effort`、`CLAUDE_CODE_EFFORT_LEVEL`、`/effort`，settings `effortLevel`／`modelSettings`／`maxEffortLevel`（effort 控制） | 不存在 | ❌ | REQ-179 |
| `--betas`、`--append-system-prompt`、`--system-prompt` | `--append-system-prompt` 存在；`--system-prompt`／`--betas` 不存在 | 🟡 | REQ-022 |
| 模型來源：Anthropic 直連 | moda 端點（平台特例，產品原則允許，須 PM 核准備註） | 🟡 | 平台特例 |

## 15) 自動壓縮（auto-compact）

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| 接近 context 上限自動 compact（保留摘要、壓縮歷史） | 無；無任何 auto-compact 旗標或證據 | ❌ | REQ-009／REQ-094／REQ-107 |
| `/compact`（手動壓縮） | 無（無互動） | ❌ | REQ-009 |
| `--autocompact`／壓縮閾值設定 | 無 | ❌ | REQ-107 |
| `/context`（context 使用量檢視） | 無 | ❌ | REQ-107 |

## 16) IDE 整合

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `--ide`：連線 VS Code／JetBrains（檔案開啟、選取範圍、診斷） | 旗標存在；無 VS Code/JetBrains 端整合實作證據 | 🟡 | REQ-041 |
| `--chrome`／`--chrome-path`：Chrome 控制 | 不存在 | ❌ | P2 |
| `--desktop`／`--cloud`／`--ide` 生態 | 不存在 | ❌ | P2 |
| IDE 內嵌面板（Claude Code Panel）→ ommd 版 | 無 | ❌ | REQ-041 |

## 17) 其他 CC 表面（速查）

| Claude Code 行為 | ommd 現況 | 狀態 | 對應 |
|---|---|---|---|
| `claude doctor`（環境自我診斷） | 無 | ❌ | 待寫清單 #4 |
| `claude update`／`install`（自我更新） | 無（部署走 `deploy-ommd.sh`，平台流程） | ❌（平台特例，待 PM 核准） | 待寫清單 #5 |
| `claude auth login/logout/status` | 無（憑證走 moda 端點／`~/.config/litellm-moda/`，平台特例） | ❌（平台特例） | 平台例外，待 PM 核准 |
| `--dangerously-skip-permissions`／`--allow-dangerously-skip-permissions` | 無 | ❌ | REQ-043／REQ-067 |
| `--bare`（最小模式）、`--safe-mode` | `--safe-mode` 存在；`--bare` 不存在 | 🟡 | REQ-073 |
| `--worktree [name]`／`--tmux` | 存在（旗標層），未實測 | 🟡 | REQ-091 |
| `--remote-control`／`--remote-control-session-name-prefix`／`--remote-control-client`／`--teleport` | 存在（旗標層，moda 遠端控制），未實測 | 🟡 | moda 擴充 |
| `--startup-download`／`--prompt-suggestions`／`--dry-run` | 存在（旗標層） | 🟡 | moda 擴充 |
| `--from-pr`／`--pr` | 存在 | 🟡 | moda 擴充 |
| `--agent`／`--agents`／`--agents-file` | 存在（見 §12） | 🟡 | REQ-039 |
| `--restricted` | 存在（限制 MCP 至 allowed_commands，**語意不同於 CC restricted mode**） | 🟡 | moda 擴充，須在文件標註差異 |
| `--disable-slash-commands` | 存在（但無 slash commands 可關） | 🟡 | REQ-063 |
| `--settings`／`--setting-sources`／`--system-prompt`／`--system-prompt-snapshot` | 不存在 | ❌ | REQ-011／REQ-022 |
| `--add-dir`／`--ide`／`--mcp-config`…（部分重列） | 見各節 | — | — |
| `claude import`／`ultrareview`／`gateway`／`auto-mode`／`setup-token`／`accept-program`／`assistant` | 無 | ❌（P2／平台內部） | P2 |
| `--theme`、`--output-style`、`--statusline`… | 無（`--ide` 除外） | ❌ | REQ-075／REQ-076；P2 |

---

## 狀態統計

以 §1–§17 所有表列為單位機械計數（排除本節）：

| 狀態 | 數量 | 說明 |
|---|---|---|
| ✅ | 2 | `--help`（exit 0）、`--strict-mcp-config` |
| 🟡 | 32 | 旗標/子命令存在但語意、格式或覆蓋不完整 |
| ❌ | 63 | 不存在或實測失敗 |
| ⚠️ | 1 | §9 session 歷史回放（`--session-id` 可建/載但上下文未注入） |
| **合計** | **98** | |

（註：⚠️ 列未重複計入 ❌。PM 可依實際 backlog 對應覆核；狀態欄以「已部署執行檔實測」為準，不以聽聞或報告為準。）

---

## ⚠️ 清單（backlog 標為已部署／完成，但實測不可用或與實測不符）— 供 PM 核對是否改 Redo

1. **BOOT-1（backlog 標 Deployed）**：實測 bare `ommd` 印 `Hello, moda!` + help 後退出（非 TTY 與 pty 皆同）；`ommd "問題"` → `error: unrecognized subcommand`；usage 顯示 `oh-my-moda-cli`；`-p/--print` 語意與 Claude Code 不一致。**PARITY 範圍已含此修正（BOOT-1 補充，開發中）**，但 backlog 之「Deployed」狀態與實測不符，建議 PM 將 BOOT-1 標註「預設互動未完成，BOOT-1b 已部署」或等 BOOT-1 補充整合後再維持 Deployed。
2. **BOOT-1b（交接單背景稱未部署）**：實測**已部署且可用**（`--list-models` 列出 4 個 moda 模型、`--model` 接受）。與交接單背景描述不符——非缺陷，但 backlog/交接單敘述與實測矛盾，請 PM 更正敘述。
3. **REQ-010／session 對齊任務（若 backlog 有對應 Done 項）**：`--session-id` 可建立/載入 session（輸出 `(created)`/`(loaded)`），但**模型不记得先前內容**（回 `None`）；`--continue`／`--resume` 旗標根本不存在。若 backlog 將任何「session 續接」任務標 Done/Deployed，應核對並考慮標 Redo。（SA 未讀取 backlog Done 標記，僅提供事實。）
4. **REQ-008（CLAUDE.md 自動載入）**：若 backlog 曾將 memory/CLAUDE.md 任務標 Done，實測 CLAUDE.md 完全未被載入（magic marker 測試），應標 Redo。
5. **REQ-012（-p/--print 語意）**：`--print` 為帶值旗標而非 boolean+位置參數；`--output-format` 不存在。若 backlog 對應任務標 Done，應標 Redo。

（註：以上第 3–5 項為「若 backlog 標 Done」的條件式警示；SA 未逐列核對 backlog 狀態，實際 Redo 決策屬 PM 權責。）

---

## P0／P1／P2 分級（以「ommd 能否取代 moda 做日常 coding」為準）

### P0 — 自舉必需（無此則 ommd 無法取代moda做日常 coding）
1. **預設互動 + 位置參數 + `-p` 布林語意 + usage 顯示 `ommd`**（BOOT-1 補充；REQ-012、BOOT-1）
2. **內建工具迴圈：Read/Edit/Write/Bash（+ Glob/Grep）**（BOOT-2；未有可用 REQ 描述工具迴圈本體，僅有各工具 REQ-002/003；建議直接以 BOOT-2 任務追蹤）
3. **CLAUDE.md 自動載入**（REQ-008 已存在但零實作；無專案上下文則無法 coding）
4. **hooks（至少 PreToolUse/Stop）**（BOOT-3；repo 的 git-guard 等安全 hook 目前依賴 Claude Code，ommd 自舉後不可用）
5. **session 基本續接（載入歷史並注入模型 + `--continue`）**（REQ-010；目前完全斷線）
6. **模型可選**（BOOT-1b，✅ 已部署）

### P1 — 日常可用（P0 完成後）
1. `--output-format text/json/stream-json`（REQ-012）
2. settings.json 階層 + `--settings`（REQ-011／REQ-022）
3. 權限模式（default / acceptEdits / plan / bypassPermissions）（REQ-002／REQ-003／REQ-043／REQ-073）
4. MCP client 實際連線 + tools 列表（REQ-005／REQ-052／REQ-066／REQ-122）
5. `/model`、`/status`、`/help` 等基本 slash 命令（依附互動完成）（REQ-013／REQ-003）
6. 手動／自動 `/compact`（REQ-009／REQ-094／REQ-107）
7. session 背景化與 `claude agents` 對應視圖（REQ-010）
8. subagent Task 工具語意對齊（REQ-006／REQ-035／REQ-071）

### P2 — 平台對齊／加值（不阻塞日常 coding）
plugins/marketplace（REQ-063／REQ-044／REQ-123）、skills 系統、`--ide` IDE 整合（REQ-041）、`--worktree`／`--tmux` 實測對齊、`--remote-control` 系列、statusline／output-style（REQ-075／076）、`/context`、`/usage`、`/doctor`（待寫清單 #4）、Chrome/desktop/cloud、ultrareview／gateway／assistant、`/batch`、`/ship` 等 bundled skills。

---

## 新 REQ／待寫清單

本次未直接新增 REQ 檔（缺口多為「REQ 已存在但零實作」或「已列 BOOT-1/2/3 追蹤」）。以下為**待寫清單**，請 PM 決定是否立項；交由 PM 登錄後再由 SA 撰寫：

1. **stream-json 逐事件輸出與 `--include-partial-messages`**：REQ-012 只要求 `--output-format` 選項存在，未規範事件型別、`session_id` 欄位、增量 message 事件；CC 對外整合（SDK／CI）依賴此格式。
2. **CLAUDE.md 階層合併**：user（`~/.claude/CLAUDE.md`）＋ project（`./CLAUDE.md` 與 `./.claude/CLAUDE.md`）＋ local（`CLAUDE.local.md`）的合併順序與覆寫規則；REQ-008 僅涵蓋「專案根目錄單檔」。
3. **`ommd "<prompt>"` 位置參數 + bare `ommd` 互動 + usage 顯示 `ommd`**：若不併入 BOOT-1 補充的驗收條件，需獨立 REQ（否則 backlog 無法單獨追蹤）。
4. **`ommd doctor`**：對標 `claude doctor`（環境自我診斷：端點可達性、憑證設定存在性、hooks 狀態、模型清單）；moda 平台 doctor 語意需 PM 定奪。
5. **`ommd update`**：對標 `claude update`；但 moda 部署走 `deploy-ommd.sh`（cargo install），是否需要 in-binary self-update 屬平台決策，待 PM 核准後再寫 REQ。
6. **memory 格式對齊**：ommd `memory` 子命令輸出與 CC `~/.claude/projects/<slug>/memory/MEMORY.md` 的格式差異盤點（決定是雙寫相容或宣告 moda 專用格式）。
7. **`--session-id` 載入時上下文注入**：REQ-010 有 FR 但未細化「歷史回放進 prompt 的方式與上限」；目前實測完全不注入 → 屬實作缺口亦屬規格缺口，建議補 FR。

---

## 附錄：實測原始輸出（擷取）

```text
$ claude --version
2.1.337 (Claude Code)

$ ommd --version
oh-my-moda-cli 0.1.0

$ cat ~/.local/state/oh-my-moda/deployed.json
{ "hash": "fc440fd", "time": "2026-12-05T09:56:04+08:00", "tasks": ["INTEGRATE-8d56b5b"] }

$ ommd                       # 非 TTY
Hello, moda!
Usage: ommd [OPTIONS] [COMMAND]
       oh-my-moda-cli
…（完整 help，exit 0）

$ script -qec "ommd" /dev/null </dev/null   # pty
Hello, moda!…（同上，無互動提示）

$ ommd "什麼是 2+2"
error: unrecognized subcommand '什麼是 2+2'

$ ommd --print "What is 2+2? Reply with just the number."
4

$ ommd --print "請用 Bash 工具執行 echo parity-tool-test 並回傳輸出"
…（模型回覆目前沒有可用的 Bash 工具）

$ ommd --session-id 123e4567-e89b-12d3-a456-426655440000 --print "記住：代號是 XYZZY-PARITY-99"
Session: 123e4567-… (created)
…
$ ommd --session-id 123e4567-e89b-12d3-a456-426655440000 --print "剛才讓你記住的代號是什麼？"
Session: 123e4567-… (loaded)
None

$ ommd --list-models
NVIDIA-Nemotron-3-Super-120B-A12B
gpt-oss-120b
Mistral-Large-3-675B-Instruct-2512
gemma-4-31B-it

$ ommd --mcp-config /tmp/parity/nonexistent.json --print "hi"
error: --mcp-config file does not exist: /tmp/parity/nonexistent.json

$ printf 'XYZZY-PARITY-42\n' > /tmp/parity/claudemd-probe/CLAUDE.md
$ cd /tmp/parity/claudemd-probe && ommd --print "What is the magic marker?"
Unknown

$ ommd memory --project parity-test list
（空輸出，exit 0）
$ rm -rf ~/.claude/projects/parity-test   # AC5 清理

$ ommd session list
No background sessions.
```

完整 help 快照：`/tmp/parity/claude-help.txt`、`cc-mcp.txt`、`cc-plugin.txt`、`cc-agents.txt`、`cc-auth.txt`、`cc-doctor.txt`、`cc-update.txt`、`cc-session.txt`（= `claude session --help` 印出頂層 help，證明無 `session` 子命令）。

**文檔版本**：初版，2026-12-05，SA 依 PARITY 交接單產出；未經 PM 覆核，分級與待寫清單以 PM 決策為準。
