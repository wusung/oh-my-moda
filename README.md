# oh-my-moda (ommd)

oh-my-moda 是一個以 Rust 實作的 CLI 工具，設計為類似 Claude Code 的體驗，但接入不同的模型後端（目前支援 Mistral 等透過 OpenAI 相容 API 的模型）。oh-my-moda 簡稱 **ommd**，提供代理（agent）架構，支援模組化工具、記憶體管理、Hooks 系統等功能。

## 安裝與建置

### 前置條件
- Rust 工具鏈 (建議使用 `rustup`)
- Git

### 建置方式
```bash
# 複製倉儲
git clone <repository-url>
cd oh-my-moda

# 建置專案（包含所有 crates）
cargo build --workspace
```

建置完成後，執行檔將位於：
- `./target/debug/ommd` (開發版本)
- 釋放版本可使用 `cargo build --release --workspace`

### 部署腳本
專案提供部署腳本用於自動建置與安裝：
```bash
bash scripts/deploy-ommd.sh <TaskID>
```
此腳本會：
1. 以 main 分支建立臨時 worktree
2. 執行 `cargo install --locked --force`
3. 進行煙霧測試（`--version`／`--help`）
4. 寫入部署資訊至 `~/.local/state/oh-my-moda/deployed.json`
5. 更新 `DEPLOYMENTS.md` 並 commit
6. 打標籤 `deploy-<時間>-<hash>`

## 基本用法與功能

### 基本指令
```bash
# 顯示說明
ommd --help

# 顯示版本
ommd --version

# 互動模式
ommd --interactive
```

### 已實作功能（根據 backlog Done 項目）
以下是目前已完成並經驗收通過的功能：

- **內建工具 (Builtin tools)** - SA-001
- **權限模式** - SA-002 (支援 user/manual/auto/deny 模式)
- **斜線指令** - SA-003
- **Hooks 系統** - SA-004
- **MCP (Model Context Protocol)** - SA-005
- **副代理管理** - SA-006
- **技能系統** - SA-007
- **記憶體管理** - SA-008
- **內容壓縮** - SA-009
- **工作階段恢復** - SA-010
- **配置層** - SA-011
- **非互動模式** - SA-012
- **工具白名單** - SA-013
- **自訂代理** - SA-014
- **目錄操作** - SA-015
- **除錯模式** - SA-016
- **工具介紹** - SA-017
- **詳細輸出** - SA-018
- **危險權限跳過** - SA-019
- **螢幕閱讀器支援** - SA-020
- **精簡模式** - SA-021
- **Beta 功能** - SA-022
- **簡報模式** - SA-023
- **Chrome 整合** - SA-024
- **Cloud 整合** - SA-025
- **Desktop 整合** - SA-026
- **停用斜線指令** - SA-027
- **努力等級設定** - SA-028
- **模型選擇** - SA-029
- **Hooks 和系統提示自訂** - SA-030
- **輸入/輸出格式** - SA-031
- **除錯日誌檔案** - SA-032
- **自託管環境** - SA-033
- **最大預算限制** - SA-034
- **代理規格** - SA-035
- **背景模式 (Daemon)** - SA-036
- **分支工作階段** - SA-038
- **從 PR 恢復會話** - SA-040
- **IDE 整合** - SA-041
- **Session ID** - SA-042
- **權限提示** - SA-043
- **外掛目錄** - SA-044
- **外掛 URL** - SA-045
- **提示建議** - SA-046
- **遠端控制前綴** - SA-048
- **安全模式** - SA-051
- **嚴格 MCP 配置** - SA-052
- **Worktree 支援** - SA-055
- **無會話持久化** - SA-057
- **停用斜線指令 (備用)** - SA-075
- **互動模式** - SA-077

