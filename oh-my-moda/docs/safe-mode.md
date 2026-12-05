# Safe Mode（`--safe-mode`）

REQ-051：以 `--safe-mode` 啟動，停用所有自定義配置，提供乾淨、已知狀態的實例，用於故障排除與一致性驗證（對應 Claude Code 行為）。

## 使用方式

```bash
ommd --safe-mode                 # 安全模式啟動（互動或非互動皆可）
ommd --safe-mode --version       # 正常顯示版本資訊
ommd --safe-mode --print "hello" # 正常輸出
```

啟動時 stderr 會印出指示訊息：

```
Safe mode: custom configuration (settings, keybindings, hooks, skills, plugins) is disabled; running with factory defaults.
```

## 安全模式下被禁用的項目

| 類別 | 被禁用的來源 | 安全模式行為 |
|------|--------------|--------------|
| 設置（含 model / permissions / context） | `OMMD_SETTINGS_FILE`、`./ommd.json`、`./ommd.yaml`、`./ommd.yml`、`./.claude/settings.json|yaml|yml`、`~/.claude/settings.json|yaml|yml` | 完全不讀取，回退至 `Settings::default()`（全新安裝預設值） |
| 快捷鍵（keybindings） | `~/.claude/settings.json` 等 settings 檔內 `keybindings` | 回退至空 keybindings |
| Hooks | settings 檔內 `hooks`（如 `tool-error` hook） | 不執行任何 hook |
| Skills 自動載入 | settings 檔內 `skills.paths` / `skills.auto_load` | 回退並停用：paths 為空、不載入任何自定義 skill |
| 插件（plugins） | `--plugin-dir`、`--plugin-url` | 忽略（附 stderr 提示），不驗證、不下載、不載入 |
| 模型配置 | settings 檔內 `model.name/endpoint/api_key` | 回退至內建預設（moda）；API key 仍可經 `MODA_API_KEY` 環境變數提供（見下方備註） |

> 備註：`Settings::default()` 的 `model_api_key()` 仍會回退讀 `MODA_API_KEY` 環境變數——環境變數屬於部署環境而非「自定義配置檔」，保留此行為以讓基本功能（連線模型服務）可用（AC-051-03）。若需完全斷開外部配置，請同時清除 `MODA_API_KEY`。

## 安全模式保留的行為

- CLI 明確旗標（`--print`、`--session-id`、`--permission-prompts` 等）仍然生效——這些是單次呼叫的明確指示，不是持久化的自定義配置。
- 內建指令、內建工具、內建 slash commands 正常運作。
- `--help` / `--version` 正常。

## 驗收條件對應

- AC-051-01：`ommd --safe-mode --version` 正常顯示版本。
- AC-051-02：settings 檔（含 keybindings、hooks、permissions、skills）與 plugins 在安全模式下不被載入（單元測試 `test_safe_mode_ignores_custom_settings_file` + 整合測試 `tests/safe_mode.rs`）。
- AC-051-03：`--print` 等基本路徑正常運作。
- AC-051-04：啟動時 stderr 印出 `Safe mode: ...` 指示訊息。
