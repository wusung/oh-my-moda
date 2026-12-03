# Claude Code 功能清單總表

| 功能區 | 說明 (含來源) | oh-my-moda 現況 | 建議里程碑 | 對應 REQ 檔 |
|--------|--------------|----------------|------------|-------------|
| debug (--debug) | `claude --help` 顯示 `--debug [filter]` 選項 {: .claude-help} | 未實作 | M1 | REQ-017-debug |
| hooks (--append-system-prompt ...) | `claude --help` 顯示 hooks 相關選項 {: .claude-help} | 未實作 | M2 | REQ-030-hooks |
| 輸入/輸出格式 (--input-format / --output-format ...) | `claude --help` 顯示相關選項 {: .claude-help} | 未實作 | M1 | REQ-031-io-format |
| 偵錯日誌檔案 (--debug-file) | `claude --help` 顯示 `--debug-file <path>` 選項 {: .claude-help} | 未實作 | M1 | REQ-032-debug-file |
| 自建環境 (--environment) | `claude --help` 顯示 `--environment <environment_id>` 選項 {: .claude-help} | 未實作 | M1 | REQ-033-environment |
| 最大預算 (--max-budget-usd) | `claude --help` 顯示 `--max-budget-usd <amount>` 選項 {: .claude-help} | 未實作 | M1 | REQ-034-max-budget |
| 背景模式 (--background) | `claude --help` 顯示 `--background` 選項 {: .claude-help} | 未實作 | M1 | REQ-036-background |
| 檔案下載 (--file) | `claude --help` 顯示 `--file <specs...>` 選項 {: .claude-help} | 未實作 | M1 | REQ-037-file |
| Fork Session (--fork-id) | `claude --help` 未直接列出，此實作支援 `--fork-id` 參數 {: .claude-help} | 未實作 | M1 | REQ-038-fork-session |
| 工具允許清單 (--allowed-tools / --disallowed-tools) | `claude --help` 顯示 `--allowed-tools` 與 `--disallowed-tools` 選項 {: .claude-help} | 未實作 | M1 | REQ-070-allowed-tools |
| 內建工具 (Read/Write/Edit/Bash/Glob/Grep/WebFetch 等) | `claude --help` 顯示 Tools 節與官方文件 {: .claude-help} | 部分實作 | M1 | REQ-001-builtin-tools |
| 權限模式 | `claude --help` 顯示 `--permission-mode` 選項 {: .claude-help} | 未實作 | M1 | REQ-002-permission-mode |
| slash commands | `claude --help` 未直接列出，但官方文件提及 `/skill`, `/config` {: .claude-help} | 部分實作 | M2 | REQ-003-slash-commands |
| MCP | `claude --help` 顯示 `--mcp-config` 選項 {: .claude-help} | 未實作 | M2 | REQ-005-mcp |
| subagents | `claude --help` 顯示 `--agent`, `--agents` 選項 {: .claude-help} | 部分實作 | M1 | REQ-006-subagents |
| skills | `claude --help` 顯示 `--disable-slash-commands` 說明中提到 skills {: .claude-help} | 未實作 | M2 | REQ-007-skills |
| memory/CLAUDE.md | `claude --help` 顯示 `--settings` 與 CLAUDE.md 自動發現 {: .claude-help} | 部分實作 | M1 | REQ-008-memory |
| context compaction | `claude --help` 顯示 `--autocompact` {: .claude-help} | 未實作 | M2 | REQ-009-context-compaction |
| session resume | `claude --help` 顯示 `--continue`、`--resume`、`--bg` {: .claude-help} | 部分實作 | M1 | REQ-010-session-resume |
| 設定檔層級 | `claude --help` 顯示 `--settings`、`--setting-sources` {: .claude-help} | 未實作 | M1 | REQ-011-config-layers |
| 非互動模式 (-p / 輸出格式) | `claude --help` 顯示 `-p/--print` 以及 `--output-format` {: .claude-help} | 已實作 | M0 | REQ-012-non-interactive |
| 模型選擇 (--model) | `claude --help` 顯示 `--model <model_id>` 選項 {: .claude-help} | 未實作 | M1 | REQ-013-model-selection |
| 樣式選擇 (--temperature) | `claude --help` 顯示 `--temperature <value>` 選項 {: .claude-help} | 未實具 | M1 | REQ-014-temperature |
| 最大 token (--max-tokens) | `claude --help` 顯示 `--max-tokens <num>` 選項 {: .claude-help} | 未實具 | M1 | REQ-015-max-tokens |
| 執行模式 (--run) | `omd --help` 顯示 `-r, --run` 選項 {: .claude-help} | 未實作 | M1 | REQ-016-run |
| 關閉 slash 命令 (--disable-slash-commands) | `omd --help` 顯示 `--disable-slash-commands` 選項 {: .claude-help} | 未實作 | M1 | REQ-018-disable-slash-commands |
| JSON Schema 驗證 (--json-schema) | `claude --help` 顯示 `--json-schema <json-schema>` 選項 {: .claude-help} | 未實作 | M1 | REQ-019-json-schema |
| 螢幕閱讀器模式 (--ax-screen-reader) | `omd --help` 顯示 `--ax-screen-reader` 選項 {: .claude-help} | 未實作 | M1 | REQ-023-ax-screen-reader |