### 完整指令列表
透過 `ommd --help` 可取得最新可用指令：
```
Usage: ommd [OPTIONS] [COMMAND]

Commands:
  forward-subagent  Forward a prompt to a subagent
  agent-prompt      Prompt an agent by name or label
  subagent          Manage subagents
  instance          Manage Herdr agent instances
  memory            Manage project memory files
  help              Print this message or the help of the given subcommand(s)

Options:
  -v, --version
          Print version
      --startup-download
          Download startup files
      --plugin-dir <PLUGIN_DIR>
          Load plugins from the specified directory or .zip file
      --plugin-url <URL>
          Download a plugin .zip from the specified URL and load it for this session
      --disable-slash-commands
          Disable all slash commands
      --interactive
          Run in interactive mode
      --print <PRINT>
          Print the given text and exit
      --append-system-prompt <APPEND_SYSTEM_PROMPT>
          Append custom text to the system prompt
      --file <spec>
          Download a file from the model endpoint and save to a relative path (format: file_id:relative_path)
      --ide
          Enable IDE integration mode
      --from-pr <FROM_PR>
          Restore the session previously tagged with a PR number or URL (via --pr). Exits 1 if none is tagged
      --pr <PR>
          Tag the session loaded/created via --session-id with a PR identifier (number or URL)
      --session-id <UUID>
          Use a specific session ID (UUID). If it does not exist, a new session is created with that ID
      --no-session-persistence
          Do not persist session state to disk; the session is lost on exit and cannot be resumed
  -b, --background
          Run in background mode (daemon)
      --prompt-suggestions <VALUE>
          Enable or disable prompt suggestions (default: true) [default: true] [possible values: true, false]
      --replay-user-messages
          Replay user messages from stdin to stdout
      --agent <AGENT>
          Default agent type to use (fallback to "default" if not found)
      --agents <AGENTS>
          JSON string or file path containing custom agent types
      --agents-file
          Treat --agents as a file path
      --permission-prompts <TARGET>
          Who answers permission prompts: user (interactive, default), auto (auto-approve), deny (auto-deny)
      --safe-mode
          Safe mode: disable all custom configuration (settings, plugins, keybindings, hooks, skills) and run with factory defaults
      --mcp-config <PATH>
          Path to an MCP server configuration JSON file ({"mcpServers": {...}})
      --strict-mcp-config
          Only allow MCP servers explicitly listed in --mcp-config; disallow all custom or dynamically loaded MCP servers
      --restricted
          Restrict MCP server to only execute commands listed in allowed_commands
      --dry-run
          Dry-run mode: simulate MCP server execution without actually running commands
  -w, --worktree [<NAME>]
          Create a git worktree for this session and run inside it. Optionally takes a name; if omitted, a unique name is auto-generated
      --project <PROJECT>
          Project name for memory operations (default: current directory, Claude Code encoded)
      --remote-control [<NAME>]
          Start a remote control server (optionally with a session name; default name: "default")
      --remote-control-session-name-prefix <PREFIX>
          Prefix for auto-generated remote control session names (e.g., "test-" → "test-<suffix>")
      --remote-control-client <ADDR>
          Connect to a remote control server (host[:port], default port 15001). Authenticates with $OMD_REMOTE_KEY
  -h, --help
          Print help
```

## 目錄結構
```
oh-my-moda/
├── Cargo.lock
├── Cargo.toml
├── TOOL_FRAMEWORK_DESIGN.md          # 工具框架設計文件
├── main.rs                           # 主入口點
├── rust-toolchain.toml               # Rust 工具鏈版本
├── crates/                           # 各個功能庫
│   ├── oh-my-moda-agent              # 代理核心框架
│   ├── oh-my-moda-cli                # CLI 介面實作
│   ├── oh-my-moda-config             # 配置管理
│   ├── oh-my-moda-hooks              # Hooks 系統
│   ├── oh-my-moda-model              # 模型介面
│   ├── oh-my-moda-skills             # 技能系統
│   └── oh-my-moda-ui                 # 使用者介面
├── docs/                             # 文件目錄
│   ├── requirements/                 # 需求文件
│   │   └── sa/                       # 系統分析需求 (REQ-NNN-*.md)
│   ├── acceptance/                   # 驗收報告
│   ├── qa/                           # 品質保證報告
│   ├── test-reports/                 # 測試報告
│   ├── architecture/                 # 架構設計
│   └── coordination/                 # 協調記錄
├── examples/                         # 使用範例
├── handoff/                          # 角色間交接單
├── scripts/                          # 輔助腳本
│   ├── deploy-ommd.sh                # 部署腳本
│   └── hooks/                        # PreToolUse/Stop hooks
└── target/                           # 建置產出目錄
```

## 多角色開發流程

oh-my-moda 採用多角色協作開發流程，詳細規範請參考 [AGENTS.md](AGENTS.md)。主要角色包括：

- **Lead (架構負責人)**：負責技術決策、標準制定、任務分配與驗收
- **SWE (軟體工程師)**：負責功能實作、單元測試、程式碼審查與缺陷修復
- **PM (產品經理)**：負責需求收集、提案撰寫、範圍定義與優先排序
- **Platform (平台/部署/運維)**：負責環境維護、CI/CD 流程、版本基線、部署與回滾
- **SA (系統分析師)**：持續分析 Claude Code 功能並撰寫需求規格
- **Coordinator (協調人)**：作為使用者的主要聯絡人，澄清需求、促進溝通、確保一致性

開發流程採用 Git Worktree 隔離機制，每個 SWE 任務在獨立的工作樹中進行開發、測試與品質保證，完成後透過統一的合併流程入主分支。

## 需求文件位置

所有需求規格儲存在 `docs/requirements/sa/` 目錄下，檔案命名格式為 `REQ-NNN-*.md`，其中 NNN 為需求編號。

需求總表與優先排序見 [Backlog](docs/requirements/backlog.md)，由 PM 負責維護與排序。

## 貢獻指南

1. Fork 本倉儲
2. 建立功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交變更 (`git commit -m 'Add some amazing-feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 建立 Pull Request

請確保您的程式碼符合專案的程式碼風格並通過所有測試。

## 授權

本專案採用 [授權名稱] 授權。詳見 LICENSE 檔案。

## 聯絡方式

如有任何問題，請透過 GitHub Issues 聯絡開發團隊。