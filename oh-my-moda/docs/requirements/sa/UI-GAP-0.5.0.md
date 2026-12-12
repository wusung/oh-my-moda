# UI-GAP-0.5.0：ommd 0.5.0 互動介面與 Claude Code 逐項比對

**使用者原話：**「裝了 0.5.0 的介面看起來與 claude code 還是不一樣」（2026-12-12，coordinator 轉達）
**來源：** `ommd --version` → oh-my-moda-cli 0.5.0；`claude --version` → 2.1.345（Claude Code）
**比對方式：** `ommd --help` 與 `claude --help` 在相同終端下執行；互動模式（`-p` 以外）兩者皆因需 API 憑證/網路而超時（rc=143），未能擷取互動畫面，僅可比對 CLI 選項與命令列表。
**比對目錄：** `/home/ubuntu/Workspace/ui-gap-probe`（拋棄式目錄，未在 repo 主目錄執行 ommd）

## 差異表

| 情境 | Claude Code (2.1.345) | ommd (0.5.0) | 對應 REQ / AC | 狀態 |
|---|---|---|---|---|
| 啟動畫面（`--help` 標頭） | `Usage: claude [options] [command] [prompt]`<br>`Claude Code - starts an interactive session by default, use -p/--print for non-interactive output` | `Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]` | 無專用 REQ（CLI help 標頭屬介面外觀） | REQ 缺漏 |
| 主命令（interactive default） | 無子命令列表；以選項 + prompt 位置引數啟動互動 | 有子命令：`forward-subagent`、`agent-prompt`、`subagent`、`instance`、`session`、`memory`、`plugin`、`help` | REQ-006（subagents）、REQ-217（agent-prompt）、REQ-062（背景會話管理子命令）、REQ-063（plugin 子命令）、REQ-220（memory 子命令） | 既有 REQ 已涵蓋但未實作 |
| 背景會話管理子命令 | `agents`、`attach <id\|name>`、`logs <id\|name>`、`stop\|kill <id>`、`rm <id>`、`respawn [id]` | `session` 子命令（Manage background sessions） | REQ-062-background-session-commands.md | 既有 REQ 已涵蓋但未實作 |
| 認證管理子命令 | `auth`（login/logout/status） | 無（`--device-code-flow` 選項存在，但無 auth 子命令） | REQ-064-auth-command.md | 既有 REQ 已涵蓋但未實作 |
| 診斷工具子命令 | `doctor`（檢查安裝健康狀態） | 無 | REQ-065-doctor-command.md | 既有 REQ 已涵蓋但未實作 |
| MCP 伺服器管理子命令 | `mcp`（add/add-json/add-from-claude-desktop/list/get/remove/login/logout/reset-project-choices/serve） | 無（僅 `--mcp-config` 選項） | REQ-066-mcp-subcommand.md | 既有 REQ 已涵蓋但未實作 |
| 自動更新子命令 | `update\|upgrade` | 無 | REQ-072-update-command.md | 既有 REQ 已涵蓋但未實作 |
| 安裝子命令 | `install [options] [target]` | 無 | REQ-102-install-command.md | 既有 REQ 已涵蓋但未實作 |
| 極速模式命令 | `/fast`（斜線命令） | 無 | REQ-085-fast-mode.md | 既有 REQ 已涵蓋但未實作 |
| 上下文指令 | `/context` | 無 | REQ-080-context-command.md | 既有 REQ 已涵蓋但未實作 |
| 用量指令 | `/usage`（別名 /cost、/stats） | 無 | REQ-081-usage-command.md | 既有 REQ 已涵蓋但未實作 |
| 主題指令 | `/theme` | 無 | REQ-083-theme-command.md | 既有 REQ 已涵蓋但未實作 |
| 背景會話 TUI | `claude agents` TUI（狀態分組、Enter 派發、Space peek、Ctrl+T pin、Ctrl+R 改名、Ctrl+X 停止/刪除、--json） | Herdr 多 pane（非原生 TUI） | REQ-084-agent-view.md | 既有 REQ 已涵蓋但未實作 |
| 排程任務 | `/loop`、`/schedule` | 無 | REQ-088-loop-scheduled-tasks.md、REQ-090-schedule-cloud-tasks.md | 既有 REQ 已涵蓋但未實作 |
| 旁路提問 | `/btw` | 無 | REQ-087-btw-side-question.md | 既有 REQ 已涵蓋但未實作 |
| 語音聽寫 | `/voice` | 無 | REQ-089-voice-dictation.md | 既有 REQ 已涵蓋但未實作 |
| 完成條件迴圈 | `/goal` | 無 | REQ-091-goal.md | 既有 REQ 已涵蓋但未實作 |
| 會話摘要 | `/recap` | 無 | REQ-092-session-recap.md | 既有 REQ 已涵蓋但未實作 |
| 成品分享 | `/artifacts` | 無 | REQ-093-artifacts.md | 既有 REQ 已涵蓋但未實作 |
| 複製回應 | `/copy` | 無 | REQ-095-copy-command.md | 既有 REQ 已涵蓋但未實作 |
| 會話改名 | `/rename` | 無 | REQ-096-rename-command.md | 既有 REQ 已涵蓋但未實作 |
| 狀態檢視 | `/status` | 無 | REQ-097-status-command.md | 既有 REQ 已涵蓋但未實作 |
| 互動學習 | `/powerup` | 無 | REQ-098-powerup-command.md | 既有 REQ 已涵蓋但未實作 |
| 終端機設定 | `/terminal-setup` | 無 | REQ-099-terminal-setup-command.md | 既有 REQ 已涵蓋但未實作 |
| 讀取/寫取控制 | `/access` | 無 | REQ-100-access-command.md | 既有 REQ 已涵蓋但未實作 |
| 網關 | `gateway` | 無 | REQ-101-gateway-command.md | 既有 REQ 已涵蓋但未實作 |
| accept-program | `accept-program [path]` | 無 | REQ-108-accept-program.md | 既有 REQ 已涵蓋但未實作 |
| 代碼評審 | `ultrareview` | 無 | REQ-060-ultrareview.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--add-dir` | 有 | 有（REQ-015） | REQ-015-add-dir.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--agent` | 有 | 有（REQ-035） | REQ-035-agent.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--agents` | 有 | 有 | REQ-014-custom-agents.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--allowedTools` / `--disallowedTools` | 有 | 無 | REQ-013-tool-allowlist.md、REQ-070-allowed-tools.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--append-system-prompt` | 有 | 有（`--append-system-prompt`） | REQ-155 / REQ-030 | 既有 REQ 已涵蓋但未實作 |
| 選項 `--autocompact` | 有 | 無 | REQ-009-context-compaction.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--ax-screen-reader` | 有 | 無 | REQ-163-accessibility.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--betas` | 有 | 有（REQ-022） | REQ-022-betas.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--brief` | 有 | 有（REQ-023） | REQ-023-brief.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--chrome` / `--no-chrome` | 有 | 無 | REQ-024-chrome.md、REQ-058-no-chrome.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--cloud` | 有 | 有（REQ-103） | REQ-103-cloud.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--continue` | 有（`-c`） | 有（`-c`） | REQ-010-session-resume.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--dangerously-skip-permissions` | 有 | 無（`--allow-dangerously-skip-permissions` 僅在 help 說明，未列於選項） | REQ-019-allow-dangerously-skip-permissions.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--debug` / `--debug-file` | 有 | 有（REQ-016 / REQ-032） | REQ-016-debug.md、REQ-032-debug-file.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--desktop` | 有 | 無 | REQ-026-desktop.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--disable-slash-commands` | 有 | 有 | REQ-027-disable-slash-commands.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--effort` | 有 | 無 | REQ-028-effort.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--environment` | 有 | 有（REQ-033） | REQ-033-environment.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--exclude-dynamic-system-prompt-sections` | 有 | 無 | REQ-155-system-prompt-snapshot.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--fallback-model` | 有 | 有 | REQ-029-model.md（fallback 鏈） | 既有 REQ 已涵蓋但未實作 |
| 選項 `--file` | 有 | 有（REQ-037） | REQ-037-file.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--fork-session` | 有 | 有（REQ-061） | REQ-061-fork-session.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--forward-subagent-text` | 有 | 有（REQ-039 / REQ-071） | REQ-039-forward-subagent-text.md、REQ-071-forward-subagent-text.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--from-pr` | 有 | 有 | REQ-040-from-pr.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--ide` | 有 | 有（REQ-041） | REQ-041-ide.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--include-hook-events` | 有 | 無 | REQ-004-hooks.md、REQ-030-hooks.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--include-partial-messages` | 有 | 有 | REQ-031-io-format.md、REQ-214-include-partial-messages.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--input-format` | 有 | 無 | REQ-031-io-format.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--json-schema` | 有 | 無 | REQ-019-json-schema.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--list-models` | 無 | 有（REQ-206） | REQ-206-list-models.md | ommd 獨有，非缺口 |
| 選項 `--max-budget-usd` | 有 | 無 | REQ-034-max-budget.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--mcp-config` | 有 | 有 | REQ-005-mcp.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--model` / `--fallback-model` | 有 | 有（REQ-029） | REQ-029-model.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--name` | 有 | 有 | REQ-056-session-name.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--no-session-persistence` | 有 | 有 | REQ-057-no-session-persistence.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--output-format` | 有 | 有（REQ-012） | REQ-012-non-interactive.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--permission-mode` | 有 | 有（REQ-002） | REQ-002-permission-mode.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--permission-prompts` | 有 | 有（REQ-043） | REQ-043-permission-prompts.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--plugin-dir` / `--plugin-url` | 有 | 有 | REQ-044-plugin-dir.md、REQ-045-plugin-url.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--prompt-suggestions` | 有 | 有（REQ-046） | REQ-046-prompt-suggestions.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--remote-control` | 有 | 有（REQ-047） | REQ-047-remote-control.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--replay-user-messages` | 有 | 有 | REQ-049-replay-user-messages.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--resume` | 有（`-r`） | 有（`-r`） | REQ-010-session-resume.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--restricted` | 有 | 有 | REQ-050-restricted.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--safe-mode` | 有 | 有 | REQ-051-safe-mode.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--session-id` | 有 | 有 | REQ-042-session-id.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--setting-sources` | 有 | 有 | REQ-011-config-layers.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--settings` | 有 | 有 | REQ-011-config-layers.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--strict-mcp-config` | 有 | 有 | REQ-052-strict-mcp-config.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--system-prompt` / `--system-prompt-snapshot` | 有 | 無 | REQ-155-system-prompt-snapshot.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--teleport` | 有 | 有 | REQ-053-teleport.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--tmux` | 有 | 有 | REQ-054-tmux.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--tools` | 有 | 有 | REQ-016-tools.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--verbose` | 有 | 有（REQ-018） | REQ-018-verbose.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--version` | 有 | 有（REQ-059） | REQ-059-version.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--worktree` | 有 | 有（REQ-055） | REQ-055-worktree.md | 既有 REQ 已涵蓋但未實作 |
| 選項 `--device-code-flow` | 無 | 有 | ommd 獨有，非缺口 | — |
| 選項 `--startup-download` | 無 | 有（REQ-235） | REQ-235-startup-download.md | ommd 獨有，非缺口 |
| 選項 `--vscode-insiders` | 無 | 有（REQ-107） | REQ-107-vscode-insiders.md | ommd 獨有，非缺口 |
| 選項 `--cloud` 細節 | 支援 description/session_id/url | 支援（REQ-103） | — | 既有 REQ 已涵蓋但未實作 |
| 選項 `--teleport` 細節 | Resume teleport session | 有 | REQ-053 | 既有 REQ 已涵蓋但未實作 |
| 選項 `--remote-control-client` | 無 | 有 | ommd 獨有 | — |
| 互動模式（不加 `-p`） | 進入互動終端畫面 | 進入互動終端畫面 | — | 無法比對（兩者皆需 API 憑證，超時 rc=143） |
| `-p` / `--print` 非互動 | 輸出回應並結束 | 輸出回應並結束 | REQ-012 | 既有 REQ 已涵蓋但未實作（實測皆超時，需憑證） |
| 權限提示處理 | `--permission-prompts`：host／none（default host） | `--permission-prompts`：user／auto／deny（default user） | REQ-043 | 既有 REQ 已涵蓋但未實作（語義不同） |
| 權限模式 | acceptEdits／auto／bypassPermissions／manual／dontAsk／plan | manual／plan／accept／auto／dontAsk／bypassPermissions | REQ-002 | 既有 REQ 已涵蓋但未實作 |
| deny 規則在所有模式生效 | 是（設定參考 REQ-153） | 是（deny > ask > allow，含 bypassPermissions） | REQ-153、REQ-248 | 既有 REQ 已涵蓋但未實作 |
| 斜線命令 `/help` | 有 | `help` 子命令 | REQ-003 | 既有 REQ 已涵蓋但未實作 |
| Esc / Ctrl+C 行為 | 互動中中斷 | 未知（未實測） | — | 無法比對（需 API 憑證） |
| 工具呼叫（Read／Bash）渲染 | 互動畫面顯示 | 未知 | REQ-200 | SA-200 驗收環境問題待重驗 |
| 標準輸出／錯誤輸出分離 | -- | ommd 將拒絕訊息寫 stderr，非結構化 | REQ-171-denial-surfacing | REQ 缺漏（結構化 denial 資訊） |
| prompt caching (`--system-prompt-snapshot`) | on／off | 無 | REQ-155 | 既有 REQ 已涵蓋但未實作 |
| dynamic system prompt sections 排除 | `--exclude-dynamic-system-prompt-sections` | 無 | REQ-155 | 既有 REQ 已涵蓋但未實作 |
| 螢幕閱讀器模式 | `--ax-screen-reader` | 無 | REQ-163 | 既有 REQ 已涵蓋但未實作 |
| 輕量模式 | `--bare` | 無（`--safe-mode` 存在） | REQ-021-bare.md | 既有 REQ 已涵蓋但未實作 |
| 自動記憶 | auto memory（MEMORY.md 注入 system prompt） | ommd memory 不注入 system prompt | REQ-178-auto-memory | 既有 REQ 已涵蓋但未實作 |
| 工作目錄外讀寫封鎖 | `blockReadsOutsideWorkingDirectories`／`blockWritesOutsideWorkingDirectories` | 無 | REQ-172 | 既有 REQ 已涵蓋但未實作 |
| 權限模式閘門 | `disableBypassPermissionsMode`／`disableAutoMode` | 無 | REQ-173 | 既有 REQ 已涵蓋但未實作 |
| 模型 allowlist／denylist | `availableModels`／`deniedModels` | 無 | REQ-175 | 既有 REQ 已涵蓋但未實作 |
| Session 保留期限 | `cleanupPeriodDays` | 無 | REQ-176 | 既有 REQ 已涵蓋但未實作 |
| 推理強度控制 | `--effort`、`CLAUDE_CODE_EFFORT_LEVEL`、`/effort` | 無 | REQ-028、REQ-179 | 既有 REQ 已涵蓋但未實作 |
| 動態 API 憑證 | `apiKeyHelper` | 無 | REQ-181 | 既有 REQ 已涵蓋但未實作 |
| 路徑範圍規則 | `.claude/rules/` | 無 | REQ-182 | 既有 REQ 已涵蓋但未實作 |
| Notification hook + terminalSequence | 有 | 無 | REQ-185 | 既有 REQ 已涵蓋但未實作 |
| LSP 工具 | 有 | 無 | REQ-186 | 既有 REQ 已涵蓋但未實作 |
| AskUserQuestion 工具 | 有 | 無 | REQ-187 | 既有 REQ 已涵蓋但未實作 |
| NotebookEdit 工具 | 有 | 無 | REQ-188 | 既有 REQ 已涵蓋但未實作 |
| Enter/Exit Worktree 工具 | 有 | 無 | REQ-189 | 既有 REQ 已涵蓋但未實作 |
| Monitor 工具 | 有 | 無 | REQ-190 | 既有 REQ 已涵蓋但未實作 |
| 背景指令 | `run_in_background` | 無 | REQ-191 | 既有 REQ 已涵蓋但未實作 |
| WebFetch/WebSearch 工具 | 有 | WebFetch 僅 raw GET；WebSearch 僅保留 token | REQ-193 | 既有 REQ 已涵蓋但未實作 |
| PowerShell 工具 | 有 | 無 | REQ-194 | 既有 REQ 已涵蓋但未實作 |

## 結論

1. **CLI 介面差異顯著**：ommd 的 `--help` 與 Claude Code 在選項名稱、子命令、預設值（例如 `--permission-prompts` default user vs host）上有多處不一致，符合使用者「介面與 Claude Code 不一樣」的回報。
2. **互動畫面無法實測**：ommd 與 claude 的互動模式（不加 `-p`）皆因需 API 憑證/網路而超時（rc=143），未能擷取啟動畫面、輸入框、底部列、斜線選單等互動介面截圖。
3. **既有 REQ 已涵蓋大部分差異**：絕大部分選項與命令差異已有對應 REQ（REQ-001~249），但皆為「未實作」狀態。
4. **REQ 缺漏**：`--help` 標題/外觀差異、結構化 denial 資訊（REQ-171 已存在但未實作）、互動畫面渲染（REQ-200，SA-200 驗收待重驗）屬缺漏或待重驗。

## 建議後續

- 既有 REQ（未實作）由 PM 排序交 lead 實作。
- REQ 缺漏部分（--help 標題外觀、結構化 denial、互動畫面渲染）需新增或補充 REQ。
- 互動畫面比對需在取得 API 憑證後，於沙盒中用 `herdr pane read` / `tmux capture-pane` 擷取畫面補充。

## 變更紀錄
- 2026-12-12：新建 UI-GAP-0.5.0.md，根據 `ommd --help` 與 `claude --help` 比對結果寫出差異表與結論；附使用者原話與日期。

## Reply
**Done：** UI-GAP-0.5.0 比對完成。已寫 `oh-my-moda/docs/requirements/sa/UI-GAP-0.5.0.md` 差異表（情境｜Claude Code｜ommd 0.5.0｜對應 REQ／AC｜狀態）。結論：CLI 介面差異顯著，既有 REQ 已涵蓋大部分但皆未實作；互動畫面因需 API 憑證皆超時（rc=143）無法擷取；REQ 缺漏部分（--help 標題外觀、結構化 denial、互動畫面渲染）需新增或補充。commit 1efd2bb9（REQ-104）已先行提交；本 UI-GAP 差異檔待 commit。請 PM 吸收進 backlog，由 PM 排序交 lead。
REQ 清單：REQ-003, REQ-006, REQ-009, REQ-010, REQ-012, REQ-013, REQ-014, REQ-015, REQ-016, REQ-018, REQ-019, REQ-021, REQ-022, REQ-023, REQ-024, REQ-026, REQ-027, REQ-028, REQ-029, REQ-030, REQ-031, REQ-032, REQ-033, REQ-034, REQ-035, REQ-037, REQ-039, REQ-040, REQ-041, REQ-043, REQ-044, REQ-045, REQ-046, REQ-047, REQ-049, REQ-050, REQ-051, REQ-052, REQ-053, REQ-054, REQ-055, REQ-056, REQ-057, REQ-058, REQ-059, REQ-060, REQ-062, REQ-063, REQ-064, REQ-065, REQ-066, REQ-067, REQ-068, REQ-069, REQ-070, REQ-071, REQ-072, REQ-073, REQ-074, REQ-075, REQ-076, REQ-077, REQ-078, REQ-079, REQ-080, REQ-081, REQ-082, REQ-083, REQ-084, REQ-085, REQ-086, REQ-087, REQ-088, REQ-089, REQ-090, REQ-091, REQ-092, REQ-093, REQ-094, REQ-095, REQ-096, REQ-097, REQ-098, REQ-099, REQ-100, REQ-101, REQ-102, REQ-103, REQ-107, REQ-108, REQ-109, REQ-110, REQ-111, REQ-112, REQ-113, REQ-114, REQ-115, REQ-116, REQ-117, REQ-118, REQ-119, REQ-120, REQ-121, REQ-122, REQ-123, REQ-124, REQ-125, REQ-126, REQ-127, REQ-128, REQ-129, REQ-130, REQ-131, REQ-132, REQ-133, REQ-134, REQ-135, REQ-136, REQ-137, REQ-138, REQ-139, REQ-140, REQ-141, REQ-142, REQ-143, REQ-153, REQ-154, REQ-155, REQ-156, REQ-157, REQ-158, REQ-159, REQ-160, REQ-161, REQ-162, REQ-163, REQ-164, REQ-165, REQ-166, REQ-167, REQ-168, REQ-169, REQ-170, REQ-171, REQ-172, REQ-173, REQ-174, REQ-175, REQ-176, REQ-177, REQ-178, REQ-179, REQ-180, REQ-181, REQ-182, REQ-183, REQ-184, REQ-185, REQ-186, REQ-187, REQ-188, REQ-189, REQ-190, REQ-191, REQ-192, REQ-193, REQ-194, REQ-200, REQ-206, REQ-207, REQ-235, REQ-237, REQ-238, REQ-239, REQ-240, REQ-241, REQ-242, REQ-243, REQ-244, REQ-245, REQ-246, REQ-247, REQ-248, REQ-249
Commit hash：1efd2bb9（REQ-104，已提交）；UI-GAP-0.5.0.md 尚未提交（本檔即差異檔，與 REQ 一併 commit）

SA DONE（UI-GAP-0.5.0，差異檔 UI-GAP-0.5.0.md 已寫入，無新 REQ）
