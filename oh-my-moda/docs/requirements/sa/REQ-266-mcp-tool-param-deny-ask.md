# REQ-266：MCP 工具參數級 deny/ask 規則

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增設定檔支援對單一 MCP 工具參數的 deny 與 ask 規則，例如 `mcp__github__create_pull_request(repo:acme*)`，允許更細緻的 MCP 工具呼叫權限控管。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added support in settings files for deny and ask rules on one parameter of an MCP tool, such as `mcp__github__create_pull_request(repo:acme*)`」【來源: https://code.claude.com/docs/en/changelog】

## CC 2.1.353 黑箱實測（2026-12-20，SA；PM 要求以實測定案官方文件與 changelog 的矛盾）

**結論：CC 2.1.353 不會略過設定檔中帶括號的 `mcp__` 規則。** 專案 `.claude/settings.json` 的 `permissions.deny` 放 `mcp__t__echo(text:secret*)` 會實際擋下符合參數的呼叫；互動啟動與 `claude doctor` 都不顯示無效設定提示。官方 permissions 文件「When Claude Code loads a settings file, it skips any `mcp__` rule that has parentheses」與實際行為不符，以 2.1.352 changelog 與實測為準；本 REQ 的 FR-266-01（設定檔支援）維持。`--disallowedTools` 同樣有效。

**環境**：`claude --version` → `2.1.353 (Claude Code)`。隔離 `CLAUDE_CONFIG_DIR=/tmp/cc266/cfg`、假 `ANTHROPIC_API_KEY`、`ANTHROPIC_BASE_URL` 指向本機假 Messages API（SSE，對含 `mcp__t__echo` 的請求固定回 tool_use `mcp__t__echo {"text":<TOOL_TEXT>}`，收到 tool_result 後回 `DONE`），`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`、`ENABLE_TOOL_SEARCH=false`（否則 MCP 工具 deferred、首個請求只有 `ToolSearch`）；專案已設 `hasTrustDialogAccepted`（否則 `-p` 印 `Ignoring 1 permissions.allow entry from .claude/settings.json: this workspace has not been trusted`）。stdio stub MCP server `t` 提供工具 `echo`，記錄收到的 JSON-RPC。
- `--mcp-config`：`{"mcpServers":{"t":{"command":"python3","args":["-I","/tmp/cc266/bin/mcp_srv.py"]}}}`
- 專案設定：`{"permissions":{"allow":["mcp__t__echo"],"deny":["mcp__t__echo(text:secret*)"]}}`
- 指令：`claude -p "call the echo tool" --mcp-config /tmp/cc266/mcp.json --output-format json [--disallowedTools '<rule>'] </dev/null`

| # | 情境 | stub 收到 tools/call | 送回模型的 tool_result | `-p` JSON |
|---|---|---|---|---|
| 1 | settings deny，`text=ok` | 1 次 | `{"content":[{"type":"text","text":"ECHOED:ok"}],"is_error":null}` | `{"subtype":"success","permission_denials":[]}`，exit 0 |
| 2 | settings deny，`text=secret1` | 0 次 | `{"content":"Permission to use mcp__t__echo with text:secret* has been denied.","is_error":true}` | `permission_denials:[{"tool_name":"mcp__t__echo","tool_input":{"text":"secret1"}}]`，exit 0 |
| 3 | 對照：無 deny，`text=secret1` | 1 次 | `ECHOED:secret1` | success |
| 4 | `--disallowedTools 'mcp__t__echo(text:secret*)'`（settings 只有 allow），`text=secret1` | 0 次 | `Permission to use mcp__t__echo with text:secret* has been denied.`，is_error true | exit 0 |
| 5 | 同 4，`text=ok` | 1 次 | `ECHOED:ok` | exit 0 |

無效設定提示：
- `claude doctor`（專案目錄，settings 含 MCP 參數規則）：輸出無 `Invalid settings` 段，全文不含 `mcp__`。
- 對照：settings deny 再加一條 `Bash(unclosed`，`claude doctor` 出現 `Invalid settings` 段：`- /tmp/cc266/proj/.claude/settings.json › permissions.deny: Invalid permission rule "Bash(unclosed" was skipped: Malformed Tool(content) rule…`，**未列** MCP 規則。
- 互動啟動（PTY，12 秒後擷取畫面）：只有 MCP 參數規則時直接進主畫面，無 `Settings Warning`；對照組顯示 `Settings Warning` 對話框，只列 `permissions.deny: Invalid permission rule "Bash(unclosed" was skipped`，不含 `mcp__t__echo`。

證據檔：`/tmp/cc266/out/{ok,secret,nodeny-secret,cli-secret,cli-ok}/`（api.jsonl、mcp.log、stdout.txt）、`/tmp/cc266/out/doctor*.txt`、`/tmp/cc266/out/int-{mcp,control}.txt`（暫存，未入庫）。

## 使用者故事
作為使用 MCP 工具的開發者，我希望能針對特定 MCP 工具的特定參數設定拒絕或詢問規則，以便更精確地控管哪些操作需要權限確認。

## 功能需求 (FR)
FR-266-01：系統必須支援設定檔中對單一 MCP 工具參數的 deny 與 ask 規則。
FR-266-02：規則格式必須支援 `mcp__<server>__<tool>(<param>:<pattern>)` 語法。
FR-266-03：符合規則的 MCP 工具呼叫必須被拒絕或提示使用者確認。

## 非功能需求 (NFR)
NFR-266-01：參數級規則不得影響現有整體 MCP 工具層級的 deny/ask 規則。
NFR-266-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-266-01：設定 `mcp__github__create_pull_request(repo:acme*)` 的 deny 規則後，符合條件的 MCP 工具呼叫被拒絕。
AC-266-02：設定 ask 規則後，符合條件的 MCP 工具呼叫提示使用者確認。

## 相依
- REQ-005 MCP（Model Context Protocol）
- REQ-153 權限規則（權限規則系統）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-005[REQ-005 MCP] --> REQ-266[REQ-266 MCP 工具參數級 deny/ask 規則]
    REQ-153[REQ-153 權限規則] --> REQ-266
```

## 開放問題（待裁決）
- OQ-1：ommd 權限規則系統是否支援參數層級 pattern matching，由 lead 裁決。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 MCP 工具參數級 deny/ask 規則需求。
- 2026-12-20：新增「CC 2.1.353 黑箱實測」節：設定檔中帶括號的 `mcp__` 參數級 deny 實際生效、無無效設定提示；官方 permissions 文件「略過」描述與實際行為不符。FR／AC 不變（PM 指示 REQ-266／SA-272 暫不改）。
