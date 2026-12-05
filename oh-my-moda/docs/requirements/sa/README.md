# Claude Code 功能清單總表

| 功能區 | 說明 (含來源) | oh-my-moda 現況 | 建議里程碑 | 對應 REQ 檔 |
|--------|--------------|----------------|------------|-------------|
|內建工具 (Read/Write/Edit/Bash/Glob/Grep/WebFetch 等)| 基於 `claude --help` 顯示的 Tools 節與官方文件【來源: claude --help】 | 部分實作（oh-my-moda-agent 實作了 FsTool、BashTool 等基礎工具） | M1 |REQ-001-builtin-tools.md|
|權限模式| `claude --help` 顯示 `--permission-mode` 選項，具有 acceptEdits、auto、bypassPermissions、manual、dontAsk、plan 等模式【來源: claude --help】 | 未實作（oh-my-moda 目前未實作權限模式機制） | M1 |REQ-002-permission-mode.md|
|slash commands| `claude --help` 未直接列出，但官方文件提iong `/skill`, `/config` 等【來源: Claude Code 官方文件】 | 部分實作（oh-my-moda 透過 Herdr 實作類似功能，但非原生 slash commands） | M2 |REQ-003-slash-commands.md|
|基本安裝/更新| `install [options] [target]` 安裝 Claude Code 原生建置。使用 [target] 選擇版本（穩定、最新或特定版本號）【來源: claude --help】 | 未實作（oh-my-moda 目前未實作安裝指令機制） | M1 |REQ-102-install-command.md|
|hooks| `claude --help` 顯示 `--append-system-prompt` 等與 hooks 相選項，官方文件有 hooks 系統【來源: claude --help】 | 未實作 | M2 |REQ-004-hooks.md|
|MCP (Model Context Protocol)| `claude --help` 顯示 `--mcp-config` 選項，官方文件有 MCP 整合【來源: claude --help】 | 未實作 | M2 |REQ-005-mcp.md|
|subagents| `claude --help` 顯示 `--agent`、`--agents` 選項，官方文件有背景代理【來源: claude --help】 | 部分實作（oh-my-moda 使用 Herdr 實作多角色代理，但非原生 subagents） | M1 |REQ-006-subagents.md|
|skills| `claude --help` 顯示 `--disable-slash-commands` 說明中提ieg skills，官方文件有 skill 系統【來源: claude --help】 | 未實作 | M2 |REQ-007-skills.md|
|memory/CLAUDE.md| `claude --help` 顯示 `--settings` 與 CLAUDE.md 自動發現【來源: claude --help】 | 部分實作（oh-my-moda 有 CLAUDE.md 但未實作自動記憶功能） | M1 |REQ-008-memory.md|
|context compaction| `claude --help` 顯示 `--autocompact` 選項【來源: claude --help】 | 未實作 | M2 |REQ-009-context-compaction.md|
|session resume| `claude --help` 顯示 `--continue`、`--resume`、`--bg` 等選項【來源: claude --help】 | 部分實作（透過 Herdr 能保持工作區，但非原生 session resume） | M1 |REQ-010-session-resume.md|
|設定檔層級| `claude --help` 顯示的 `--settings`、`--setting-sources` 選項，官方文件有用戶/專案/本地設定層級【來源: claude --help】 | 未實作 | M1 |REQ-011-config-layers.md|
|非互動模式 (-p / 輸出格式)| `claude --help` 顯得的 `-p/--print` 選項及各種 `--output-format`【來源: claude --help】 | 已實作（oh-my-moda 透過終端機互動，但支援非互動模式） | M0 |REQ-012-non-interactive.md|
|工具允許清單 (allowed/disallowed tools)| 基於 `claude --help` 顯得的 `--allowed-tools` 與 `--disallowed-tools` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作工具允許清單機制） | M1 |REQ-013-tool-allowlist.md|
|自定義代理 (--agents)| 基於 `claude --help` 顯得的 `--agents` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作自定義代理載入機地） | M1 |REQ-014-custom-agents.md|
|代理指定 (--agent)| `claude --help` 顯示 `--agent <agent>` 選項，說明「Agent for the current session. Overrides the 'agent' setting.」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作代理指定選項） | M1 |REQ-035-agent.md|
|自訂存取目錄 (--add-dir)| 基於 `claude --help` 顯得的 `--add-dir <directories...>` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作自訂存取目錄機地） | M1 |REQ-015-add-dir.md|
|啟動時檔案下載 (--file)| `claude --help` 顯示 `--file <specs...>` 選項，說明「Files to download at startup. Format: file_id:relative_path (e.g., --file file_abc:doc.txt file_def:img.png)」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作啟動時檔案下載選項） | M1 |REQ-037-file.md|
|內建工具選擇 (--tools)| 基於 `claude --help` 顯得的 `--tools <tools...>` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作內建工具選擇機地） | M1 |REQ-016-tools.md|
|偵錯模式 (--debug)| 基於 `claude --heat` 顯得的 `--debug [filter]` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作偵錯模式地） | M1 |REQ-016-debug.md|
|偵錯日誌檔案 (--debug-file)| 基於 `claude --help` 顯得的 `--debug-file <path>` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作偵錯日誌檔案選項） | M1 |REQ-032-debug-file.md|
|詳細輸出 (--verbose)| 基於 `claude --help` 顯得的 `--verbose` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作詳細輸出機地） | M1 |REQ-018-verbose.md|
|允許危險地跳過權限檢查 (--allow-dangerously-skip-permissions, --dangerously-skip-permissions)| 基於 `claude --help` 顯得的兩個相關選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作危險權限跳過機地） | M1 |REQ-019-allow-dangerously-skip-permissions.md|
|無障礙螢幕閱讀器支援 (--ax_screen_reader)| 基於 `claude --help` 顯得的 `--ax_screen_reader` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作無障礙螢幕閱讀器支援） | M1 |REQ-020-ax_screen_reader.md|
|最小化模式 (--bare)| 基於 `claude --help` 顯得的 `--bare` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作最小化模式地） | M1 |REQ-021-bare.md|
|Beta 功能選項 (--betas)| 基於 `claude --help` 顯得的 `--betas <betas...>` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作 Beta 功能選項地） | M1 |REQ-022-betas.md|
|簡要訊息模式 (--brief)| 基於 `claude --help` 顯得的 `--brief` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作簡要訊息模式地） | M1 |REQ-023-brief.md|
|Chrome 模式 (--chrome)| 基於 `claude --help` 顯得的 `--chrome` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作 Chrome 模式地） | M1 |REQ-024-chrome.md|
|--no-chrome| Turn off Claude in Chrome【來源: claude --help】 | 未實作 | M1 |REQ-058-no-chrome.md|
|Cloud 功能 (--cloud)| 基於 `claude --help` 顯示的 `--cloud <description\|session_id\|url>` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作 Cloud 功能地） | M1 |REQ-103-cloud.md|
|自建環境 (--environment)| `claude --help` 顯示 `--environment <environment_id>` 選項，說明「Create a new cloud session that runs on the given self-hosted environment (ccpool_...)」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作自建環境選項） | M1 |REQ-033-environment.md|
|桌面應用程式模式 (--desktop)| 基於 `claude --help` 顯得的 `--desktop` 選項【來源: claude --heat】 | 未實作（oh-my-moda 目前未實作桌面應用程式模式地） | M1 |REQ-026-desktop.md|
|禁用斜線命令 (--disable-slash-commands)| 基於 `claude --help` 顯得的 `--disable-slash-commands` 選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作禁用斜線命令地） | M1 |REQ-027-disable-slash-commands.md|
|努力程度 (--effort)| `claude --help` 顯示 `--effort <level>` 選項，說明「Effort level for the current session (low, medium, high, xhigh, max)」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作努力程度選項） | M1 |REQ-028-effort.md|
|模型選擇 (--model, --fallback-model)| `claude --help` 顯示 `--model <model>` 和 `--fallback-model <model>` 選項，說明分別為「Model for the current session」和「Models to fall back to when the main model is busy or unavailable」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作模型選擇選項） | M1 |REQ-029-model.md|
|最大預算 (--max-budget-usd)| `claude --help` 顯示 `--max-budget-usd <amount>` 選項，說明「Maximum dollar amount to spend on API calls (only works with --print)」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作最大預算選項） | M1 |REQ-034-max-budget.md|
|Hooks 和系統提示詞自訂| `claude --help` 顯示 `--system-prompt`, `--append-system-prompt`, `--system-prompt-snapshot`, `--exclude-dynamic-system-prompt-sections`, `--include-hook-events`, `--include-partial-messages`, `--replay-user-messages` 等選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作 hooks 系統） | M2 |REQ-030-hooks.md|
|輸入/輸出格式| `claude --help` 顯示 `--input-format`, `--output-format`, `--json-schema`, `--prompt-suggestions` 等選項【來源: claude --help】 | 未實作（oh-my-moda 目前未實作輸入/輸出格式選項） | M1 |REQ-031-io-format.md|
|轉發副代理文字| `--forward-subagent-text` 選項將子代理的 text/thinking 領域作為 assistant/user 訊息轉發（包含 parent_tool_use_id），僅在 `--print` 和 `--output-format=stream-json` 下生效。 | 未實作 | M2 |REQ-039-forward-subagent-text.md|
|--ide| Automatically connect to IDE on startup【來源: claude --help】 | 未實作 | M2 |REQ-041-ide.md|
|--no-session-persistence| Don't save sessions to disk; they can't be resumed【來源: claude --help】 | 未實作 | M2 |REQ-057-no-session-persistence.md|
|--permission-prompts <target>| Who answers permission prompts with【來源: claude --help】 | 未實作 | M2 |REQ-043-permission-prompts.md|
|--plugin-dir <path>| Load a plugin from a directory or .zip【來源: claude --help】 | 未實作 | M2 |REQ-044-plugin-dir.md|
|--plugin-url <url>| Fetch a plugin .zip from a URL for this session【來源: claude --help】 | 未實作 | M2 |REQ-045-plugin-url.md|
|--prompt-suggestions [value]| Turn on prompt suggestions. In print/SDK mode, provides suggestions for the next user input【來源: claude --help】 | 未實作 | M2 |REQ-046-prompt-suggestions.md|
|--remote-control [name]| Start an interactive session with Remote【來源: claude --help】 | 未實作 | M2 |REQ-047-remote-control.md|
|--remote-control-session-name-prefix <prefix>| Related to remote control【來源: claude --help】 | 未實作 | M2 |REQ-048-remote-control-prefix.md|
|--replay-user-messages| Re-emit user messages from stdin back on stdout【來源: claude --help】 | 未實作 | M2 |REQ-049-replay-user-messages.md|
|--restricted| Restricted mode: removes the built-in【來源: claude --help】 | 未實作 | M2 |REQ-050-restricted.md|
|--safe-mode| Start with all customizations disabled【來源: claude --help】 | 未實作 | M2 |REQ-051-safe-mode.md|
|--strict-mcp-config| Only use MCP servers from --mcp-config, disallowing custom MCP servers【來源: claude --help】 | 未實作 | M2 |REQ-052-strict-mcp-config.md|
|--teleport [session]| Resume a teleport session, optionally specifying which session to teleport to【來源: claude --help】 | 未實作 | M2 |REQ-053-teleport.md|
|--tmux| Create a tmux session for the worktree【來源: claude --help】 | 未實作 | M2 |REQ-054-tmux.md|
|w, --worktree [name]| Create a git worktree for this session【來源: claude --help】 | 未實作 | M2 |REQ-055-worktree.md|
|--name <name>| Set a display name for this session【來源: claude --help】 | 未實作 | M2 |REQ-056-session-name.md|
|-v, --version| Output the version number【來源: claude --help】 | 未實作 | M0 |REQ-059-version.md|
|ultrareview [options] [target]| Run a cloud-hosted multi-agent code review of the current branch (or a PR number / base branch) and print the findings【來源: claude --help】 | 未實作 | M2 |REQ-060-ultrareview.md|
|模型選擇 (--model，與 REQ-029-model 重複)| `ommd --help` 顯示 `--model <model>` 選項 {: .claude-help} | 未實作 | M1 |REQ-013-model-selection.md|
|採樣溫度 (--temperature)| `claude --help` 顯示 `--temperature <value>` 選項 {: .claude-help} | 未實作 | M1 |REQ-014-temperature.md|
|最大 token 數 (--max-tokens)| `claude --help` 顯示 `--max-tokens <num>` 選項 {: .claude-help} | 未實作 | M1 |REQ-015-max-tokens.md|
|執行模式 (-r / --run)| `ommd --help` 顯示 `-r, --run` 選項 {: .claude-help} | 未實作 | M1 |REQ-016-run.md|
|停用斜線命令 (--disable-slash-commands，與 REQ-027-disable-slash-commands 重複)| `ommd --help` 顯示 `--disable-slash-commands` 選項 {: .claude-help} | 未實作 | M1 |REQ-018-disable-slash-commands.md|
|JSON Schema 驗證 (--json-schema)| `claude --help` 顯示 `--json-schema <schema>` 選項 {: .claude-help} | 未實作 | M1 |REQ-019-json-schema.md|
|互動模式 (--interactive)| `ommd --help` 顯示 `--interactive` 選項 {: .claude-help} | 未實作 | M1 |REQ-020-interactive.md|
|啟動下載 (--startup-download)| `ommd --help` 顯示 `--startup-download` 選項 {: .claude-help} | 未實作 | M1 |REQ-021-startup-download.md|
|設定檔 (-c / --config)| `ommd --help` 顯示 `-c, --config <path>` 選項 {: .claude-help} | 未實作 | M1 |REQ-022-config.md|
|螢幕閱讀器模式 (--ax-screen-reader，與 REQ-020-ax_screen_reader 重複)| `ommd --help` 顯示 `--ax-screen-reader` 選項 {: .claude-help} | 未實作 | M1 |REQ-023-ax-screen-reader.md|
|背景模式 (--background)| `claude --help` 顯示 `--background` 選項 {: .claude-help} | 未實作 | M1 |REQ-036-background.md|
|Fork Session (--fork-id)| `claude --help` 未直接列出，本實作支援 `--fork-id` 參數 {: .claude-help} | 未實作 | M1 |REQ-038-fork-session.md|
|從 PR 恢復會話 (--from-pr)| `claude --help` 顯示 `--from-pr <value>` 選項 {: .claude-help} | 未實作 | M2 |REQ-040-from-pr.md|
|指定會話 ID (--session-id)| `claude --help` 顯示 `--session-id <uuid>` 選項 {: .claude-help} | 未實作 | M2 |REQ-042-session-id.md|
|工具允許/禁止清單 (--allowed-tools / --disallowed-tools，與 REQ-013-tool-allowlist 重複)| `claude --help` 顯示 `--allowed-tools` 與 `--disallowed-tools` 選項 {: .claude-help} | 未實作 | M1 |REQ-070-allowed-tools.md|
|分叉會話 (--fork-session)| `claude --help` 顯示 `--fork-session` 選項：resume 時建立新的 session ID，不沿用原會話 {: .claude-help} | 未實作 | M2 |REQ-061-fork-session.md|
|背景會話管理子命令 (agents/attach/logs/stop/rm/respawn)| `claude --help` 的 Commands 節：`agents`、`attach <id\|name>`、`logs <id\|name>`、`stop\|kill <id>`、`rm <id>`、`respawn [id]` {: .claude-help} | 未實作 | M2 |REQ-062-background-session-commands.md|
|plugin 子命令 (plugin/plugins)| `claude plugin --help`：`install`、`update`、`uninstall`、`list`、`enable`/`disable`、`validate`、`details`、`init`、`marketplace`、`prune`、`tag`、`eval`、`test` 等子命令 {: .claude-help} | 未實作 | M2 |REQ-063-plugin-command.md|
|偵錯模式（舊版，與 REQ-016-debug 重複，保留存檔）| `claude --help` 顯示 `--debug [filter]` 選項 {: .claude-help} | 未實作 | M1 |REQ-017-debug.md|
|認證管理子命令 (auth)| `claude auth --help`：`login`（`--claudeai`/`--console`/`--email`/`--sso`）、`logout`、`status`（`--json`/`--text`） {: .claude-help} | 未實作 | M1 |REQ-064-auth-command.md|
|診斷工具子命令 (doctor)| `claude doctor`：檢查安裝健康狀態（版本、設定、API 連線、遠端控制、自動更新） {: .claude-help} | 未實作 | M1 |REQ-065-doctor-command.md|
|MCP 伺服器管理子命令 (mcp)| `claude mcp --help`：`add`（stdio/sse/http/ws、`-e`/`-H`/OAuth）、`add-json`、`add-from-claude-desktop`、`list`、`get`、`remove`、`login`/`logout`、`reset-project-choices`、`serve` {: .claude-help} | 未實作 | M2 |REQ-066-mcp-subcommand.md|
|Auto mode 規則管理子命令 (auto-mode)| `claude auto-mode --help`：`config`、`defaults [--label <prefix>]`、`critique [--model <model>]`、`reset [-y]` {: .claude-help} | 未實作 | M2 |REQ-067-auto-mode-command.md|
|匯入其他 AI 工具設定 (import)| `claude import --help`：`[source]`（codex/gemini/cursor）、`--dry-run`、`--yes[=<digest>]` {: .claude-help} | 未實作 | M2 |REQ-068-import-command.md|
|清除專案本機資料 (purge)| `claude purge --help`：`[path]`（預設當前目錄）、`--all`、`--dry-run`、`-i/--interactive`、`-y/--yes`；刪除 transcripts/tasks/file history 及 ~/.claude.json 專案條目 {: .claude-help} | 未實作 | M2 |REQ-069-purge-command.md|
|長效認證 token (setup-token)| `claude setup-token`：設定長效認證 token（需 Claude 訂閱），供 CI/headless 非互動環境使用 {: .claude-help} | 未實作 | M2 |REQ-079-setup-token-command.md|
|轉發子代理文字區塊 (--forward-subagent-text)| `claude --help` 顯示 `--forward-subagent-text` 選項：subagent 的 text/thinking blocks 以 assistant/user 訊息（含 parent_tool_use_id）轉發，僅在 `--print` + `--output-format=stream-json` 下生效 {: .claude-help} | 未實作 | M2 |REQ-071-forward-subagent-text.md|
|自我更新 (update\|upgrade)| `claude update\|upgrade`：檢查並安裝最新版；套件管理器安裝則改由套件管理器更新 {: .claude-help} | 未實作 | M3 |REQ-072-update-command.md|
|Sandbox 隔離 (/sandbox、sandbox 設定)| 官方文件 sandboxing：shell 命令的 FS 寫入限制（工作目錄+暫存目錄+--add-dir）與網路 proxy 網域白名單；憑證遮罩；`sandbox.enabled`／`excludedCommands`／`failIfUnavailable` {: .doc} | 未實作 | M2 |REQ-073-sandbox.md|
|檢查點與 rewind（/rewind、雙 Esc）| 官方文件 checkpointing：每 turn 自動快照（上限 100、隨會話保存、約 30 天清理）；`/rewind`（或 `/undo`）還原 code／conversation／兩者，或 Summarize from/up to here；Bash 寫入不追蹤、subagent 編輯多不還原、symlink/hard link 跳過 {: .doc} | 未實作 | M2 |REQ-074-checkpointing-rewind.md|
|輸出風格 (/output-style)| 官方文件 output-styles：內建 Default/Proactive/Concise/Explanatory/Learning；`/output-style` 切換；`.claude/output-styles/*.md` 自訂風格（frontmatter：name/description/keep-coding-instructions/force-for-plugin） {: .doc} | 未實作 | M2 |REQ-075-output-style.md|
|自訂狀態列 (statusLine)| 官方文件 statusline：settings.json `statusLine`（command/padding/refreshInterval/hideVimModeIndicator），stdin 傳入 JSON（model/context_window/cost/rate_limits 等），事件觸發＋300ms debounce＋可選定時刷新 {: .doc} | 未實作 | M2 |REQ-076-statusline.md|
|Vim 編輯模式 (editorMode)| 官方文件 interactive-mode#vim-editor-mode：NORMAL/INSERT/VISUAL，`editorMode: "vim"`，vimInsertModeRemaps（僅使用者/managed 層），完整動作/文字物件/VISUAL 操作 | 未實作 | M2 |REQ-077-vim-mode.md|
|自訂快捷鍵 (keybindings)| 官方文件 keybindings：`~/.claude/keybindings.json`（`/keybindings` 產生）、context×action 綁定、chord（3 秒窗口）、`null` 解綁、保留鍵（Ctrl+C/D/M/[/I/H）、即時生效、驗證報錯 | 未實作 | M2 |REQ-078-keybindings.md|
|Context 用量視覺化 (/context)| 官方文件 commands：`/context [all]` 彩色網格顯示 context 使用分解、最佳化建議、超限警告；fullscreen 摺疊明細 | 未實作 | M2 |REQ-080-context-command.md|
|用量與成本 (/usage)| 官方文件 costs + commands：Session 花費估算（list price／modelPricing）、Prompt cache 行（v2.1.251+）、plan usage breakdown（d/w 切換、≥10% 歸因＋建議、f 自動修復）、usage credits；別名 /cost、/stats | 未實作 | M2 |REQ-081-usage-command.md|
|使用模式分析報告 (/insights)| 官方文件 costs：分析本機最近 ≤200 個未分析會話，輸出 HTML 報告至 ~/.claude/usage-data/report.html（含帶時間戳副本、標頭顯示 analyzed/total、auto-mode 估算、cleanupPeriodDays 清理） | 未實作 | M3 |REQ-082-insights-command.md|
|主題切換 (/theme)| 官方文件 commands：`/theme`——auto（跟隨終端機明暗）、light/dark、daltonized 色盲友善、ANSI 主題、`~/.claude/themes/` 自訂主題、New custom theme… 建立；`Ctrl+T` 切語法高亮 | 未實作 | M2 |REQ-083-theme-command.md|
|背景會話管理 TUI (claude agents)| 官方文件 agent-view：`claude agents` TUI——狀態分組（pinned/review/needs input/working/completed）、Enter 派發/附加、Space peek、Ctrl+T pin、Ctrl+R 改名、Ctrl+X 停止/刪除、--json、worktree 隔離、supervisor 持久化 | 未實作 | M2 |REQ-084-agent-view.md|
|Fast mode (/fast)| 官方文件 fast-mode：`/fast` 切換高速配置（同模型、約 2.5× 速、Fable 5.2/Opus 5.5/Opus 5）；rate-limit 自動降級、usage credits 計費、`fastMode`/`fastModePerSessionOptIn` 設定、組織停用/allowlist 管控 | 未實作 | M3 |REQ-085-fast-mode.md|
|推理強度 (/effort、--effort)| 官方文件 model-config：low/medium/high/xhigh/max，各模型預設不同；設定途徑與優先序（env > 會話選擇 > --effort > settings > 模型預設）；`ultracode` 為獨立設定（跑 xhigh） | 未實作 | M2 |REQ-086-effort-level.md|
|旁路提問 (/btw)| 官方文件 interactive-mode：不中斷主回合、不進對話歷史的 side question；無工具、overlay 呈現、最近 20 組重播、可 fork 成本機背景 subagent | 未實作 | M2 |REQ-087-btw-side-question.md|
|會話內排程 (/loop、CronCreate)| 官方文件 scheduled-tasks：`/loop [interval] [prompt]` 固定／自選間隔（1m–1h）、裸 `/loop` 用內建維護 prompt 或 `.claude/loop.md`；`CronCreate/CronList/CronDelete`（5 欄 cron、50 任務上限、30 天到期、jitter 規則、`CLAUDE_CODE_DISABLE_CRON=1`） | 未實作 | M2 |REQ-088-loop-scheduled-tasks.md|
|語音聽寫 (/voice)| 官方文件 voice-dictation：hold/tap 兩模式、Claude.ai 帳號限定、串流至 Anthropic 轉錄（不耗 token）、`voice` settings 持久化、20 語言、`voice:pushToTalk` 重綁、組織可停用 | 未實作 | M3 |REQ-089-voice-dictation.md|
|雲端排程任務 (/schedule)| 官方文件 routines：`/schedule` 對話式建立（別名 /routines）、Schedule/API/GitHub 三觸發器、cron ≥ 1h、one-off 自動關閉、`/schedule list\|update\|run`、每小時 100 次執上限、Enterprise 需 Remote sessions 開關 | 未實作 | M3 |REQ-090-schedule-cloud-tasks.md|
|完成條件迴圈 (/goal)| 官方文件 goal：session 範圍 Stop-hook 語義、小模型逐回合評估（met/not yet/impossible）、4,000 字元上限、`/goal clear`、背景工作 defer 評估 + check-in、`CLAUDE_CODE_GOAL_CHECKIN_MINUTES` | 未實作 | M2 |REQ-091-goal.md|
|會話摘要 (/recap)| 官方文件 interactive-mode/commands：閒置 ≥3 分鐘且失焦後背景生成單行摘要、≥3 回合才顯示、`/recap` 手動觸發、400 字元上限、`/config` 可關、`-p` 模式不顯示 | 未實作 | M3 |REQ-092-session-recap.md|
|成品分享 (Artifacts)| 官方文件 artifacts：發佈互動網頁到 claude.ai（私有/組織/公開）、`/artifacts` 清單、觀看者以自己 connector 帳號取數、CSP 鎖定、Team/Enterprise 組織管控與 Compliance API | 未實作 | M3 |REQ-093-artifacts.md|
|自動壓縮視窗 (/autocompact)| 官方文件 model-config：`/autocompact [auto\|<tokens>\|<pct>%]`、`--autocompact`、`CLAUDE_CODE_AUTOCOMPACT_WINDOW`、`autoCompactWindow` settings；預設 50%、`0` 關閉自動壓縮、需 ≥100K 上下文模型才有滑桿 | 未實作 | M2 |REQ-094-autocompact.md|
|複製回應 (/copy)| 官方文件 commands：`/copy [N]` 複製倒數第 N 則助手回應；含 code/quote 區塊時互動選擇器（單塊/整則）；`w` 寫入檔案（SSH 用）；回合中排隊執行 | 未實作 | M3 |REQ-095-copy-command.md|
|會話改名 (/rename)| 官方文件 commands：`/rename [name]`；無參數依歷史自動命名；控制/不可見字元置換為空格、200 字元上限（v2.1.221+）；`-p` 可用；claude.ai/桌面 App 同一語義 | 未實作 | M3 |REQ-096-rename-command.md|
|狀態檢視 (/status)| 官方文件 commands：Settings → Status 分頁；版本/模型/帳號/連線；`Session kind`（background job · attached/unattended、interactive）；回應進行中可立即執行 | 未實作 | M3 |REQ-097-status-command.md|
|互動學習課程 (/powerup)| 官方文件 commands：`/powerup`：Start an interactive lesson to learn Claude Code features. Each lesson is an interactive task that teaches a specific concept or feature.{: .doc} | 未實作 | M3 |REQ-098-powerup-command.md|
|終端機設定 (/terminal-setup)| 官方文件命令：`/terminal-setup`：Configure terminal settings such as prompt, colors, and font via an interactive interface or direct parameters.{: .doc} | 未實作 | M3 |REQ-099-terminal-setup-command.md|
|讀取/寫取控制| `/access` 管理 Claude Code 存取資源的權限，例如檔案、目錄或服務的存取控制。 | 未實作 | M3 |REQ-100-access-command.md|
|網關 (gateway)| `gateway` 啟動企業驗證/遙測網關，用於在企業環境中管理 Claude Code 的連線與資料上傳。 | 未實作 | M3 |REQ-101-gateway-command.md|
| accept-program 子命令 | `claude accept-program [path]`：讓 Claude Code 執行剛移動或新安裝的程式（如 git 或 bwrap）。未提供 path 則列出最近變更的程式。【來源: claude --help】 | 未實作 | M1 | REQ-108-accept-program.md |
| Interrupt hook event | Claude Code 2.1.335 changelog：turn 被中斷時觸發 `Interrupt` hook，payload 標明由人、另一個 session 或系統停止。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-109-interrupt-hook.md |
| /code-review REVIEW.md | `/code-review` 支援根目錄預設分支 `REVIEW.md` 與已提交變更路徑上層資料夾的 `REVIEW.md`；大檔／括號路徑／大型 repo 不得靜默略過。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-110-code-review-review-md.md |
| MCP-provided skills | Claude Code 2.1.332 changelog：MCP server 可提供 skills（beta），`/` 選單以 `server:skill` 顯示；本機 skills 維持原名。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-111-mcp-skills.md |
| `/tasks` 工作總覽 | Claude Code 2.1.329 changelog：`/tasks` 納入本 session 的 scheduled tasks、`/loop` wakeups、goal 與本對話 forks；以 `x` 確認後停止其中一項。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-112-session-tasks.md |
| PreSkillShellCommand hook event | Claude Code 2.1.332 changelog：新增 `PreSkillShellCommand` hook 事件，可在 skill／指令的 inline shell 指令載入時拒絕執行；2.1.331 以前的版本若 settings 列出此事件，啟動時開啟 dialog。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-113-preskill-shell-command-hook.md |
| Code Mode（REPL 工具） | Claude Code v2.1.323+：實驗性 Code Mode；Claude 以 JavaScript 寫一次性程式透過 `REPL` 工具執行多次工具呼叫；預設關閉，`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` 啟用；限 Opus 5.5／Sonnet 5.5／Haiku 5.5／Fable 5.2、互動式終端機、特定 provider。【來源: https://code.claude.com/docs/en/code-mode】 | 未實作 | M3 | REQ-114-code-mode.md |
| deniedMcpServers 語義 | Claude Code 2.1.330 changelog：`deniedMcpServers` 的名稱型項目只隱藏該名稱的 claude.ai connector，不再波及同 URL 的其他 connector；欲封鎖整個 URL 須以該確切 URL 作為項目。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-115-denied-mcp-servers.md |
| `/permissions` 無效規則拒絕 | Claude Code 2.1.332 changelog：`/permissions` 拒絕下次啟動會被略過的規則（如缺少工具名的 `rm -rf`），並顯示原因。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-116-permissions-rule-validation.md |
| 資料夾信任提示的設定來源列名 | Claude Code 2.1.329／2.1.330 changelog：信任對話框警告指出此資料夾的 hooks 宣告於何處；啟動與 `/cd` 的 folder trust 提示列出將載入的專案設定檔，啟動時另標示哪些檔案會執行命令，並在拒絕信任時說明結束原因。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-117-trust-prompt-settings-provenance.md |
| Managed hooks 載入失敗警告 | Claude Code 2.1.329 changelog：managed settings 中的 hooks 載入失敗時，於對話中（及 Claude Desktop 與其他非互動主機）顯示警告。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-118-managed-hooks-load-failure-warning.md |
| prompt hook 模型別名 | Claude Code 2.1.330 changelog：prompt hooks 的 `model` 欄位接受模型別名（如 `haiku`、`sonnet`）。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-119-prompt-hook-model-alias.md |
| OTel `assistant_response` 事件 | Claude Code 2.1.332 changelog：response logging 開啟（`OTEL_LOG_ASSISTANT_RESPONSES=1`）時，新增 `assistant_response` OTel 事件（SendUserMessage 送出的文字）；未開啟時 `tool_input` 僅含文字長度。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M3 | REQ-120-otel-assistant-response.md |
| plugin install --json 狀態欄位 | Claude Code 2.1.330 changelog：`claude plugin install --json` 新增 `commandPrinted`（install 命令是否寫 stderr）與 `commandFailed`（命令錯誤退出／被 kill／逾時）。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-121-plugin-install-json-status.md |
| `/mcp` Server message 列 | Claude Code 2.1.329 changelog：`/mcp` 單一伺服器頁面新增「Server message」列，顯示拒絕連線的遠端 HTTP MCP 伺服器回傳的 JSON-RPC error message。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-122-mcp-server-message.md |
| `/status` Marketplace auto-update 列 | Claude Code 2.1.329 changelog：`/status` 新增「Marketplace auto-update」列，列出不自動更新的 managed marketplace 及其原因。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-123-marketplace-auto-update-status.md |
| `-p`/SDK auto mode 無法核實動作的失敗語意 | Claude Code 2.1.337 changelog：`claude -p` 與 SDK 執行在 auto mode 無法檢查某動作時，以 `is_error: true` 與 exit 1 結束；`CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` 可退回舊行為。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-124-print-auto-mode-unchecked-action.md |
| 插件安裝（git 位址） | Claude Code 2.1.337 changelog：新增 `/plugin install <git address>`，終端機內輸入／貼上 `git@`、`https://` 或 `owner/repo` 位址即可安裝插件並立即使用。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-125-plugin-install-git-address.md |
| slash command 參數 Tab 補全與選單 Enter 語意 | Claude Code 2.1.335 changelog：`/model`、`/effort`、`/mcp`、`/advisor`、`/tui`、`/color` 參數支援 Tab 補全；這些命令與 `/plugin`、`/config` 選單中，未方向鍵選取時 Enter 執行輸入文字，選取某列後 Enter 執行該列。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-126-slash-command-arg-completion.md |
| `/status` 診斷清單 | Claude Code 2.1.327 changelog：`/status` 新增一份診斷清單，列出損壞的 agent／skill／command／output style 檔案、keybinding 錯誤、不可用的沙箱、被忽略的 permission settings、永不匹配的 hook matcher。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M3 | REQ-127-status-diagnostics.md |
| `permissions.denyInsteadOfPrompting` | Claude Code 2.1.319 changelog：新增 `permissions.denyInsteadOfPrompting` 設定，會等待權限提示的工具呼叫改為直接拒絕且回合繼續，適用於終端機工作階段、subagents 與 teammates。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-128-deny-instead-of-prompting.md |
| `-p`/SDK hook 進度心跳 | Claude Code 2.1.323 changelog：`claude -p` 與 SDK 工作階段中，hook 長時間執行時每 30 秒發出進度心跳，避免 host（如 Claude Desktop）把回合判定為卡死。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-129-hook-progress-heartbeat.md |
| MCP tasks 背景化 | Claude Code 2.1.319 changelog：當 MCP 伺服器以 task 執行工具呼叫時，立即移至背景並在完成時告知 Claude；`CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND=1` 可改為呼叫內同步等待。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-130-mcp-task-background.md |
| `engines["claude-code"]` 版本閘控 | Claude Code 2.1.323 changelog：`plugin.json` 新增 `engines["claude-code"]`，超出宣告範圍的外掛不會被安裝、更新或載入；安裝與更新挑選符合當前版本的最新版。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-131-plugin-engines-version-gate.md |
| `claude plugin validate` TS hooks 型別檢查 | Claude Code 2.1.323 changelog：`claude plugin validate` 對外掛的 TypeScript hooks 模組執行型別檢查；每項 finding 為 warning，`--strict` 使其失敗。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-132-plugin-validate-ts-hooks.md |
| `plugin validate` bin/ 目錄警告 | Claude Code 2.1.336 changelog：`claude plugin validate` 對 `bin/` 目錄含檔案的外掛發出 warning（claude.ai 拒絕此類外掛）；`--strict` 使其失敗。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-133-plugin-validate-bin-warning.md |
| 長列表 type-to-filter 搜尋（/skills、/model、/help） | Claude Code 2.1.121／2.1.334／2.1.336 changelog：`/skills` 加入 type-to-filter 搜尋框；`/model` 列表超過 25 個模型時顯示搜尋框（比對名稱與模型 ID）；`/help` 命令列表加入搜尋，搜尋欄改為單行。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-134-list-filter-search.md |
| plugin manifest `optionalDependencies` | Claude Code 2.1.331 changelog：`optionalDependencies` 加入 plugin manifests——列出的外掛隨列出它的外掛一併安裝，且可各自停用或解除安裝。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-135-plugin-optional-dependencies.md |
| `plugin validate` `Runs` 清單 | Claude Code 2.1.333 changelog：`claude plugin validate` 新增 `Runs` 清單，列出外掛／市集自己的檔案點名的 commands 與 servers。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-136-plugin-validate-runs-list.md |
| Hook `onFailure: "block"`（command/HTTP hooks、Agent SDK callbacks、mcp_tool hooks） | Claude Code 2.1.295／2.1.317／2.1.328 changelog：command 與 HTTP hooks 在 hook 無法啟動、逾時或以預期外退出碼結束時，`onFailure: "block"` 阻擋動作；Agent SDK hook callbacks 支援同一語義；`mcp_tool` hooks 支援同一語義。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-137-hook-onfailure-block.md |
| `/plugin` Built-in 分頁 | Claude Code 2.1.333 changelog：`/plugin` 新增 `Built-in` 分頁，列出內建 plugins（依群組、純名稱），並標示被組織設定鎖定為 on／off 的項目。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-138-plugin-builtin-tab.md |
| plugin manifest 壞欄位忽略提示 | Claude Code 2.1.326 changelog：`plugin.json` 有 malformed 欄位（如 `author`、`homepage`）被忽略時，`/plugin` 與 `claude plugin list` 顯示提示。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-139-plugin-manifest-field-note.md |
| 跨會話訊息（SendMessage／ListAgents） | Claude Code 2.1.224 起跨會話訊息（SendMessage／ListAgents，macOS／Linux；跨機器「on any of your machines」）；2.1.224 `crossSessionInbound`／`dialogExpiry` 設定；2.1.232 `/config`「Dialog expiry」「Messages from your other sessions」列；2.1.236 `notify_when_idle` 閒置通知；2.1.248 Bedrock／Vertex／Foundry 與 telemetry 關閉時同機傳訊；2.1.283 fullscreen 點擊展開截斷訊息；2.1.328 權限跳過會話之雲端 held-drop 警告；2.1.332/2.1.333 held 訊息「Always deliver」與逾時未答覆通知。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M3 | REQ-140-cross-session-messaging.md |
| Model 切換 hooks（PreModelSwitch／PostModelSwitch） | Claude Code 2.1.251 changelog：新增 `PreModelSwitch` 與 `PostModelSwitch` hook events（block／confirm／annotate 模型切換）；SessionStart resume hooks 現在收到 session staleness 與 estimated re-cache cost。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M3 | REQ-141-model-switch-hooks.md |
| `SendFeedback` 工具（回饋草稿） | Claude Code 2.1.247 changelog：新增 `SendFeedback` 工具——會話中出問題時 Claude 可起草回饋報告，供使用者在 `/feedback` 檢閱後送出；可用 `feedbackDrafts` 設定關閉。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M2 | REQ-142-sendfeedback-tool.md |
| Skill 背景執行（Run in background）與 `background: false` frontmatter | Claude Code 2.1.337 changelog：Desktop／cloud／Remote Control 中執行中的 skill 可「Run in background」（third-party provider 除外；`background: false` frontmatter 使該 skill 留在對話中）。【來源: https://code.claude.com/docs/en/changelog】 | 未實作 | M3 | REQ-143-skill-background-run.md |
| 權限模型對齊（`--print` auto-approve 語意、模式×allow/deny/ask 矩陣、settings 解析失敗 fail-closed、Bash 沙盒評估、`--permission-prompts` 對應表） | BOOT-PROBE 3c27af4 新・安全 #1／#2、新・相容 #3：`--print` 無權限閘門、Bash 無沙盒邊界、settings 解析失敗整檔略過使 hooks／權限規則靜默失效。對齊 Claude Code permissions／permission-modes／sandboxing 官方文件（2026-12-05 讀取）。【來源: probe-3c27af4.md、handoff/SA-153-154-sa.md】 | 未實作（BOOT-3 最小 deny 實作進行中） | M2 | REQ-153-permission-model.md |
| 互動模式渲染（角色標記、回答前後換行、預打 pty 輸入回放） | BOOT-PROBE 3c27af4 S2／新・UX #5：提示符出現前預打的輸入被 pty 緩衝後回顯錯亂（`> 7` 位置錯置）、無法區分模型回答與輸入回顯。【來源: probe-3c27af4.md、handoff/SA-153-154-sa.md】 | 部分（BOOT-1 pty 可進入互動；BOOT-2 `--print` 已驗收） | M2 | REQ-154-interactive-rendering.md |
| System prompt 快照與動態區段排除（`--system-prompt-snapshot`、`--exclude-dynamic-system-prompt-sections`） | Claude Code v2.1.257+ `--system-prompt-snapshot on\|off`（會話首次請求記錄 system prompt，resume 沿用，compact 後重建；bare 預設 off）；`--exclude-dynamic-system-prompt-sections`（cwd／env／git status／memory paths 等每機段落移入首則 user message，提升跨使用者 prompt-cache 前綴重用；僅預設 system prompt 適用）。【來源: claude --help v2.1.337；https://code.claude.com/docs/en/cli-reference（2026-12-05 讀取）】 | 未實作 | M3 | REQ-155-system-prompt-snapshot.md |
| Prompt caching（`cache_control` breakpoints、TTL 兩桶、停用開關、cache 用量回報） | Claude Code 自動於 system prompt／tools／對話前綴放置 breakpoint；main 桶 subscription 內預設 1h、其餘 5m；TTL 設定（`promptCacheTtl`／`subagentPromptCacheTtl`、`CLAUDE_CODE_PROMPT_CACHE_TTL`／`CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`、`FORCE_PROMPT_CACHING_5M`、`ENABLE_PROMPT_CACHING_1H`）、`DISABLE_PROMPT_CACHING*` 停用；gateway 400 容錯（marker 移至最後 user message）；`/usage` Prompt cache 行與 statusline `prompt_cache.*`；`--output-format json` 的 `usage.cache_creation.ephemeral_5m/1h_input_tokens`。【來源: https://code.claude.com/docs/en/prompt-caching.md（2026-12-05 讀取）】 | 未實作（crates 內無 cache_control 命中） | M3 | REQ-156-prompt-caching.md |
| Advisor tool（`/advisor` 命令、`advisorModel` 設定、`--advisor` 旗標；較強模型於決策點審視對話） | Claude Code advisor（experimental；Anthropic API／Claude Platform on AWS／Claude Models on Google Cloud（Anthropic managed）v2.1.300+；`CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` 停用；`advisorModel` 使用者設定；`--advisor` 不進 `--help`；配對表 Haiku 4.5→Fable/Opus/Sonnet/Haiku 5.5 … Fable 5.2→Fable 5.2；advisor ≥ 主模型；subagent 繼承；API 拒絕時去 advisor 重送一次；toggle 不使 prompt cache 失效；`/usage` 計入 advisor token）。【來源: https://code.claude.com/docs/en/advisor.md（2026-12-05 讀取）】 | 未實作 | M3 | REQ-157-advisor-tool.md |
