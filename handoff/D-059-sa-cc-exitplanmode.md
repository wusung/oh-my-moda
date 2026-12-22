# D-059 附帶觀察：CC 2.1.353 `-p` 下 EnterPlanMode／ExitPlanMode 黑箱實測（sa → PM）

日期：2026-12-20。來源：PM 派工（qa D-059 rc.10 附帶觀察）。

## 結論
CC 2.1.353 在 `-p` 下**根本不提供 EnterPlanMode／ExitPlanMode 工具**：
- 送給模型的工具清單沒有這兩個工具。
- 模型硬呼叫時，tool_result 為 `is_error: true`，內容如下：
  - `<tool_use_error>Error: No such tool available: EnterPlanMode. EnterPlanMode is disabled for this session, in subagents as well as here.</tool_use_error>`
  - `<tool_use_error>Error: No such tool available: ExitPlanMode. ExitPlanMode is disabled for this session, in subagents as well as here.</tool_use_error>`
- 因此 `-p` 下：
  - 模型無法自行進入 plan mode，`permission_mode` 維持啟動值；
  - 以 `--permission-mode plan` 啟動時也無法自行退出，`permission_mode` 一直是 `plan`，計畫也不會被核准。

和 ommd 的差異：ommd 在 `-p` 下會提供這兩個工具。CC 是直接不提供，不是回「User chose to keep planning…」。

## 環境
- 本機假 Anthropic Messages API：主模型依序呼叫 EnterPlanMode → ExitPlanMode（`plan: "# Plan\n1. write probe"`）→ Bash 探針 → 文字 DONE。
- 以 `--permission-mode plan` 啟動的情境省略 EnterPlanMode。
- 隔離的 `CLAUDE_CONFIG_DIR`、假金鑰。
- 專案設定加一個 PreToolUse command hook，記錄每次工具呼叫時的 `permission_mode`。
- 指令：`claude -p "plan then do" --output-format stream-json --verbose <旗標> < /dev/null`。
- 證據放在 `/tmp/cc059/out/<情境>/`（api.jsonl 記錄每次送給模型的工具清單、stdout.json、hook.jsonl），暫存、未進 repo。

## 結果

| 情境（旗標） | 工具清單有 Enter/ExitPlanMode | EnterPlanMode tool_result | ExitPlanMode tool_result | Bash 探針時的 permission_mode | 探針結果 |
|---|---|---|---|---|---|
| `--permission-mode default` | 無 | disabled 錯誤 | disabled 錯誤 | `default` | 需核准、被拒（路徑在工作目錄外） |
| `--permission-mode manual` | 無 | 同上 | 同上 | `default` | 同上 |
| `--permission-mode acceptEdits` | 無 | 同上 | 同上 | `acceptEdits` | 同上 |
| `--permission-mode bypassPermissions` | 無 | 同上 | 同上 | `bypassPermissions` | 執行 |
| `--permission-mode auto` | 無 | 同上 | 同上 | `auto` | 被拒（Auto mode is unavailable…；result `is_error: true`，exit 1） |
| `--permission-mode dontAsk` | 無 | 同上 | 同上 | `dontAsk` | 被拒（don't ask mode） |
| `--permission-prompts none` | 無 | 同上 | 同上 | `default` | 自動拒絕（no approval surface） |
| `--permission-mode plan`（只呼叫 ExitPlanMode） | 無 | — | disabled 錯誤 | `plan`（未退出） | 被拒（Auto mode is unavailable…；exit 1） |

### 對照組

| 情境 | 結果 |
|---|---|
| `ENABLE_TOOL_SEARCH=false`（排除 deferred 工具載入的影響） | 相同 |
| SDK host 模式：`--input-format stream-json` | 相同 |
| 明確指定 `--tools "Bash,EnterPlanMode,ExitPlanMode"` | 相同 |

- 送給模型的工具清單只有 `Bash`，EnterPlanMode／ExitPlanMode 仍被拒。
- 這兩個工具在 `-p` 是硬性停用，不是設定造成。

### 補充
- CC 2.1.353 的 `--permission-prompts` 只有 `host`／`none` 兩個選項，沒有 `auto`。ommd 的 `--permission-prompts auto` 在 CC 沒有對應值，建議 PM 另行確認。
- 官方 permission-modes 文件（2026-12-20 擷取）寫「Plan mode keeps its blocks wherever Claude Code runs without an interactive terminal, including non-interactive runs with `-p`」，沒有提到 Enter／ExitPlanMode 工具。
- 核准計畫只寫了互動式選單：Yes, and use auto mode／Yes, manually approve edits／No, keep planning。
